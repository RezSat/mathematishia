//! Canonical CSR matrices of positive dimensions and exact CG.
use super::*;
use std::collections::BTreeMap;

pub mod ldl;
pub mod minimum;
pub mod ritz;

const NNZ: usize = 8192;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sparse {
    pub rows: usize,
    pub cols: usize,
    pub offsets: Vec<usize>,
    pub indices: Vec<usize>,
    pub values: Vec<Rational>,
}

fn bounds(rows: usize, cols: usize, entries: usize) -> Result<(), Error> {
    if rows > 512 || cols > 512 || entries > NNZ {
        return Err(Error::UnsupportedSize);
    }
    if rows == 0 || cols == 0 {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn accumulate(
    b: &mut WorkBudget,
    row: &mut BTreeMap<usize, Rational>,
    j: usize,
    value: &Rational,
) -> Result<(), Error> {
    let entry = row.entry(j).or_insert_with(|| q(0));
    *entry = b.add_scalar(entry, value)?;
    if entry.numerator().is_zero() {
        row.remove(&j);
    }
    Ok(())
}

impl Sparse {
    fn empty(rows: usize, cols: usize) -> Self {
        Self {
            rows,
            cols,
            offsets: vec![0],
            indices: Vec::new(),
            values: Vec::new(),
        }
    }

    fn push(&mut self, j: usize, x: Rational) -> Result<(), Error> {
        if x.numerator().is_zero() {
            return Ok(());
        }
        if self.values.len() == NNZ {
            return Err(Error::UnsupportedSize);
        }
        self.indices.push(j);
        self.values.push(x);
        Ok(())
    }

    fn range(&self, i: usize) -> std::ops::Range<usize> {
        self.offsets[i]..self.offsets[i + 1]
    }

    fn validate(&self, ctx: &EvaluationContext, b: &mut WorkBudget) -> Result<(), Error> {
        let len = self.values.len();
        bounds(self.rows, self.cols, len)?;
        b.charge((self.rows + len) as u64)?;
        if self.indices.len() != len
            || self.offsets.len() != self.rows + 1
            || self.offsets[0] != 0
            || self.offsets[self.rows] != len
            || !self.offsets.is_sorted()
        {
            return Err(Error::InvalidInput);
        }
        for i in 0..self.rows {
            let mut prior = None;
            for k in self.range(i) {
                let j = self.indices[k];
                if j >= self.cols || prior.is_some_and(|p| p >= j) || self.values[k] == q(0) {
                    return Err(Error::InvalidInput);
                }
                prior = Some(j);
            }
        }
        admit(ctx, b, &self.values)
    }

    pub fn from_triplets(
        ctx: &EvaluationContext,
        rows: usize,
        cols: usize,
        entries: &[(usize, usize, Rational)],
    ) -> Result<Self, Error> {
        bounds(rows, cols, entries.len())?;
        let mut b = WorkBudget::new(ctx.limits());
        b.charge((rows + entries.len()) as u64)?;
        for (i, j, x) in entries {
            if *i >= rows || *j >= cols {
                return Err(Error::InvalidInput);
            }
            admit(ctx, &mut b, std::slice::from_ref(x))?;
        }
        let mut maps = vec![BTreeMap::new(); rows];
        for (i, j, x) in entries {
            accumulate(&mut b, &mut maps[*i], *j, x)?;
        }
        let mut result = Self::empty(rows, cols);
        for map in maps {
            for (j, x) in map {
                result.push(j, x)?;
            }
            result.offsets.push(result.values.len());
        }
        result.validate(ctx, &mut b)?;
        Ok(result)
    }

    fn transposed(&self, b: &mut WorkBudget) -> Result<Self, Error> {
        b.charge((self.rows + 2 * self.cols + 2 * self.values.len()) as u64)?;
        let mut t = Self {
            rows: self.cols,
            cols: self.rows,
            offsets: vec![0; self.cols + 1],
            indices: vec![0; self.values.len()],
            values: vec![q(0); self.values.len()],
        };
        for &j in &self.indices {
            t.offsets[j + 1] += 1;
        }
        for i in 0..self.cols {
            t.offsets[i + 1] += t.offsets[i];
        }
        let mut next = t.offsets.clone();
        for i in 0..self.rows {
            for k in self.range(i) {
                let slot = &mut next[self.indices[k]];
                t.indices[*slot] = i;
                t.values[*slot] = self.values[k].clone();
                *slot += 1;
            }
        }
        Ok(t)
    }

    pub fn transpose(&self, ctx: &EvaluationContext) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.validate(ctx, &mut b)?;
        let t = self.transposed(&mut b)?;
        t.validate(ctx, &mut b)?;
        require(t.transposed(&mut b)? == *self)?;
        Ok(t)
    }

    fn apply(&self, b: &mut WorkBudget, x: &[Rational]) -> Result<Vec<Rational>, Error> {
        b.charge(self.rows as u64)?;
        let mut y = Vec::with_capacity(self.rows);
        for i in 0..self.rows {
            let row = &self.values[self.range(i)];
            y.push(dot(b, row, self.range(i).map(|k| &x[self.indices[k]]))?);
        }
        Ok(y)
    }

    pub fn matvec(&self, ctx: &EvaluationContext, x: &[Rational]) -> Result<Vec<Rational>, Error> {
        if x.len() != self.cols {
            return Err(Error::InvalidInput);
        }
        let mut b = WorkBudget::new(ctx.limits());
        self.validate(ctx, &mut b)?;
        admit(ctx, &mut b, x)?;
        let y = self.apply(&mut b, x)?;
        let t = self.transposed(&mut b)?;
        let mut check = vec![q(0); self.rows];
        for (j, v) in x.iter().enumerate() {
            for k in t.range(j) {
                let term = b.multiply_scalar(v, &t.values[k])?;
                let slot = &mut check[t.indices[k]];
                *slot = b.add_scalar(slot, &term)?;
            }
        }
        require(y == check)?;
        Ok(y)
    }

    pub fn add(&self, ctx: &EvaluationContext, other: &Self) -> Result<Self, Error> {
        if (self.rows, self.cols) != (other.rows, other.cols) {
            return Err(Error::InvalidInput);
        }
        let mut b = WorkBudget::new(ctx.limits());
        self.validate(ctx, &mut b)?;
        other.validate(ctx, &mut b)?;
        let mut sum = Self::empty(self.rows, self.cols);
        for i in 0..self.rows {
            let mut a = self.range(i).peekable();
            let mut d = other.range(i).peekable();
            while a.peek().is_some() || d.peek().is_some() {
                let x = a.peek().map_or(self.cols, |&k| self.indices[k]);
                let y = d.peek().map_or(self.cols, |&k| other.indices[k]);
                let j = x.min(y);
                let mut value = q(0);
                if x == j {
                    let k = a.next().ok_or(Error::InvalidCertificate)?;
                    value = self.values[k].clone();
                }
                if y == j {
                    let k = d.next().ok_or(Error::InvalidCertificate)?;
                    value = b.add_scalar(&value, &other.values[k])?;
                }
                sum.push(j, value)?;
            }
            sum.offsets.push(sum.values.len());
        }
        sum.validate(ctx, &mut b)?;
        Ok(sum)
    }

    fn gustavson(&self, b: &mut WorkBudget, other: &Self) -> Result<Self, Error> {
        let mut product = Self::empty(self.rows, other.cols);
        for i in 0..self.rows {
            let mut row = BTreeMap::new();
            for k in self.range(i) {
                for l in other.range(self.indices[k]) {
                    let term = b.multiply_scalar(&self.values[k], &other.values[l])?;
                    accumulate(b, &mut row, other.indices[l], &term)?;
                }
            }
            for (j, value) in row {
                product.push(j, value)?;
            }
            product.offsets.push(product.values.len());
        }
        Ok(product)
    }

    pub fn multiply(&self, ctx: &EvaluationContext, other: &Self) -> Result<Self, Error> {
        if self.cols != other.rows {
            return Err(Error::InvalidInput);
        }
        let mut b = WorkBudget::new(ctx.limits());
        self.validate(ctx, &mut b)?;
        other.validate(ctx, &mut b)?;
        let product = self.gustavson(&mut b, other)?;
        product.validate(ctx, &mut b)?;
        let left = other.transposed(&mut b)?;
        let right = self.transposed(&mut b)?;
        require(left.gustavson(&mut b, &right)? == product.transposed(&mut b)?)?;
        Ok(product)
    }
}

#[test]
fn canonical_sparse() {
    let c = EvaluationContext::default();
    let entries = [(0, 1, q(2)), (0, 1, -q(2)), (1, 0, q(3))];
    let mut a = Sparse::from_triplets(&c, 2, 2, &entries).unwrap();
    assert_eq!(a.matvec(&c, &[q(4), q(5)]).unwrap(), [q(0), q(12)]);
    let t = a.transpose(&c).unwrap();
    assert_eq!(a.multiply(&c, &t).unwrap().values, [q(9)]);
    assert_eq!(a.add(&c, &t).unwrap().values, [q(3), q(3)]);
    a.offsets[1] = 2;
    assert!(a.transpose(&c).is_err());
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Accuracy {
    Exact,
    /// Squared Euclidean error <= ||r||² / lower², using Gershgorin.
    Bounded {
        lower: Rational,
        squared: Rational,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Iterate {
    pub x: Vec<Rational>,
    pub residual: Vec<Rational>,
    pub steps: usize,
    pub accuracy: Accuracy,
}

fn difference(b: &mut WorkBudget, x: &[Rational], y: &[Rational]) -> Result<Vec<Rational>, Error> {
    x.iter()
        .zip(y)
        .map(|(u, v)| Ok(b.subtract_scalar(u, v)?))
        .collect()
}

impl Sparse {
    fn positive(&self, b: &mut WorkBudget) -> Result<Option<Rational>, Error> {
        if self.transposed(b)? != *self {
            return Err(Error::InvalidInput);
        }
        let mut lower: Option<Rational> = None;
        for i in 0..self.rows {
            let mut margin = q(0);
            for k in self.range(i) {
                let v = &self.values[k];
                margin = if self.indices[k] == i || v.numerator() < &Integer::zero() {
                    b.add_scalar(&margin, v)?
                } else {
                    b.subtract_scalar(&margin, v)?
                };
            }
            if margin.numerator() <= &Integer::zero() {
                if self.rows > 8 {
                    return Err(Error::UnsupportedSize);
                }
                let mut dense = vec![vec![q(0); self.cols]; self.rows];
                for (j, row) in dense.iter_mut().enumerate() {
                    for k in self.range(j) {
                        row[self.indices[k]] = self.values[k].clone();
                    }
                }
                return match factors::ldl(b, &dense)? {
                    factors::Definiteness::Positive(_) => Ok(None),
                    _ => Err(Error::NotPositiveDefinite),
                };
            }
            if let Some(old) = &lower
                && b.subtract_scalar(&margin, old)?.numerator() >= &Integer::zero()
            {
                continue;
            }
            lower = Some(margin);
        }
        Ok(lower)
    }

    /// Exact recurrence. A short iteration limit permits a nonzero
    /// residual only with a proved positive spectral lower bound.
    pub fn conjugate_gradient(
        &self,
        ctx: &EvaluationContext,
        rhs: &[Rational],
        initial: &[Rational],
        limit: usize,
    ) -> Result<Iterate, Error> {
        self.iterate(ctx, rhs, initial, limit, false)
    }

    /// Jacobi preconditioning. The same independently checked residual
    /// and spectral lower bound as ordinary CG govern the accuracy claim.
    pub fn preconditioned_cg(
        &self,
        ctx: &EvaluationContext,
        rhs: &[Rational],
        initial: &[Rational],
        limit: usize,
    ) -> Result<Iterate, Error> {
        self.iterate(ctx, rhs, initial, limit, true)
    }

    fn iterate(
        &self,
        ctx: &EvaluationContext,
        rhs: &[Rational],
        initial: &[Rational],
        limit: usize,
        jacobi: bool,
    ) -> Result<Iterate, Error> {
        let cap = if jacobi { 512 } else { 64 };
        if self.rows > cap || limit > cap {
            return Err(Error::UnsupportedSize);
        }
        if self.rows != self.cols || rhs.len() != self.rows || initial.len() != self.rows {
            return Err(Error::InvalidInput);
        }
        let mut b = WorkBudget::new(ctx.limits());
        self.validate(ctx, &mut b)?;
        admit(ctx, &mut b, rhs)?;
        admit(ctx, &mut b, initial)?;
        let margin = self.positive(&mut b)?;
        let mut x = initial.to_vec();
        let ax = self.apply(&mut b, &x)?;
        let mut residual = difference(&mut b, rhs, &ax)?;
        let mut diagonal = Vec::new();
        if jacobi {
            for i in 0..self.rows {
                let index = self.range(i).find(|&j| self.indices[j] == i);
                let value = &self.values[index.ok_or(Error::NotPositiveDefinite)?];
                require(value.numerator() > &Integer::zero())?;
                diagonal.push(value);
            }
        }
        let scale = |b: &mut WorkBudget, r: &[Rational]| -> Result<Vec<Rational>, Error> {
            let mut z = r.to_vec();
            for (v, d) in z.iter_mut().zip(&diagonal) {
                *v = b.quotient(v, d)?;
            }
            Ok(z)
        };
        let mut p = scale(&mut b, &residual)?;
        let mut rr = dot(&mut b, &residual, p.iter())?;
        let mut steps = 0;
        while rr != q(0) && steps < limit.min(self.rows) {
            let ap = self.apply(&mut b, &p)?;
            let curvature = dot(&mut b, &p, ap.iter())?;
            require(curvature.numerator() > &Integer::zero())?;
            let alpha = b.quotient(&rr, &curvature)?;
            factors::scaled_add(&mut b, &mut x, &alpha, &p)?;
            factors::scaled_add(&mut b, &mut residual, &(-alpha), &ap)?;
            steps += 1;
            let ax = self.apply(&mut b, &x)?;
            require(difference(&mut b, rhs, &ax)? == residual)?;
            require(dot(&mut b, &p, residual.iter())? == q(0))?;
            let mut direction = scale(&mut b, &residual)?;
            let next = dot(&mut b, &residual, direction.iter())?;
            if next != q(0) {
                let beta = b.quotient(&next, &rr)?;
                factors::scaled_add(&mut b, &mut direction, &beta, &p)?;
                require(dot(&mut b, &direction, ap.iter())? == q(0))?;
                p = direction;
            }
            rr = next;
        }
        let accuracy = if rr == q(0) {
            Accuracy::Exact
        } else {
            require(steps < self.rows)?;
            let lower = margin.ok_or(Error::UnsupportedSize)?;
            let square = b.multiply_scalar(&lower, &lower)?;
            let norm = if jacobi {
                dot(&mut b, &residual, residual.iter())?
            } else {
                rr
            };
            let squared = b.quotient(&norm, &square)?;
            Accuracy::Bounded { lower, squared }
        };
        Ok(Iterate {
            x,
            residual,
            steps,
            accuracy,
        })
    }
}

#[test]
fn conjugacy() {
    let c = EvaluationContext::default();
    let x = &[q(0), q(0)];
    let rhs = &[q(1), q(2)];
    let entries = [(0, 0, q(4)), (0, 1, q(1)), (1, 0, q(1)), (1, 1, q(3))];
    let a = Sparse::from_triplets(&c, 2, 2, &entries).unwrap();
    let r = a.conjugate_gradient(&c, rhs, x, 2).unwrap();
    assert_eq!(r.accuracy, Accuracy::Exact);
    assert_eq!(r.steps, 2);
    assert_eq!(a.matvec(&c, &r.x).unwrap(), *rhs);
    let s = a.conjugate_gradient(&c, rhs, x, 1).unwrap();
    assert!(matches!(s.accuracy, Accuracy::Bounded { .. }));
    let bad = Sparse::from_triplets(&c, 2, 2, &entries[1..3]).unwrap();
    assert!(bad.conjugate_gradient(&c, rhs, x, 2).is_err());
}
