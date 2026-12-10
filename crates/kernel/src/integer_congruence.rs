//! Checked Euclidean integer arithmetic. This is not constant-time cryptography.

use mathema::Integer;

use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError, ResourceLimitKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntegerCongruenceError {
    Evaluation(EvaluationError),
    InvalidCertificate,
}

impl From<EvaluationError> for IntegerCongruenceError {
    fn from(error: EvaluationError) -> Self {
        Self::Evaluation(error)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerDivision {
    pub quotient: Integer,
    pub remainder: Integer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerBezout {
    pub gcd: Integer,
    pub u: Integer,
    pub v: Integer,
    /// Euclidean divisions on the magnitudes of the original operands.
    pub divisions: Vec<IntegerDivision>,
}

struct Meter {
    budget: WorkBudget,
    bits: u64,
}

impl Meter {
    fn new(ctx: &EvaluationContext) -> Self {
        let limits = ctx.limits();
        Self {
            budget: WorkBudget::new(limits),
            bits: limits.max_intermediate_scalar_bits,
        }
    }

    fn size(&self, bits: u64) -> Result<(), EvaluationError> {
        if bits > self.bits {
            return Err(EvaluationError::Limit(
                ResourceLimitKind::IntermediateScalarBits,
            ));
        }
        Ok(())
    }

    fn mul(&mut self, a: &Integer, b: &Integer) -> Result<Integer, EvaluationError> {
        self.budget.charge(1)?;
        self.size(a.bit_len())?;
        self.size(b.bit_len())?;
        if a.is_zero() || b.is_zero() {
            return Ok(Integer::zero());
        }
        self.size(a.bit_len().saturating_add(b.bit_len()))?;
        Ok(a * b)
    }

    fn sub(&mut self, a: &Integer, b: &Integer) -> Result<Integer, EvaluationError> {
        self.budget.charge(1)?;
        self.size(a.bit_len().max(b.bit_len()).saturating_add(1))?;
        Ok(a - b)
    }

    fn add(&mut self, a: &Integer, b: &Integer) -> Result<Integer, EvaluationError> {
        self.budget.charge(1)?;
        self.size(a.bit_len().max(b.bit_len()).saturating_add(1))?;
        Ok(a + b)
    }

    fn divide(
        &mut self,
        a: &Integer,
        b: &Integer,
    ) -> Result<(Integer, Integer), EvaluationError> {
        self.budget.charge(1)?;
        self.size(a.bit_len())?;
        self.size(b.bit_len())?;
        a.div_rem_euclidean(b).ok_or(EvaluationError::DivisionByZero)
    }
}

fn magnitude(n: &Integer) -> Integer {
    if n < &Integer::zero() {
        -n
    } else {
        n.clone()
    }
}

fn restore_sign(coefficient: Integer, original: &Integer) -> Integer {
    if original.is_zero() {
        Integer::zero()
    } else if original < &Integer::zero() {
        -coefficient
    } else {
        coefficient
    }
}

fn admit(
    ctx: &EvaluationContext,
    a: &Integer,
    b: &Integer,
) -> Result<u64, EvaluationError> {
    let limits = ctx.limits();
    let bits = a.bit_len().max(b.bit_len());
    if bits > limits.max_scalar_bits.min(4096) {
        return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits));
    }
    if bits > limits.max_intermediate_scalar_bits {
        return Err(EvaluationError::Limit(
            ResourceLimitKind::IntermediateScalarBits,
        ));
    }
    Ok(2 * (bits + 1))
}

/// Return a nonnegative gcd, a Bézout witness and the magnitude-division
/// trace. Generation and checking consume one shared per-call work budget.
pub fn integer_extended_gcd(
    ctx: &EvaluationContext,
    a: &Integer,
    b: &Integer,
) -> Result<IntegerBezout, IntegerCongruenceError> {
    let cap = admit(ctx, a, b)?;
    let mut meter = Meter::new(ctx);
    let (mut r0, mut r1) = (magnitude(a), magnitude(b));
    let (mut u0, mut u1) = (Integer::one(), Integer::zero());
    let (mut v0, mut v1) = (Integer::zero(), Integer::one());
    let mut divisions = Vec::new();
    while !r1.is_zero() {
        if divisions.len() as u64 >= cap {
            return Err(EvaluationError::Limit(ResourceLimitKind::WorkUnits).into());
        }
        let (q, r) = meter.divide(&r0, &r1)?;
        let qu = meter.mul(&q, &u1)?;
        let qv = meter.mul(&q, &v1)?;
        let u2 = meter.sub(&u0, &qu)?;
        let v2 = meter.sub(&v0, &qv)?;
        (u0, u1) = (u1, u2);
        (v0, v1) = (v1, v2);
        divisions.push(IntegerDivision {
            quotient: q,
            remainder: r.clone(),
        });
        (r0, r1) = (r1, r);
    }
    let result = IntegerBezout {
        gcd: r0,
        u: restore_sign(u0, a),
        v: restore_sign(v0, b),
        divisions,
    };
    verify_with_meter(a, b, &result, cap, &mut meter)?;
    Ok(result)
}

/// Verify source binding, every Euclidean identity and the gcd witness.
/// This does not regenerate Bézout coefficients using the solver.
pub fn verify_integer_bezout(
    ctx: &EvaluationContext,
    a: &Integer,
    b: &Integer,
    evidence: &IntegerBezout,
) -> Result<(), IntegerCongruenceError> {
    let cap = admit(ctx, a, b)?;
    verify_with_meter(a, b, evidence, cap, &mut Meter::new(ctx))
}

fn verify_with_meter(
    a: &Integer,
    b: &Integer,
    evidence: &IntegerBezout,
    cap: u64,
    meter: &mut Meter,
) -> Result<(), IntegerCongruenceError> {
    let invalid = IntegerCongruenceError::InvalidCertificate;
    let zero = Integer::zero();
    meter.budget.charge(1)?;
    for n in [&evidence.gcd, &evidence.u, &evidence.v] {
        meter.size(n.bit_len())?;
    }
    if evidence.gcd < zero || evidence.divisions.len() as u64 > cap {
        return Err(invalid);
    }
    if a.is_zero() && b.is_zero() {
        return if evidence.gcd.is_zero()
            && evidence.u.is_zero()
            && evidence.v.is_zero()
            && evidence.divisions.is_empty()
        {
            Ok(())
        } else {
            Err(invalid)
        };
    }
    let (mut r0, mut r1) = (magnitude(a), magnitude(b));
    for step in &evidence.divisions {
        meter.budget.charge(1)?;
        meter.size(step.quotient.bit_len())?;
        meter.size(step.remainder.bit_len())?;
        if r1.is_zero()
            || step.quotient < zero
            || step.remainder < zero
            || step.remainder >= r1
        {
            return Err(invalid);
        }
        let product = meter.mul(&step.quotient, &r1)?;
        if meter.add(&product, &step.remainder)? != r0 {
            return Err(invalid);
        }
        (r0, r1) = (r1, step.remainder.clone());
    }
    if !r1.is_zero() || r0 != evidence.gcd || evidence.gcd.is_zero() {
        return Err(invalid);
    }
    if !meter.divide(a, &evidence.gcd)?.1.is_zero()
        || !meter.divide(b, &evidence.gcd)?.1.is_zero()
    {
        return Err(invalid);
    }
    let au = meter.mul(a, &evidence.u)?;
    let bv = meter.mul(b, &evidence.v)?;
    if meter.add(&au, &bv)? != evidence.gcd {
        return Err(invalid);
    }
    Ok(())
}
