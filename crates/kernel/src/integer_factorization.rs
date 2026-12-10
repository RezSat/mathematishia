//! Deterministic, bounded integer factorization and certificate checking.

use mathema::Integer;

use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError, ResourceLimitKind};

const MAX_MAGNITUDE: u64 = 1_000_000_000_000;
const MAX_FACTORS: usize = 40;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntegerFactorizationError {
    ZeroInput,
    UnsupportedMagnitude,
    InvalidCertificate,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for IntegerFactorizationError {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerPrimePower {
    pub prime: Integer,
    pub exponent: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerFactorization {
    pub sign: i8,
    pub factors: Vec<IntegerPrimePower>,
    /// A positive cofactor greater than one, not claimed to be prime.
    pub unresolved_cofactor: Option<Integer>,
}

impl IntegerFactorization {
    pub fn is_complete(&self) -> bool {
        self.unresolved_cofactor.is_none()
    }
}

fn admit(ctx: &EvaluationContext, input: &Integer) -> Result<(i8, u64), IntegerFactorizationError> {
    if input.bit_len() > ctx.limits().max_scalar_bits {
        return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits).into());
    }
    if input.bit_len() > ctx.limits().max_intermediate_scalar_bits {
        return Err(EvaluationError::Limit(ResourceLimitKind::IntermediateScalarBits).into());
    }
    if input.is_zero() {
        return Err(IntegerFactorizationError::ZeroInput);
    }
    if input.bit_len() > 40 {
        return Err(IntegerFactorizationError::UnsupportedMagnitude);
    }
    let n = input
        .try_i64()
        .ok_or(IntegerFactorizationError::UnsupportedMagnitude)?;
    let magnitude = n.unsigned_abs();
    if magnitude > MAX_MAGNITUDE {
        return Err(IntegerFactorizationError::UnsupportedMagnitude);
    }
    Ok((if n < 0 { -1 } else { 1 }, magnitude))
}

// The admitted bound makes every narrowed value exact. d <= n/d avoids
// overflow and uses no floating square root. All products are bounded by
// the original magnitude before multiplication.
fn bounded_positive(n: &Integer, maximum: u64) -> Result<u64, IntegerFactorizationError> {
    if n.bit_len() > 40 {
        return Err(IntegerFactorizationError::InvalidCertificate);
    }
    let value = n
        .try_i64()
        .and_then(|v| u64::try_from(v).ok())
        .ok_or(IntegerFactorizationError::InvalidCertificate)?;
    if value < 2 || value > maximum {
        return Err(IntegerFactorizationError::InvalidCertificate);
    }
    Ok(value)
}

fn next_divisor(d: u64) -> u64 {
    if d == 2 { 3 } else { d + 2 }
}

fn is_prime(n: u64, budget: &mut WorkBudget) -> Result<bool, EvaluationError> {
    budget.charge(1)?;
    if n < 2 {
        return Ok(false);
    }
    let mut d = 2;
    while d <= n / d {
        budget.charge(1)?;
        if n.is_multiple_of(d) {
            return Ok(false);
        }
        d = next_divisor(d);
    }
    Ok(true)
}

/// Reserve half the work allowance for independent certificate checking.
/// When the search allowance ends, emit only fully removed prime powers,
/// with the exact unresolved cofactor. If checking cannot fit, refuse.
pub fn factor_integer(
    ctx: &EvaluationContext,
    input: &Integer,
) -> Result<IntegerFactorization, IntegerFactorizationError> {
    let (sign, magnitude) = admit(ctx, input)?;
    let mut budget = WorkBudget::new(ctx.limits());
    let mut search = ctx.limits().max_work_units / 2;
    let mut n = magnitude;
    let mut factors = Vec::new();
    let mut d = 2;
    let mut stopped = false;
    'search: while d <= n / d {
        let before = n;
        let mut exponent = 0;
        loop {
            if search == 0 {
                n = before;
                stopped = true;
                break 'search;
            }
            budget.charge(1)?;
            search -= 1;
            if !n.is_multiple_of(d) {
                break;
            }
            n /= d;
            exponent += 1;
        }
        if exponent > 0 {
            factors.push(IntegerPrimePower {
                prime: Integer::from(d),
                exponent,
            });
        }
        d = next_divisor(d);
    }
    if !stopped && n > 1 {
        factors.push(IntegerPrimePower {
            prime: Integer::from(n),
            exponent: 1,
        });
        n = 1;
    }
    let result = IntegerFactorization {
        sign,
        factors,
        unresolved_cofactor: (n > 1).then(|| Integer::from(n)),
    };
    verify_with_budget(sign, magnitude, &result, &mut budget)?;
    Ok(result)
}

pub fn verify_integer_factorization(
    ctx: &EvaluationContext,
    input: &Integer,
    evidence: &IntegerFactorization,
) -> Result<(), IntegerFactorizationError> {
    let (sign, magnitude) = admit(ctx, input)?;
    verify_with_budget(
        sign,
        magnitude,
        evidence,
        &mut WorkBudget::new(ctx.limits()),
    )
}

fn verify_with_budget(
    sign: i8,
    magnitude: u64,
    evidence: &IntegerFactorization,
    budget: &mut WorkBudget,
) -> Result<(), IntegerFactorizationError> {
    let invalid = IntegerFactorizationError::InvalidCertificate;
    budget.charge(1)?;
    if evidence.sign != sign || evidence.factors.len() > MAX_FACTORS {
        return Err(invalid);
    }
    let residual = match &evidence.unresolved_cofactor {
        Some(n) => {
            budget.charge(1)?;
            bounded_positive(n, magnitude)?
        }
        None => 1,
    };
    let mut previous = 1;
    let mut product = residual;
    for factor in &evidence.factors {
        budget.charge(1)?;
        let p = bounded_positive(&factor.prime, magnitude)?;
        if p <= previous
            || factor.exponent == 0
            || factor.exponent > 40
            || residual.is_multiple_of(p)
        {
            return Err(invalid);
        }
        if !is_prime(p, budget)? {
            return Err(invalid);
        }
        for _ in 0..factor.exponent {
            budget.charge(1)?;
            if product > magnitude / p {
                return Err(invalid);
            }
            product *= p;
        }
        previous = p;
    }
    if product != magnitude {
        return Err(invalid);
    }
    Ok(())
}
