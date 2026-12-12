//! Bounded deterministic Pollard rho; asserted primes carry Lucas proofs.
use crate::integer_congruence::Meter;
use crate::prime_certificates::{admit, build_prime, verify_prime};
use crate::{
    EvaluationContext, EvaluationError, PrimeError, PrimeOutcome, PrimePowerProof,
    ResourceLimitKind,
};
use mathema::Integer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchFactorization {
    pub factors: Vec<PrimePowerProof>,
    pub unresolved_cofactor: Option<Integer>,
}
impl SearchFactorization {
    pub fn is_complete(&self) -> bool {
        self.unresolved_cofactor.is_none()
    }
}

fn rho_step(
    meter: &mut Meter,
    x: &Integer,
    c: &Integer,
    n: &Integer,
) -> Result<Integer, PrimeError> {
    let square = meter.mul(x, x)?;
    let sum = meter.add(&square, c)?;
    Ok(meter.divide(&sum, n)?.1)
}
fn rho(meter: &mut Meter, n: &Integer) -> Result<Option<Integer>, PrimeError> {
    for seed in 1..=16_u64 {
        let c = Integer::from(seed);
        let mut x = Integer::from(seed + 1);
        let mut y = x.clone();
        for _ in 0..4096 {
            x = rho_step(meter, &x, &c, n)?;
            y = rho_step(meter, &y, &c, n)?;
            y = rho_step(meter, &y, &c, n)?;
            let delta = meter.sub(&x, &y)?;
            let d = meter.gcd(&delta, n)?;
            if &d == n {
                break;
            }
            if !d.is_one() {
                if d <= Integer::one() || &d >= n || !meter.divide(n, &d)?.1.is_zero() {
                    return Err(PrimeError::InvalidCertificate);
                }
                return Ok(Some(d));
            }
        }
    }
    Ok(None)
}
fn split(
    meter: &mut Meter,
    n: &Integer,
    result: &mut SearchFactorization,
    nodes: &mut usize,
    prime_nodes: &mut usize,
) -> Result<(), PrimeError> {
    if n.is_one() {
        return Ok(());
    }
    if *nodes >= 256 {
        return Err(EvaluationError::Limit(ResourceLimitKind::WorkUnits).into());
    }
    *nodes += 1;
    meter.charge(1)?;
    // Small divisor checks occur before expensive certificate construction.
    let divisor = match build_prime(meter, n, prime_nodes)? {
        PrimeOutcome::Prime(prime) => {
            if let Some(factor) = result.factors.iter_mut().find(|p| p.prime.value() == *n) {
                factor.exponent += 1;
            } else {
                result.factors.push(PrimePowerProof { exponent: 1, prime });
            }
            return Ok(());
        }
        PrimeOutcome::Composite { divisor } => Some(divisor),
        PrimeOutcome::Unresolved => rho(meter, n)?,
    };
    if let Some(d) = divisor {
        let (q, remainder) = meter.divide(n, &d)?;
        if d <= Integer::one() || &d >= n || !remainder.is_zero() {
            return Err(PrimeError::InvalidCertificate);
        }
        split(meter, &d, result, nodes, prime_nodes)?;
        split(meter, &q, result, nodes, prime_nodes)?;
    } else {
        let old = result
            .unresolved_cofactor
            .take()
            .unwrap_or_else(Integer::one);
        result.unresolved_cofactor = Some(meter.mul(&old, n)?);
    }
    Ok(())
}
pub(crate) fn verify_search(
    meter: &mut Meter,
    n: &Integer,
    evidence: &SearchFactorization,
) -> Result<(), PrimeError> {
    meter.charge(1)?;
    let invalid = PrimeError::InvalidCertificate;
    if evidence.factors.len() > 128 {
        return Err(invalid);
    }
    let mut product = match &evidence.unresolved_cofactor {
        Some(c) => {
            meter.size(c.bit_len())?;
            if c <= &Integer::one() || c > n {
                return Err(invalid);
            }
            c.clone()
        }
        None => Integer::one(),
    };
    let mut previous = Integer::one();
    let mut nodes = 0;
    for factor in &evidence.factors {
        let p = factor.prime.value();
        meter.size(p.bit_len())?;
        if p <= previous || &p > n || factor.exponent == 0 || factor.exponent > 128 {
            return Err(invalid);
        }
        verify_prime(meter, &p, &factor.prime, &mut nodes)?;
        for _ in 0..factor.exponent {
            product = meter.mul(&product, &p)?;
            if &product > n {
                return Err(invalid);
            }
        }
        previous = p;
    }
    if &product != n {
        return Err(invalid);
    }
    Ok(())
}
pub fn search_integer_factors(
    ctx: &EvaluationContext,
    n: &Integer,
) -> Result<SearchFactorization, PrimeError> {
    admit(ctx, n, 1)?;
    let mut meter = Meter::new(ctx);
    let mut result = SearchFactorization {
        factors: Vec::new(),
        unresolved_cofactor: None,
    };
    split(&mut meter, n, &mut result, &mut 0, &mut 0)?;
    result.factors.sort_by_key(|p| p.prime.value());
    verify_search(&mut meter, n, &result)?;
    Ok(result)
}
pub fn verify_search_factorization(
    ctx: &EvaluationContext,
    n: &Integer,
    evidence: &SearchFactorization,
) -> Result<(), PrimeError> {
    admit(ctx, n, 1)?;
    verify_search(&mut Meter::new(ctx), n, evidence)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rho_finds_divisor_beyond_trial_bound() {
        let mut meter = Meter::new(&EvaluationContext::default());
        let n = Integer::from(1_065_023);
        let divisor = rho(&mut meter, &n).unwrap().unwrap();
        assert!(divisor == Integer::from(1031) || divisor == Integer::from(1033));
        assert!(meter.divide(&n, &divisor).unwrap().1.is_zero());
    }
}
