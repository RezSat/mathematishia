//! Mixed-integer maximization over finite boxes. Each node is bounded by
//! the exact optimum of its continuous relaxation. Siblings partition the
//! integer points even when the split coordinate is negative.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Candidate {
    pub point: Vec<Rational>,
    pub value: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Infeasible,
    Optimal(Candidate),
    /// The root relaxation bounds every open descendant. If the root was
    /// interrupted, neither bound is available.
    Partial {
        incumbent: Option<Candidate>,
        upper: Option<Rational>,
    },
}

struct Search {
    incumbent: Option<Candidate>,
    upper: Option<Rational>,
}

type Bounds = Vec<(Rational, Rational)>;

impl Search {
    fn explore(
        &mut self,
        b: &mut WorkBudget,
        problem: &Problem<'_>,
        bounds: Bounds,
        integer: &[bool],
        limit: usize,
    ) -> Result<bool, Error> {
        let mut pending = vec![bounds];
        let mut visited = 0;
        while let Some(mut node) = pending.pop() {
            if visited == limit {
                return Ok(false);
            }
            visited += 1;
            let Some(fit) = vertices(b, problem, &node)? else {
                continue;
            };
            if visited == 1 {
                self.upper = Some(fit.value.clone());
            }
            if let Some(best) = &self.incumbent
                && le(b, &fit.value, &best.value)?
            {
                continue;
            }
            let mut points = fit.points;
            let point = points.pop().ok_or(Error::InvalidCertificate)?;
            let split = point
                .iter()
                .zip(integer)
                .position(|(x, &required)| required && !x.denominator().is_one());
            if let Some(i) = split {
                let x = &point[i];
                b.charge(1)?;
                let (quotient, remainder) = x
                    .numerator()
                    .div_rem_euclidean(x.denominator())
                    .ok_or(Error::InvalidCertificate)?;
                require(!remainder.is_zero())?;
                let floor = Rational::from(quotient);
                let ceil = b.add_scalar(&floor, &q(1))?;
                require(!le(b, x, &floor)? && !le(b, &ceil, x)?)?;
                let mut right = node.clone();
                node[i].1 = floor;
                right[i].0 = ceil;
                if le(b, &right[i].0, &right[i].1)? {
                    pending.push(right);
                }
                if le(b, &node[i].0, &node[i].1)? {
                    pending.push(node);
                }
            } else {
                self.incumbent = Some(Candidate {
                    point,
                    value: fit.value,
                });
            }
        }
        Ok(true)
    }
}

impl Problem<'_> {
    /// True flags require integral coordinates. The node cap includes the
    /// root. A partial upper bound may be loose, even after finding a point.
    pub fn mixed_integer(
        &self,
        ctx: &EvaluationContext,
        bounds: &[(Rational, Rational)],
        integer: &[bool],
        limit: usize,
    ) -> Result<Outcome, Error> {
        let mut b = self.budget(ctx, 4, 24)?;
        validate_box(ctx, self, bounds)?;
        if limit > 1024 {
            return Err(Error::UnsupportedSize);
        }
        if integer.len() != bounds.len() || limit == 0 {
            return Err(Error::InvalidInput);
        }
        let mut search = Search {
            incumbent: None,
            upper: None,
        };
        match search.explore(&mut b, self, bounds.to_vec(), integer, limit) {
            Ok(true) => {
                let best = search.incumbent;
                Ok(best.map_or(Outcome::Infeasible, Outcome::Optimal))
            }
            Ok(false) | Err(Error::Evaluation(EvaluationError::Limit(_))) => Ok(Outcome::Partial {
                incumbent: search.incumbent,
                upper: search.upper,
            }),
            Err(e) => Err(e),
        }
    }
}

#[test]
fn negative_split_and_truncation() {
    let ctx = EvaluationContext::default();
    let problem = Problem {
        a: &[vec![q(2)]],
        h: &[-q(1)],
        c: &[q(1)],
    };
    let bounds = [(-q(3), q(1))];
    let run = |limit| problem.mixed_integer(&ctx, &bounds, &[true], limit);
    assert_eq!(
        run(1),
        Ok(Outcome::Partial {
            incumbent: None,
            upper: Some(Rational::new((-1).into(), 2.into()).unwrap()),
        })
    );
    let Outcome::Optimal(best) = run(3).unwrap() else {
        panic!("expected an integer optimum");
    };
    assert_eq!(best.value, -q(1));
    let empty = [(q(0), q(3))];
    let result = problem.mixed_integer(&ctx, &empty, &[true], 3);
    assert_eq!(result, Ok(Outcome::Infeasible));
}
