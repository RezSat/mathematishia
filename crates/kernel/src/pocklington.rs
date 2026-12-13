//! Pocklington certificates from a partial factorization of n-1.
//! Factors use the existing bounded recursive Lucas proof format.
use crate::integer_congruence::Meter;
use crate::prime_certificates::{admit, build_prime, mod_pow, verify_prime};
use crate::{EvaluationContext, PrimeError, PrimeOutcome, PrimePowerProof};
use mathema::Integer;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factor {
    pub power: PrimePowerProof,
    pub witness: Integer,
}

fn witnesses(
    meter: &mut Meter,
    n: &Integer,
    predecessor: &Integer,
    prime: &Integer,
    a: &Integer,
) -> Result<bool, PrimeError> {
    if !mod_pow(meter, a, predecessor, n)?.is_one() {
        return Ok(false);
    }
    let exponent = meter.divide(predecessor, prime)?.0;
    let residue = mod_pow(meter, a, &exponent, n)?;
    let difference = meter.sub(&residue, &Integer::one())?;
    Ok(meter.gcd(&difference, n)?.is_one())
}

fn check(meter: &mut Meter, n: &Integer, factors: &[Factor]) -> Result<(), PrimeError> {
    let invalid = PrimeError::InvalidCertificate;
    if factors.is_empty() || factors.len() > 64 {
        return Err(invalid);
    }
    let predecessor = meter.sub(n, &Integer::one())?;
    let mut known = Integer::one();
    let mut previous = Integer::one();
    let mut nodes = 0;
    for factor in factors {
        let q = factor.power.prime.value();
        let a = &factor.witness;
        meter.size(q.bit_len())?;
        meter.size(a.bit_len())?;
        if q <= previous
            || &q >= n
            || a <= &Integer::one()
            || a >= n
            || !(1..=128).contains(&factor.power.exponent)
        {
            return Err(invalid);
        }
        verify_prime(meter, &q, &factor.power.prime, &mut nodes)?;
        for _ in 0..factor.power.exponent {
            known = meter.mul(&known, &q)?;
            if known > predecessor {
                return Err(invalid);
            }
        }
        if !meter.divide(&predecessor, &known)?.1.is_zero()
            || !witnesses(meter, n, &predecessor, &q, a)?
        {
            return Err(invalid);
        }
        previous = q;
    }
    // For every prime p | n, each witness order mod p contains the full
    // q-part of n-1. Thus known | p-1, even with different witnesses.
    if meter.mul(&known, &known)? <= *n {
        return Err(invalid);
    }
    Ok(())
}

/// Verify increasing distinct prime powers, exact divisibility, strict
/// size threshold and the order conditions against the supplied candidate.
pub fn verify(ctx: &EvaluationContext, n: &Integer, factors: &[Factor]) -> Result<(), PrimeError> {
    admit(ctx, n, 3)?;
    check(&mut Meter::new(ctx), n, factors)
}

/// Try small factors through 1024, stopping as soon as F^2 > n.
/// None means unresolved, including composites. No negative primality
/// conclusion follows from a failed witness search.
pub fn prove(ctx: &EvaluationContext, n: &Integer) -> Result<Option<Vec<Factor>>, PrimeError> {
    admit(ctx, n, 3)?;
    let mut meter = Meter::new(ctx);
    let predecessor = meter.sub(n, &Integer::one())?;
    let mut remaining = predecessor.clone();
    let mut known = Integer::one();
    let mut result = Vec::new();
    let mut nodes = 0;
    for d in 2..=1024_u64 {
        let q = Integer::from(d);
        if q > remaining {
            break;
        }
        let mut exponent = 0;
        loop {
            let (quotient, residue) = meter.divide(&remaining, &q)?;
            if !residue.is_zero() {
                break;
            }
            remaining = quotient;
            exponent += 1;
            known = meter.mul(&known, &q)?;
        }
        if exponent == 0 {
            continue;
        }
        let PrimeOutcome::Prime(prime) = build_prime(&mut meter, &q, &mut nodes)? else {
            return Ok(None);
        };
        let mut found = None;
        for candidate in 2..=1024_u64 {
            let a = Integer::from(candidate);
            if a >= *n {
                break;
            }
            if witnesses(&mut meter, n, &predecessor, &q, &a)? {
                found = Some(a);
                break;
            }
        }
        let Some(witness) = found else {
            return Ok(None);
        };
        result.push(Factor {
            power: PrimePowerProof { exponent, prime },
            witness,
        });
        if meter.mul(&known, &known)? > *n {
            check(&mut meter, n, &result)?;
            return Ok(Some(result));
        }
    }
    Ok(None)
}

#[test]
fn strict_threshold_and_full_order() {
    let ctx = EvaluationContext::default();
    let n = Integer::from(13);
    let mut proof = prove(&ctx, &n).unwrap().unwrap();
    assert_eq!(proof.len(), 1);
    assert_eq!(proof[0].power.exponent, 2);
    verify(&ctx, &n, &proof).unwrap();
    proof[0].power.exponent = 1;
    assert!(verify(&ctx, &n, &proof).is_err());
    proof[0].power.exponent = 2;
    proof[0].witness = Integer::from(3);
    assert!(verify(&ctx, &n, &proof).is_err());
    assert_eq!(prove(&ctx, &Integer::from(15)), Ok(None));
}
