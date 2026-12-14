//! Bounded polynomial Smith reduction of tI-A over Q[t].
//! Every elementary operation is invertible over Q[t]; replay proves
//! unimodularity without a second determinant expansion of the multipliers.
use super::*;

const MAX_ORDER: usize = 6;
const MAX_DEGREE: usize = 16;
const MAX_OPERATIONS: usize = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Axis {
    Row,
    Column,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Operation {
    Swap {
        axis: Axis,
        first: usize,
        second: usize,
    },
    Add {
        axis: Axis,
        target: usize,
        source: usize,
        multiple: Poly,
    },
    Scale {
        axis: Axis,
        index: usize,
        factor: Rational,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canonical {
    pub diagonal: Vec<Poly>,
    pub left: Matrix,
    pub right: Matrix,
    pub operations: Vec<Operation>,
    /// Monic nonunit diagonal factors, in divisibility order.
    pub invariant_factors: Vec<Poly>,
    /// Column-convention block companion matrix. Similarity follows
    /// from the Q[t]-module presentation, not a supplied basis transform.
    pub companion: Rows,
}

fn identity(n: usize) -> Matrix {
    let mut a = vec![vec![Poly::zero(); n]; n];
    for (i, row) in a.iter_mut().enumerate() {
        row[i] = one();
    }
    a
}

fn prepare(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<(WorkBudget, Matrix), Error> {
    let n = a.row_count();
    if n > MAX_ORDER || n > ctx.limits().max_polynomial_degree {
        return Err(Error::UnsupportedSize);
    }
    if n != a.column_count() {
        return Err(Error::InvalidInput);
    }
    let mut work = input(ctx, a)?;
    work.charge((n * n) as u64)?;
    let pencil = a
        .rows()
        .iter()
        .enumerate()
        .map(|(i, row)| {
            row.iter()
                .enumerate()
                .map(|(j, x)| Poly::new(vec![-x, q(usize::from(i == j))]))
                .collect()
        })
        .collect();
    Ok((work, pencil))
}

fn bounded(ctx: &EvaluationContext, work: &mut WorkBudget, p: &Poly) -> Result<(), Error> {
    if p.degree().is_some_and(|d| d > MAX_DEGREE) {
        return Err(Error::UnsupportedSize);
    }
    ctx.check_polynomial(p)?;
    admit(ctx, work, p.coefficients())
}

fn apply_operation(
    ctx: &EvaluationContext,
    work: &mut WorkBudget,
    m: &mut Matrix,
    op: &Operation,
) -> Result<(), Error> {
    let n = m.len();
    work.charge(n as u64)?;
    match op {
        Operation::Swap {
            axis,
            first,
            second,
        } => {
            require(*first < n && *second < n && first != second)?;
            match axis {
                Axis::Row => m.swap(*first, *second),
                Axis::Column => {
                    for row in m {
                        row.swap(*first, *second);
                    }
                }
            }
        }
        Operation::Add {
            axis,
            target,
            source,
            multiple,
        } => {
            require(*target < n && *source < n && target != source)?;
            bounded(ctx, work, multiple)?;
            match axis {
                Axis::Row => {
                    let other = m[*source].clone();
                    for (x, y) in m[*target].iter_mut().zip(&other) {
                        let term = work.multiply(multiple, y)?;
                        *x = work.add(x, &term)?;
                        bounded(ctx, work, x)?;
                    }
                }
                Axis::Column => {
                    for row in m {
                        let term = work.multiply(multiple, &row[*source])?;
                        row[*target] = work.add(&row[*target], &term)?;
                        bounded(ctx, work, &row[*target])?;
                    }
                }
            }
        }
        Operation::Scale {
            axis,
            index,
            factor,
        } => {
            require(*index < n && *factor != q(0))?;
            admit(ctx, work, std::slice::from_ref(factor))?;
            let constant = Poly::new(vec![factor.clone()]);
            match axis {
                Axis::Row => {
                    for x in &mut m[*index] {
                        *x = work.multiply(x, &constant)?;
                        bounded(ctx, work, x)?;
                    }
                }
                Axis::Column => {
                    for row in m {
                        row[*index] = work.multiply(&row[*index], &constant)?;
                        bounded(ctx, work, &row[*index])?;
                    }
                }
            }
        }
    }
    Ok(())
}

struct Reduction {
    matrix: Matrix,
    left: Matrix,
    right: Matrix,
    operations: Vec<Operation>,
}

impl Reduction {
    fn new(matrix: Matrix) -> Self {
        let n = matrix.len();
        Self {
            matrix,
            left: identity(n),
            right: identity(n),
            operations: Vec::new(),
        }
    }

    fn step(
        &mut self,
        ctx: &EvaluationContext,
        work: &mut WorkBudget,
        op: Operation,
    ) -> Result<(), Error> {
        if self.operations.len() >= MAX_OPERATIONS {
            return Err(Error::UnsupportedSize);
        }
        let axis = match &op {
            Operation::Swap { axis, .. }
            | Operation::Add { axis, .. }
            | Operation::Scale { axis, .. } => *axis,
        };
        apply_operation(ctx, work, &mut self.matrix, &op)?;
        apply_operation(
            ctx,
            work,
            match axis {
                Axis::Row => &mut self.left,
                Axis::Column => &mut self.right,
            },
            &op,
        )?;
        self.operations.push(op);
        Ok(())
    }

    fn swap(
        &mut self,
        ctx: &EvaluationContext,
        work: &mut WorkBudget,
        axis: Axis,
        i: usize,
        j: usize,
    ) -> Result<(), Error> {
        if i == j {
            return Ok(());
        }
        self.step(
            ctx,
            work,
            Operation::Swap {
                axis,
                first: i,
                second: j,
            },
        )
    }

    fn add(
        &mut self,
        ctx: &EvaluationContext,
        work: &mut WorkBudget,
        axis: Axis,
        target: usize,
        source: usize,
        multiple: Poly,
    ) -> Result<(), Error> {
        if multiple.is_zero() {
            return Ok(());
        }
        self.step(
            ctx,
            work,
            Operation::Add {
                axis,
                target,
                source,
                multiple,
            },
        )
    }

    fn reduce(&mut self, ctx: &EvaluationContext, work: &mut WorkBudget) -> Result<(), Error> {
        let n = self.matrix.len();
        for k in 0..n {
            let (i, j) = (k..n)
                .find_map(|i| {
                    (k..n)
                        .find(|&j| !self.matrix[i][j].is_zero())
                        .map(|j| (i, j))
                })
                .ok_or(Error::InvalidCertificate)?;
            self.swap(ctx, work, Axis::Row, k, i)?;
            self.swap(ctx, work, Axis::Column, k, j)?;
            'descent: loop {
                work.charge(1)?;
                for i in k + 1..n {
                    if self.matrix[i][k].is_zero() {
                        continue;
                    }
                    let (quotient, remainder) =
                        work.divide(&self.matrix[i][k], &self.matrix[k][k])?;
                    let negative = work.subtract(&Poly::zero(), &quotient)?;
                    self.add(ctx, work, Axis::Row, i, k, negative)?;
                    require(self.matrix[i][k] == remainder)?;
                    if !remainder.is_zero() {
                        self.swap(ctx, work, Axis::Row, k, i)?;
                        continue 'descent;
                    }
                }
                for j in k + 1..n {
                    if self.matrix[k][j].is_zero() {
                        continue;
                    }
                    let (quotient, remainder) =
                        work.divide(&self.matrix[k][j], &self.matrix[k][k])?;
                    let negative = work.subtract(&Poly::zero(), &quotient)?;
                    self.add(ctx, work, Axis::Column, j, k, negative)?;
                    require(self.matrix[k][j] == remainder)?;
                    if !remainder.is_zero() {
                        self.swap(ctx, work, Axis::Column, k, j)?;
                        continue 'descent;
                    }
                }
                // A diagonal pivot must divide the entire trailing block.
                // Add a violating row to the pivot row, then column
                // Euclidean division strictly decreases pivot degree.
                let mut violating = None;
                'search: for i in k + 1..n {
                    for j in k + 1..n {
                        let (_, r) = work.divide(&self.matrix[i][j], &self.matrix[k][k])?;
                        if !r.is_zero() {
                            violating = Some(i);
                            break 'search;
                        }
                    }
                }
                if let Some(i) = violating {
                    self.add(ctx, work, Axis::Row, k, i, one())?;
                    continue 'descent;
                }
                break;
            }
            let leading = self.matrix[k][k]
                .coefficients()
                .last()
                .ok_or(Error::InvalidCertificate)?
                .clone();
            if leading != q(1) {
                let inverse = work.quotient(&q(1), &leading)?;
                self.step(
                    ctx,
                    work,
                    Operation::Scale {
                        axis: Axis::Row,
                        index: k,
                        factor: inverse,
                    },
                )?;
            }
        }
        Ok(())
    }
}

fn blocks(factors: &[Poly], n: usize) -> Result<Rows, Error> {
    let mut a = vec![vec![q(0); n]; n];
    let mut offset = 0usize;
    for p in factors {
        let d = p.degree().ok_or(Error::InvalidCertificate)?;
        require(d > 0 && offset + d <= n && p.coefficients()[d] == q(1))?;
        for j in 0..d - 1 {
            a[offset + j + 1][offset + j] = q(1);
        }
        for j in 0..d {
            a[offset + j][offset + d - 1] = -&p.coefficients()[j];
        }
        offset += d;
    }
    require(offset == n)?;
    Ok(a)
}

fn check(
    ctx: &EvaluationContext,
    work: &mut WorkBudget,
    a: &ExactMatrix,
    pencil: &Matrix,
    r: &Canonical,
) -> Result<(), Error> {
    let n = a.row_count();
    require(
        r.operations.len() <= MAX_OPERATIONS
            && r.diagonal.len() == n
            && r.invariant_factors.len() <= n,
    )?;
    for m in [&r.left, &r.right] {
        require(m.len() == n && m.iter().all(|row| row.len() == n))?;
        for p in m.iter().flatten() {
            bounded(ctx, work, p)?;
        }
    }
    require(r.companion.len() == n && r.companion.iter().all(|row| row.len() == n))?;
    for row in &r.companion {
        admit(ctx, work, row)?;
    }
    let mut replay = Reduction::new(pencil.clone());
    for op in &r.operations {
        replay.step(ctx, work, op.clone())?;
    }
    require(replay.left == r.left && replay.right == r.right)?;
    let mut diagonal = vec![vec![Poly::zero(); n]; n];
    let mut product_of_factors = one();
    let mut factors = Vec::new();
    for (i, p) in r.diagonal.iter().enumerate() {
        bounded(ctx, work, p)?;
        require(p.coefficients().last() == Some(&q(1)))?;
        if i > 0 {
            let (_, remainder) = work.divide(p, &r.diagonal[i - 1])?;
            require(remainder.is_zero())?;
        }
        if p.degree().is_some_and(|d| d > 0) {
            factors.push(p.clone());
        }
        diagonal[i][i] = p.clone();
        product_of_factors = work.multiply(&product_of_factors, p)?;
    }
    require(replay.matrix == diagonal)?;
    // Explicit multiplication in addition to elementary-operation replay.
    let left_pencil = product(work, &r.left, pencil)?;
    require(product(work, &left_pencil, &r.right)? == diagonal)?;
    require(factors == r.invariant_factors && blocks(&factors, n)? == r.companion)?;
    require(determinant_checked(work, pencil)? == product_of_factors)?;
    require(
        factors.last()
            == Some(&super::super::spectrum::krylov::minimal_checked(
                ctx, work, a,
            )?),
    )?;
    Ok(())
}

pub fn canonical(ctx: &EvaluationContext, a: &ExactMatrix) -> Result<Canonical, Error> {
    let (mut work, pencil) = prepare(ctx, a)?;
    let mut reduction = Reduction::new(pencil.clone());
    reduction.reduce(ctx, &mut work)?;
    let diagonal: Vec<_> = reduction
        .matrix
        .iter()
        .enumerate()
        .map(|(i, r)| r[i].clone())
        .collect();
    let invariant_factors: Vec<_> = diagonal
        .iter()
        .filter(|p| p.degree().is_some_and(|d| d > 0))
        .cloned()
        .collect();
    let companion = blocks(&invariant_factors, a.row_count())?;
    let result = Canonical {
        diagonal,
        left: reduction.left,
        right: reduction.right,
        operations: reduction.operations,
        invariant_factors,
        companion,
    };
    check(ctx, &mut work, a, &pencil, &result)?;
    Ok(result)
}

pub fn verify(ctx: &EvaluationContext, a: &ExactMatrix, result: &Canonical) -> Result<(), Error> {
    let (mut work, pencil) = prepare(ctx, a)?;
    check(ctx, &mut work, a, &pencil, result)
}

#[test]
fn repeated_jordan_and_distinct() {
    let ctx = EvaluationContext::default();
    let linear = Poly::new(vec![-q(2), q(1)]);
    let repeated = ExactMatrix::new(&ctx, vec![vec![q(2), q(0)], vec![q(0), q(2)]]).unwrap();
    assert_eq!(
        canonical(&ctx, &repeated).unwrap().invariant_factors,
        vec![linear.clone(), linear]
    );
    let jordan = ExactMatrix::new(&ctx, vec![vec![q(2), q(1)], vec![q(0), q(2)]]).unwrap();
    let mut result = canonical(&ctx, &jordan).unwrap();
    assert_eq!(
        result.invariant_factors,
        vec![Poly::new(vec![q(4), -q(4), q(1)])]
    );
    assert_eq!(result.companion, vec![vec![q(0), -q(4)], vec![q(1), q(4)]]);
    verify(&ctx, &jordan, &result).unwrap();
    result.left[0][0] = Poly::zero();
    assert!(verify(&ctx, &jordan, &result).is_err());
    let distinct = ExactMatrix::new(&ctx, vec![vec![q(2), q(0)], vec![q(0), q(3)]]).unwrap();
    let mut result = canonical(&ctx, &distinct).unwrap();
    assert_eq!(
        result.invariant_factors,
        vec![Poly::new(vec![q(6), -q(5), q(1)])]
    );
    result.operations.push(Operation::Scale {
        axis: Axis::Row,
        index: 0,
        factor: q(0),
    });
    assert!(verify(&ctx, &distinct, &result).is_err());
}
