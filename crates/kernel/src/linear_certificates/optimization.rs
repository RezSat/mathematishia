//! Exact finite active sets and independently checkable optimality conditions.
use super::*;

pub mod integer;

fn negative(x: &Rational) -> bool {
    x.numerator() < &Integer::zero()
}

fn le(b: &mut WorkBudget, x: &Rational, y: &Rational) -> Result<bool, Error> {
    Ok(!negative(&b.subtract_scalar(y, x)?))
}

/// Rows of A, right hand side h in Ax <= h, and linear objective c.
pub struct Problem<'a> {
    pub a: &'a [Vec<Rational>],
    pub h: &'a [Rational],
    pub c: &'a [Rational],
}

impl Problem<'_> {
    fn budget(
        &self,
        ctx: &EvaluationContext,
        variables: usize,
        constraints: usize,
    ) -> Result<WorkBudget, Error> {
        let n = self.c.len();
        if n > variables || self.a.len() > constraints {
            return Err(Error::UnsupportedSize);
        }
        if n == 0 || self.h.len() != self.a.len() || self.a.iter().any(|row| row.len() != n) {
            return Err(Error::InvalidInput);
        }
        let mut b = WorkBudget::new(ctx.limits());
        admit(ctx, &mut b, self.c)?;
        admit(ctx, &mut b, self.h)?;
        for row in self.a {
            admit(ctx, &mut b, row)?;
        }
        Ok(b)
    }

    /// Maximize c'x with x >= 0. Weak duality and equality of objectives
    /// certify the supplied pair. No tolerance is applied to either side.
    pub fn verify_pair(
        &self,
        ctx: &EvaluationContext,
        x: &[Rational],
        y: &[Rational],
    ) -> Result<Rational, Error> {
        let mut b = self.budget(ctx, 16, 16)?;
        require(x.len() == self.c.len() && y.len() == self.a.len())?;
        admit(ctx, &mut b, x)?;
        admit(ctx, &mut b, y)?;
        require(!x.iter().chain(y).any(negative))?;
        require(feasible(&mut b, self.a, self.h, x)?)?;
        for (j, cost) in self.c.iter().enumerate() {
            let dual = dot(&mut b, y, self.a.iter().map(|row| &row[j]))?;
            require(le(&mut b, cost, &dual)?)?;
        }
        let value = dot(&mut b, x, self.c.iter())?;
        require(value == dot(&mut b, y, self.h.iter())?)?;
        Ok(value)
    }

    /// Maximize over explicit closed intervals and Ax <= h, without
    /// implicit sign restrictions. None means the bounded set is empty.
    pub fn maximize(
        &self,
        ctx: &EvaluationContext,
        bounds: &[(Rational, Rational)],
    ) -> Result<Option<Optimum>, Error> {
        let mut b = self.budget(ctx, 4, 24)?;
        validate_box(ctx, self, bounds)?;
        vertices(&mut b, self, bounds)
    }
}

fn validate_box(
    ctx: &EvaluationContext,
    problem: &Problem<'_>,
    bounds: &[(Rational, Rational)],
) -> Result<(), Error> {
    if bounds.len() != problem.c.len() {
        return Err(Error::InvalidInput);
    }
    if problem.a.len() + 2 * bounds.len() > 24 {
        return Err(Error::UnsupportedSize);
    }
    for (lo, hi) in bounds {
        ctx.check_rational(lo)?;
        ctx.check_rational(hi)?;
    }
    Ok(())
}

fn feasible(
    b: &mut WorkBudget,
    a: &[Vec<Rational>],
    h: &[Rational],
    x: &[Rational],
) -> Result<bool, Error> {
    for (row, rhs) in a.iter().zip(h) {
        let lhs = dot(b, x, row.iter())?;
        if !le(b, &lhs, rhs)? {
            return Ok(false);
        }
    }
    Ok(true)
}

// Lexicographic k-subsets including the unique empty subset for k = 0.
fn subsets(m: usize, k: usize) -> impl Iterator<Item = Vec<usize>> {
    let mut current: Vec<_> = (0..k).collect();
    let mut done = k > m;
    std::iter::from_fn(move || {
        if done {
            return None;
        }
        let result = current.clone();
        if let Some(i) = (0..k).rev().find(|&j| current[j] < m - k + j) {
            current[i] += 1;
            for j in i + 1..k {
                current[j] = current[j - 1] + 1;
            }
        } else {
            done = true;
        }
        Some(result)
    })
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Optimum {
    pub value: Rational,
    /// All maximizing vertices, not the entire optimal face.
    pub points: Vec<Vec<Rational>>,
    pub bases_examined: usize,
}

fn vertices(
    b: &mut WorkBudget,
    problem: &Problem<'_>,
    bounds: &[(Rational, Rational)],
) -> Result<Option<Optimum>, Error> {
    let n = bounds.len();
    let mut a = problem.a.to_vec();
    let mut h = problem.h.to_vec();
    for (i, (lo, hi)) in bounds.iter().enumerate() {
        let mut row = vec![q(0); n];
        row[i] = q(1);
        a.push(row.clone());
        h.push(hi.clone());
        row[i] = -q(1);
        a.push(row);
        h.push(b.subtract_scalar(&q(0), lo)?);
    }
    let mut best = None;
    let mut points = Vec::new();
    let mut examined = 0;
    for active in subsets(a.len(), n) {
        examined += 1;
        b.charge(1)?;
        let rows: Rows = active.iter().map(|&i| a[i].clone()).collect();
        let rhs: Vec<_> = active.iter().map(|&i| h[i].clone()).collect();
        let LinearSystemSolution::Unique(x) = solve_rows(b, &rows, &rhs)?.solution else {
            continue;
        };
        if !feasible(b, &a, &h, &x)? {
            continue;
        }
        let value = dot(b, &x, problem.c.iter())?;
        if let Some(previous) = &best {
            if !le(b, previous, &value)? {
                continue;
            }
            if previous != &value {
                points.clear();
            }
        }
        best = Some(value);
        b.charge((points.len() * n) as u64)?;
        if !points.contains(&x) {
            points.push(x);
        }
    }
    let count = (1..=n).fold(1, |v, i| v * (a.len() + 1 - i) / i);
    require(count == examined)?;
    Ok(best.map(|value| Optimum {
        value,
        points,
        bases_examined: examined,
    }))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Minimum {
    pub point: Vec<Rational>,
    pub multipliers: Vec<Rational>,
    pub value: Rational,
}

impl Problem<'_> {
    /// Minimize x'Hx/2 + c'x under Ax <= h with symmetric positive definite H.
    /// None means no witness found. It does not certify infeasibility.
    pub fn quadratic(
        &self,
        ctx: &EvaluationContext,
        hessian: &[Vec<Rational>],
    ) -> Result<Option<Minimum>, Error> {
        let mut b = self.budget(ctx, 4, 12)?;
        let n = self.c.len();
        let m = self.a.len();
        if hessian.len() != n || hessian.iter().any(|row| row.len() != n) {
            return Err(Error::InvalidInput);
        }
        for (i, row) in hessian.iter().enumerate() {
            admit(ctx, &mut b, row)?;
            if (0..i).any(|j| row[j] != hessian[j][i]) {
                return Err(Error::InvalidInput);
            }
        }
        if !matches!(
            factors::ldl(&mut b, hessian)?,
            factors::Definiteness::Positive(_)
        ) {
            return Err(Error::NotPositiveDefinite);
        }
        for k in 0..=n.min(m) {
            for active in subsets(m, k) {
                let mut system = hessian.to_vec();
                let mut rhs = Vec::new();
                for (j, row) in system.iter_mut().enumerate() {
                    row.extend(active.iter().map(|&i| self.a[i][j].clone()));
                    rhs.push(b.subtract_scalar(&q(0), &self.c[j])?);
                }
                for &i in &active {
                    let mut row = self.a[i].clone();
                    row.resize(n + k, q(0));
                    system.push(row);
                    rhs.push(self.h[i].clone());
                }
                let solved = solve_rows(&mut b, &system, &rhs)?;
                let LinearSystemSolution::Unique(mut point) = solved.solution else {
                    continue;
                };
                let lambda = point.split_off(n);
                if lambda.iter().any(negative) || !feasible(&mut b, self.a, self.h, &point)? {
                    continue;
                }
                let mut multipliers = vec![q(0); m];
                for (&i, weight) in active.iter().zip(lambda) {
                    require(dot(&mut b, &point, self.a[i].iter())? == self.h[i])?;
                    multipliers[i] = weight;
                }
                let hx = apply(&mut b, hessian, &point)?;
                for (j, term) in hx.iter().enumerate() {
                    let column = self.a.iter().map(|row| &row[j]);
                    let dual = dot(&mut b, &multipliers, column)?;
                    let gradient = b.add_scalar(term, &self.c[j])?;
                    require(b.add_scalar(&gradient, &dual)? == q(0))?;
                }
                let form = dot(&mut b, &point, hx.iter())?;
                let half = b.quotient(&form, &q(2))?;
                let linear = dot(&mut b, &point, self.c.iter())?;
                return Ok(Some(Minimum {
                    point,
                    multipliers,
                    value: b.add_scalar(&half, &linear)?,
                }));
            }
        }
        Ok(None)
    }
}

#[test]
fn ties_gap_and_active_constraint() {
    let ctx = EvaluationContext::default();
    let p = Problem {
        a: &[vec![q(1), q(1)]],
        h: &[q(1)],
        c: &[q(1), q(1)],
    };
    let bounds = [(q(0), q(1)), (q(0), q(1))];
    let face = p.maximize(&ctx, &bounds).unwrap().unwrap();
    assert_eq!(face.points.len(), 2);
    assert_eq!(face.bases_examined, 10);
    assert_eq!(p.verify_pair(&ctx, &face.points[0], &[q(1)]), Ok(q(1)));
    assert!(p.verify_pair(&ctx, &face.points[0], &[q(2)]).is_err());
    let qp = Problem {
        a: &[vec![q(1)]],
        h: &[q(1)],
        c: &[-q(4)],
    };
    let fit = qp.quadratic(&ctx, &[vec![q(2)]]).unwrap().unwrap();
    assert_eq!(fit.point, [q(1)]);
    assert_eq!(fit.multipliers, [q(2)]);
    assert_eq!(fit.value, -q(3));
    assert_eq!(
        qp.quadratic(&ctx, &[vec![q(0)]]),
        Err(Error::NotPositiveDefinite)
    );
}
