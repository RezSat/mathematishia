//! Quadratic integers in the integral basis (1, omega). A full-rank
//! lattice is an ideal iff multiplication by omega preserves both columns.
use super::*;

pub type Element = [Integer; 2];
pub type Basis = [Element; 2];

/// The radicand is square-free. The coordinates are relative to this ring.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ring {
    radicand: i32,
    constant: Integer,
    linear: Integer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ideal {
    pub columns: Basis,
    pub index: Integer,
}

fn determinant(m: &mut Meter, x: &Element, y: &Element) -> Result<Integer, Error> {
    let a = m.mul(&x[0], &y[1])?;
    let b = m.mul(&x[1], &y[0])?;
    Ok(m.sub(&a, &b)?)
}

fn contains(m: &mut Meter, basis: &Basis, x: &Element) -> Result<bool, Error> {
    let d = determinant(m, &basis[0], &basis[1])?;
    if d.is_zero() {
        return Err(Error::InvalidInput);
    }
    for col in basis {
        let numerator = determinant(m, col, x)?;
        if !m.divide(&numerator, &d)?.1.is_zero() {
            return Ok(false);
        }
    }
    Ok(true)
}

impl Ring {
    /// omega=(1+sqrt(d))/2 for d congruent to 1 mod 4, sqrt(d) otherwise.
    pub fn new(ctx: &EvaluationContext, d: i32) -> Result<Self, Error> {
        if d.unsigned_abs() > 1_000_000 {
            return Err(Error::UnsupportedSize);
        }
        if d == 0 || d == 1 {
            return Err(Error::InvalidInput);
        }
        let mut m = Meter::new(ctx);
        admit(ctx, &m, &Integer::from(d))?;
        let mut k = 2;
        while k * k <= d.abs() {
            m.charge(1)?;
            if d % (k * k) == 0 {
                return Err(Error::InvalidInput);
            }
            k += 1;
        }
        let half = d.rem_euclid(4) == 1;
        Ok(Self {
            radicand: d,
            constant: Integer::from(if half { (d - 1) / 4 } else { d }),
            linear: Integer::from(i32::from(half)),
        })
    }

    fn start(&self, ctx: &EvaluationContext, elements: &[Element]) -> Result<Meter, Error> {
        let mut m = Meter::new(ctx);
        m.charge(elements.len() as u64)?;
        admit(ctx, &m, &Integer::from(self.radicand))?;
        for x in elements.iter().flatten() {
            admit(ctx, &m, x)?;
        }
        Ok(m)
    }

    fn omega(&self, m: &mut Meter, x: &Element) -> Result<Element, Error> {
        let constant = m.mul(&self.constant, &x[1])?;
        let linear = m.mul(&self.linear, &x[1])?;
        Ok([constant, m.add(&x[0], &linear)?])
    }

    fn multiply(&self, m: &mut Meter, x: &Element, y: &Element) -> Result<Element, Error> {
        let shifted = self.omega(m, x)?;
        let mut result = [Integer::zero(), Integer::zero()];
        for i in 0..2 {
            let left = m.mul(&x[i], &y[0])?;
            let right = m.mul(&shifted[i], &y[1])?;
            result[i] = m.add(&left, &right)?;
        }
        Ok(result)
    }

    /// Trace and norm are the trace and determinant of multiplication by x.
    pub fn invariants(&self, ctx: &EvaluationContext, x: &Element) -> Result<Element, Error> {
        let mut m = self.start(ctx, std::slice::from_ref(x))?;
        let second = self.omega(&mut m, x)?;
        let trace = m.add(&x[0], &second[1])?;
        let norm = determinant(&mut m, x, &second)?;
        let conjugate = [m.sub(&trace, &x[0])?, -&x[1]];
        let check = self.multiply(&mut m, x, &conjugate)?;
        require(check[0] == norm && check[1].is_zero())?;
        admit(ctx, &m, &trace)?;
        admit(ctx, &m, &norm)?;
        Ok([trace, norm])
    }

    pub fn times(
        &self,
        ctx: &EvaluationContext,
        x: &Element,
        y: &Element,
    ) -> Result<Element, Error> {
        let mut m = self.start(ctx, std::slice::from_ref(x))?;
        for v in y {
            admit(ctx, &m, v)?;
        }
        let result = self.multiply(&mut m, x, y)?;
        for v in &result {
            admit(ctx, &m, v)?;
        }
        Ok(result)
    }

    fn validate(
        &self,
        ctx: &EvaluationContext,
        m: &mut Meter,
        basis: &Basis,
    ) -> Result<Integer, Error> {
        for v in basis.iter().flatten() {
            admit(ctx, m, v)?;
        }
        let index = abs(&determinant(m, &basis[0], &basis[1])?);
        admit(ctx, m, &index)?;
        for x in basis {
            let shifted = self.omega(m, x)?;
            if !contains(m, basis, &shifted)? {
                return Err(Error::InvalidInput);
            }
        }
        Ok(index)
    }

    pub fn principal(&self, ctx: &EvaluationContext, x: &Element) -> Result<Ideal, Error> {
        let mut m = self.start(ctx, std::slice::from_ref(x))?;
        let columns = [x.clone(), self.omega(&mut m, x)?];
        let index = self.validate(ctx, &mut m, &columns)?;
        Ok(Ideal { columns, index })
    }

    pub fn member(
        &self,
        ctx: &EvaluationContext,
        basis: &Basis,
        x: &Element,
    ) -> Result<bool, Error> {
        let mut m = self.start(ctx, std::slice::from_ref(x))?;
        self.validate(ctx, &mut m, basis)?;
        contains(&mut m, basis, x)
    }

    pub fn sum(&self, ctx: &EvaluationContext, x: &Basis, y: &Basis) -> Result<Ideal, Error> {
        self.combine(ctx, x, y, false)
    }

    pub fn product(&self, ctx: &EvaluationContext, x: &Basis, y: &Basis) -> Result<Ideal, Error> {
        self.combine(ctx, x, y, true)
    }

    fn combine(
        &self,
        ctx: &EvaluationContext,
        x: &Basis,
        y: &Basis,
        multiply: bool,
    ) -> Result<Ideal, Error> {
        let mut m = self.start(ctx, x)?;
        let left = self.validate(ctx, &mut m, x)?;
        let right = self.validate(ctx, &mut m, y)?;
        let mut generators = Vec::new();
        if multiply {
            for u in x {
                for v in y {
                    generators.push(self.multiply(&mut m, u, v)?);
                }
            }
        } else {
            generators.extend_from_slice(x);
            generators.extend_from_slice(y);
        }
        let matrix: Matrix = (0..2)
            .map(|j| generators.iter().map(|v| v[j].clone()).collect())
            .collect();
        // A V = U^-1 D. V unimodular preserves the column span and the
        // last two columns vanish, leaving an integral basis in our ring.
        let smith = reduce(&mut m, &matrix)?;
        let span = product(&mut m, &matrix, &smith.right)?;
        let columns = std::array::from_fn(|j| [span[0][j].clone(), span[1][j].clone()]);
        let index = self.validate(ctx, &mut m, &columns)?;
        for generator in &generators {
            require(contains(&mut m, &columns, generator)?)?;
        }
        if multiply {
            require(index == m.mul(&left, &right)?)?;
        }
        Ok(Ideal { columns, index })
    }
}

#[test]
fn gaussian_product_and_real_unit() {
    let ctx = EvaluationContext::default();
    let pair = |x: i32, y: i32| [Integer::from(x), Integer::from(y)];
    let real = Ring::new(&ctx, 5).unwrap();
    let w = pair(0, 1);
    assert_eq!(real.times(&ctx, &w, &w).unwrap(), pair(1, 1));
    assert_eq!(real.invariants(&ctx, &w).unwrap(), pair(1, -1));
    let g = Ring::new(&ctx, -1).unwrap();
    let p = g.principal(&ctx, &pair(1, 1)).unwrap();
    assert_eq!(p.index, Integer::from(2));
    let square = g.product(&ctx, &p.columns, &p.columns).unwrap();
    assert_eq!(square.index, Integer::from(4));
    let sum = g.sum(&ctx, &square.columns, &p.columns).unwrap();
    assert_eq!(sum.index, p.index);
    assert!(!g.member(&ctx, &square.columns, &pair(1, 1)).unwrap());
    assert!(g.member(&ctx, &[pair(2, 0), w], &pair(2, 0)).is_err());
    assert!(Ring::new(&ctx, -12).is_err());
}
