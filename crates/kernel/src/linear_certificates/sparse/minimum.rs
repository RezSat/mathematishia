//! Exact single-cycle GMRES reference. Powers of the initial residual
//! span the Krylov space. Projection works even when that basis loses rank.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MinimumResidual {
    pub point: Vec<Rational>,
    pub residual: Vec<Rational>,
    pub squared: Rational,
    pub dimension: usize,
    pub invariant_space: bool,
}

impl Sparse {
    /// Minimize ||rhs-Ax|| over initial + K_limit(A,r0). No uniqueness
    /// or forward error claim follows from a small nonzero residual.
    pub fn gmres(
        &self,
        ctx: &EvaluationContext,
        rhs: &[Rational],
        initial: &[Rational],
        limit: usize,
    ) -> Result<MinimumResidual, Error> {
        if self.rows > 128 || limit > 16 {
            return Err(Error::UnsupportedSize);
        }
        if self.rows != self.cols || rhs.len() != self.rows || initial.len() != self.rows {
            return Err(Error::InvalidInput);
        }
        let mut b = WorkBudget::new(ctx.limits());
        self.validate(ctx, &mut b)?;
        admit(ctx, &mut b, rhs)?;
        admit(ctx, &mut b, initial)?;
        let ax = self.apply(&mut b, initial)?;
        let start = difference(&mut b, rhs, &ax)?;
        let mut point = initial.to_vec();
        let mut residual = start.clone();
        let mut dimension = 0;
        let mut invariant_space = start.iter().all(|x| *x == q(0));
        if limit > 0 && !invariant_space {
            let steps = limit.min(self.rows);
            let mut basis = vec![Vec::new(); self.rows];
            let mut image = basis.clone();
            let mut v = start.clone();
            for _ in 0..steps {
                let next = self.apply(&mut b, &v)?;
                for i in 0..self.rows {
                    basis[i].push(v[i].clone());
                    image[i].push(next[i].clone());
                }
                v = next;
            }
            let rank = solve_rows(&mut b, &basis, &v)?;
            dimension = rank.rank.columns.len();
            invariant_space = !matches!(rank.solution, LinearSystemSolution::Inconsistent);
            let projection = project_rows(&mut b, &image, &start)?;
            let y = representative(&projection.coefficients)?;
            let correction = apply(&mut b, &basis, y)?;
            factors::scaled_add(&mut b, &mut point, &q(1), &correction)?;
            let actual = self.apply(&mut b, &point)?;
            residual = difference(&mut b, rhs, &actual)?;
            require(residual == projection.residual)?;
        }
        let squared = dot(&mut b, &residual, residual.iter())?;
        Ok(MinimumResidual {
            point,
            residual,
            squared,
            dimension,
            invariant_space,
        })
    }
}

#[test]
fn diagonal_preconditioner_and_singular_stagnation() {
    let ctx = EvaluationContext::default();
    let entries = [(0, 0, q(2)), (1, 1, q(7))];
    let a = Sparse::from_triplets(&ctx, 2, 2, &entries).unwrap();
    let rhs = [q(2), q(7)];
    let zero = [q(0), q(0)];
    let pcg = a.preconditioned_cg(&ctx, &rhs, &zero, 1).unwrap();
    assert_eq!(pcg.accuracy, Accuracy::Exact);
    assert_eq!(pcg.x, [q(1), q(1)]);
    let full = a.gmres(&ctx, &rhs, &zero, 2).unwrap();
    assert_eq!(full.point, pcg.x);
    assert_eq!(full.squared, q(0));
    let singular = Sparse::from_triplets(&ctx, 2, 2, &entries[..1]).unwrap();
    let stuck = singular.gmres(&ctx, &[q(0), q(1)], &zero, 2).unwrap();
    assert_eq!(stuck.dimension, 1);
    assert!(stuck.invariant_space);
    assert_eq!(stuck.squared, q(1));
}
