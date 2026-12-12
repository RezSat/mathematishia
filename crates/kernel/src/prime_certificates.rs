//! Bounded recursive Lucas primality proofs.
use crate::integer_congruence::Meter;
use crate::{EvaluationContext, EvaluationError, ResourceLimitKind};
use mathema::Integer;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrimeError {
    InvalidInput,
    InvalidCertificate,
    Evaluation(EvaluationError),
}
impl From<EvaluationError> for PrimeError {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PrimePowerProof {
    pub exponent: u32,
    pub prime: PrimeCertificate,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrimeCertificate {
    Two,
    Lucas {
        n: Integer,
        witness: Integer,
        factors: Vec<PrimePowerProof>,
    },
}
impl PrimeCertificate {
    pub fn value(&self) -> Integer {
        match self {
            Self::Two => Integer::from(2),
            Self::Lucas { n, .. } => n.clone(),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PrimeOutcome {
    Prime(PrimeCertificate),
    Composite { divisor: Integer },
    Unresolved,
}

pub(crate) fn admit(ctx: &EvaluationContext, n: &Integer, min: u64) -> Result<(), PrimeError> {
    if n < &Integer::from(min) {
        return Err(PrimeError::InvalidInput);
    }
    if n.bit_len() > ctx.limits().max_scalar_bits.min(128) {
        return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits).into());
    }
    if n.bit_len() > ctx.limits().max_intermediate_scalar_bits {
        return Err(EvaluationError::Limit(ResourceLimitKind::IntermediateScalarBits).into());
    }
    Ok(())
}

fn visit(meter: &mut Meter, nodes: &mut usize) -> Result<(), PrimeError> {
    if *nodes >= 256 {
        return Err(EvaluationError::Limit(ResourceLimitKind::WorkUnits).into());
    }
    *nodes += 1;
    meter.charge(1)?;
    Ok(())
}

pub(crate) fn mod_pow(
    meter: &mut Meter,
    a: &Integer,
    e: &Integer,
    n: &Integer,
) -> Result<Integer, PrimeError> {
    let mut exponent = e.clone();
    let mut b = meter.divide(a, n)?.1;
    let mut r = Integer::one();
    let two = Integer::from(2);
    while !exponent.is_zero() {
        let (q, bit) = meter.divide(&exponent, &two)?;
        if bit.is_one() {
            let product = meter.mul(&r, &b)?;
            r = meter.divide(&product, n)?.1;
        }
        if !q.is_zero() {
            let square = meter.mul(&b, &b)?;
            b = meter.divide(&square, n)?.1;
        }
        exponent = q;
    }
    Ok(r)
}

pub(crate) fn verify_prime(
    meter: &mut Meter,
    n: &Integer,
    cert: &PrimeCertificate,
    nodes: &mut usize,
) -> Result<(), PrimeError> {
    visit(meter, nodes)?;
    meter.size(n.bit_len())?;
    let invalid = PrimeError::InvalidCertificate;
    if n == &Integer::from(2) {
        return if matches!(cert, PrimeCertificate::Two) {
            Ok(())
        } else {
            Err(invalid)
        };
    }
    let PrimeCertificate::Lucas {
        n: bound,
        witness,
        factors,
    } = cert
    else {
        return Err(invalid);
    };
    meter.size(bound.bit_len())?;
    meter.size(witness.bit_len())?;
    if n != bound
        || n <= &Integer::from(2)
        || n.bit_len() > 128
        || witness <= &Integer::one()
        || witness >= n
        || factors.is_empty()
        || factors.len() > 128
    {
        return Err(invalid);
    }
    let nm1 = meter.sub(n, &Integer::one())?;
    let mut product = Integer::one();
    let mut previous = Integer::one();
    for factor in factors {
        let q = factor.prime.value();
        meter.size(q.bit_len())?;
        if q <= previous || &q >= n || factor.exponent == 0 || factor.exponent > 128 {
            return Err(invalid);
        }
        verify_prime(meter, &q, &factor.prime, nodes)?;
        for _ in 0..factor.exponent {
            product = meter.mul(&product, &q)?;
            if product > nm1 {
                return Err(invalid);
            }
        }
        previous = q;
    }
    if product != nm1 || !mod_pow(meter, witness, &nm1, n)?.is_one() {
        return Err(invalid);
    }
    // Every prime divisor p of n has multiplicative order n-1.
    for factor in factors {
        let exponent = meter.divide(&nm1, &factor.prime.value())?.0;
        let power = mod_pow(meter, witness, &exponent, n)?;
        let difference = meter.sub(&power, &Integer::one())?;
        if !meter.gcd(&difference, n)?.is_one() {
            return Err(invalid);
        }
    }
    Ok(())
}

pub(crate) fn build_prime(
    meter: &mut Meter,
    n: &Integer,
    nodes: &mut usize,
) -> Result<PrimeOutcome, PrimeError> {
    visit(meter, nodes)?;
    if n == &Integer::from(2) {
        return Ok(PrimeOutcome::Prime(PrimeCertificate::Two));
    }
    for d in 2..=1024_u64 {
        let divisor = Integer::from(d);
        if &divisor >= n {
            break;
        }
        if meter.divide(n, &divisor)?.1.is_zero() {
            return Ok(PrimeOutcome::Composite { divisor });
        }
    }
    let nm1 = meter.sub(n, &Integer::one())?;
    let mut residual = nm1.clone();
    let mut factors = Vec::new();
    for d in 2..=1024_u64 {
        if residual.is_one() {
            break;
        }
        let q = Integer::from(d);
        let mut exponent = 0;
        loop {
            let (quotient, remainder) = meter.divide(&residual, &q)?;
            if !remainder.is_zero() {
                break;
            }
            residual = quotient;
            exponent += 1;
        }
        if exponent > 0 {
            let PrimeOutcome::Prime(prime) = build_prime(meter, &q, nodes)? else {
                return Ok(PrimeOutcome::Unresolved);
            };
            factors.push(PrimePowerProof { exponent, prime });
        }
    }
    if !residual.is_one() {
        let PrimeOutcome::Prime(prime) = build_prime(meter, &residual, nodes)? else {
            return Ok(PrimeOutcome::Unresolved);
        };
        factors.push(PrimePowerProof { exponent: 1, prime });
    }
    'witness: for a in 2..=1024_u64 {
        let witness = Integer::from(a);
        if &witness >= n {
            break;
        }
        let gcd = meter.gcd(&witness, n)?;
        if !gcd.is_one() && &gcd < n {
            return Ok(PrimeOutcome::Composite { divisor: gcd });
        }
        if !mod_pow(meter, &witness, &nm1, n)?.is_one() {
            continue;
        }
        for factor in &factors {
            let exponent = meter.divide(&nm1, &factor.prime.value())?.0;
            let power = mod_pow(meter, &witness, &exponent, n)?;
            let difference = meter.sub(&power, &Integer::one())?;
            let gcd = meter.gcd(&difference, n)?;
            if !gcd.is_one() {
                if &gcd < n {
                    return Ok(PrimeOutcome::Composite { divisor: gcd });
                }
                continue 'witness;
            }
        }
        return Ok(PrimeOutcome::Prime(PrimeCertificate::Lucas {
            n: n.clone(),
            witness,
            factors,
        }));
    }
    Ok(PrimeOutcome::Unresolved)
}

fn verify_outcome(meter: &mut Meter, n: &Integer, result: &PrimeOutcome) -> Result<(), PrimeError> {
    match result {
        PrimeOutcome::Prime(cert) => verify_prime(meter, n, cert, &mut 0),
        PrimeOutcome::Composite { divisor } => {
            meter.size(divisor.bit_len())?;
            if divisor <= &Integer::one() || divisor >= n || !meter.divide(n, divisor)?.1.is_zero()
            {
                return Err(PrimeError::InvalidCertificate);
            }
            Ok(())
        }
        PrimeOutcome::Unresolved => Ok(()),
    }
}

pub fn classify_prime(ctx: &EvaluationContext, n: &Integer) -> Result<PrimeOutcome, PrimeError> {
    admit(ctx, n, 2)?;
    let mut meter = Meter::new(ctx);
    let outcome = build_prime(&mut meter, n, &mut 0)?;
    verify_outcome(&mut meter, n, &outcome)?;
    Ok(outcome)
}

pub fn verify_prime_outcome(
    ctx: &EvaluationContext,
    n: &Integer,
    result: &PrimeOutcome,
) -> Result<(), PrimeError> {
    admit(ctx, n, 2)?;
    verify_outcome(&mut Meter::new(ctx), n, result)
}
