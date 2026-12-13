//! Bounded discrete algorithms. Vertices and edge indices are zero-based.
//! Public witnesses are untrusted until checked against the original input.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError};
use mathema::{Integer, Rational};

pub mod codes;
pub mod coloring;
pub mod finite;
pub mod flow;
pub mod forest;
pub mod group;
pub mod knapsack;
pub mod paths;
pub mod permutations;
pub mod structure;
pub mod tour;
pub mod trees;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidInput,
    InvalidCertificate,
    UnsupportedSize,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for Error {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

fn require(condition: bool) -> Result<(), Error> {
    condition.then_some(()).ok_or(Error::InvalidCertificate)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub weight: Rational,
}

fn zero() -> Rational {
    Rational::from(Integer::zero())
}

fn weighted(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[Edge],
    caps: (usize, usize),
    signed: bool,
) -> Result<WorkBudget, Error> {
    if n > caps.0 || edges.len() > caps.1 {
        return Err(Error::UnsupportedSize);
    }
    let mut budget = WorkBudget::new(ctx.limits());
    budget.charge((1 + n + edges.len()) as u64)?;
    for e in edges {
        if e.from >= n || e.to >= n || (!signed && e.weight.numerator() < &Integer::zero()) {
            return Err(Error::InvalidInput);
        }
        ctx.check_rational(&e.weight)?;
        budget.add_scalar(&zero(), &e.weight)?;
    }
    Ok(budget)
}

// Avoid unmetered cross products in Rational::cmp.
fn less(b: &mut WorkBudget, x: &Rational, y: &Rational) -> Result<bool, Error> {
    Ok(b.subtract_scalar(x, y)?.numerator() < &Integer::zero())
}

#[cfg(test)]
fn edge(from: usize, to: usize, w: i32) -> Edge {
    Edge {
        from,
        to,
        weight: Rational::from(Integer::from(w)),
    }
}

#[test]
fn input_bit_limit_precedes_arithmetic() {
    let mut limits = EvaluationContext::default().limits();
    limits.max_scalar_bits = 2;
    let ctx = EvaluationContext::new(limits);
    let e = [edge(0, 1, 4)];
    let err = EvaluationError::Limit(crate::ResourceLimitKind::ScalarBits);
    assert_eq!(paths::dijkstra(&ctx, 2, &e, 0), Err(Error::Evaluation(err)));
}
