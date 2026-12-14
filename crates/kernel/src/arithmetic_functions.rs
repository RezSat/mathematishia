//! Multiplicative integer functions from complete certified prime powers.
use crate::integer_congruence::Meter;
use crate::integer_factor_search::verify_search;
use crate::prime_certificates::admit;
use crate::{
    EvaluationContext, EvaluationError, PrimeError, ResourceLimitKind, SearchFactorization,
};
use mathema::Integer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArithmeticFunctions {
    pub divisor_count: Integer,
    pub divisor_sum: Integer,
    pub totient: Integer,
    pub mobius: i8,
    pub divisors: Vec<Integer>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArithmeticFunctionError {
    InvalidInput,
    IncompleteFactorization,
    InvalidCertificate,
    Prime(PrimeError),
    Evaluation(EvaluationError),
}
impl From<PrimeError> for ArithmeticFunctionError {
    fn from(value: PrimeError) -> Self {
        Self::Prime(value)
    }
}
impl From<EvaluationError> for ArithmeticFunctionError {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}
fn check_scalar(ctx: &EvaluationContext, x: &Integer) -> Result<(), ArithmeticFunctionError> {
    if x.bit_len() > ctx.limits().max_scalar_bits {
        return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits).into());
    }
    Ok(())
}
fn compute(
    ctx: &EvaluationContext,
    n: &Integer,
    k: u32,
    evidence: &SearchFactorization,
) -> Result<ArithmeticFunctions, ArithmeticFunctionError> {
    if n <= &Integer::zero() || k > 8 {
        return Err(ArithmeticFunctionError::InvalidInput);
    }
    admit(ctx, n, 1)?;
    if !evidence.is_complete() {
        return Err(ArithmeticFunctionError::IncompleteFactorization);
    }
    let mut meter = Meter::new(ctx);
    verify_search(&mut meter, n, evidence)?;
    let mut count = 1_usize;
    for factor in &evidence.factors {
        count = count
            .checked_mul(factor.exponent as usize + 1)
            .filter(|&v| v <= 4096)
            .ok_or(EvaluationError::Limit(ResourceLimitKind::WorkUnits))?;
    }
    let mut sum = Integer::one();
    let mut phi = Integer::one();
    let mut mu = 1_i8;
    let mut divisors = vec![Integer::one()];
    for factor in &evidence.factors {
        let p = factor.prime.value();
        let mut pk = Integer::one();
        for _ in 0..k {
            pk = meter.mul(&pk, &p)?;
        }
        let mut term = Integer::one();
        let mut series = Integer::one();
        let mut power = Integer::one();
        let previous = divisors.len();
        for _ in 0..factor.exponent {
            term = meter.mul(&term, &pk)?;
            series = meter.add(&series, &term)?;
            power = meter.mul(&power, &p)?;
            for j in 0..previous {
                let value = meter.mul(&divisors[j], &power)?;
                divisors.push(value);
            }
        }
        sum = meter.mul(&sum, &series)?;
        let lower = meter.divide(&power, &p)?.0;
        let minus = meter.sub(&p, &Integer::one())?;
        let local_phi = meter.mul(&lower, &minus)?;
        phi = meter.mul(&phi, &local_phi)?;
        mu = if factor.exponent > 1 { 0 } else { -mu };
    }
    meter.charge((count as u64) * 16)?;
    divisors.sort();
    let divisor_count = Integer::from(count as u64);
    for x in [&sum, &phi, &divisor_count] {
        check_scalar(ctx, x)?;
    }
    Ok(ArithmeticFunctions {
        divisor_count,
        divisor_sum: sum,
        totient: phi,
        mobius: mu,
        divisors,
    })
}
pub fn arithmetic_functions(
    ctx: &EvaluationContext,
    n: &Integer,
    k: u32,
    evidence: &SearchFactorization,
) -> Result<ArithmeticFunctions, ArithmeticFunctionError> {
    compute(ctx, n, k, evidence)
}
pub fn verify_arithmetic_functions(
    ctx: &EvaluationContext,
    n: &Integer,
    k: u32,
    factors: &SearchFactorization,
    evidence: &ArithmeticFunctions,
) -> Result<(), ArithmeticFunctionError> {
    if evidence.divisors.len() > 4096 {
        return Err(ArithmeticFunctionError::InvalidCertificate);
    }
    for x in evidence.divisors.iter().chain([
        &evidence.divisor_count,
        &evidence.divisor_sum,
        &evidence.totient,
    ]) {
        check_scalar(ctx, x)?;
    }
    if compute(ctx, n, k, factors)? != *evidence {
        return Err(ArithmeticFunctionError::InvalidCertificate);
    }
    Ok(())
}
pub fn prime_sieve(ctx: &EvaluationContext, n: u32) -> Result<Vec<u32>, ArithmeticFunctionError> {
    sieve_with_meter(ctx, &mut Meter::new(ctx), n)
}

pub(crate) fn checked_sieve(
    ctx: &EvaluationContext,
    n: u32,
) -> Result<Vec<u32>, ArithmeticFunctionError> {
    let mut meter = Meter::new(ctx);
    let result = sieve_with_meter(ctx, &mut meter, n)?;
    if sieve_with_meter(ctx, &mut meter, n)? != result {
        return Err(ArithmeticFunctionError::InvalidCertificate);
    }
    Ok(result)
}

fn sieve_with_meter(
    ctx: &EvaluationContext,
    meter: &mut Meter,
    n: u32,
) -> Result<Vec<u32>, ArithmeticFunctionError> {
    if n > 1_000_000 {
        return Err(ArithmeticFunctionError::InvalidInput);
    }
    check_scalar(ctx, &Integer::from(n))?;
    meter.charge(u64::from(n) + 1)?;
    let n = n as usize;
    let mut marked = vec![false; n + 1];
    let mut p = 2;
    while p <= n / p {
        meter.charge(1)?;
        if !marked[p] {
            for j in (p * p..=n).step_by(p) {
                meter.charge(1)?;
                marked[j] = true;
            }
        }
        p += 1;
    }
    Ok((2..=n).filter(|&j| !marked[j]).map(|j| j as u32).collect())
}
pub fn verify_prime_sieve(
    ctx: &EvaluationContext,
    n: u32,
    evidence: &[u32],
) -> Result<(), ArithmeticFunctionError> {
    if evidence.len() > n as usize || prime_sieve(ctx, n)? != evidence {
        return Err(ArithmeticFunctionError::InvalidCertificate);
    }
    Ok(())
}
