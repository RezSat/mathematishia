//! Checked Euclidean integer arithmetic. This is not constant-time cryptography.

use mathema::Integer;

use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError, ResourceLimitKind};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IntegerCongruenceError {
    Evaluation(EvaluationError),
    InvalidCertificate,
    InvalidModulus,
    InvalidInput,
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

pub(crate) struct Meter {
    budget: WorkBudget,
    bits: u64,
}

impl Meter {
    pub(crate) fn new(ctx: &EvaluationContext) -> Self {
        let limits = ctx.limits();
        Self {
            budget: WorkBudget::new(limits),
            bits: limits.max_intermediate_scalar_bits,
        }
    }

    pub(crate) fn charge(&mut self, units: u64) -> Result<(), EvaluationError> {
        self.budget.charge(units)
    }

    pub(crate) fn gcd(&mut self, a: &Integer, b: &Integer) -> Result<Integer, EvaluationError> {
        self.charge(1)?;
        self.size(a.bit_len())?;
        self.size(b.bit_len())?;
        Ok(a.gcd(b))
    }

    pub(crate) fn size(&self, bits: u64) -> Result<(), EvaluationError> {
        if bits > self.bits {
            return Err(EvaluationError::Limit(
                ResourceLimitKind::IntermediateScalarBits,
            ));
        }
        Ok(())
    }

    pub(crate) fn mul(&mut self, a: &Integer, b: &Integer) -> Result<Integer, EvaluationError> {
        self.budget.charge(1)?;
        self.size(a.bit_len())?;
        self.size(b.bit_len())?;
        if a.is_zero() || b.is_zero() {
            return Ok(Integer::zero());
        }
        self.size(a.bit_len().saturating_add(b.bit_len()))?;
        Ok(a * b)
    }

    pub(crate) fn sub(&mut self, a: &Integer, b: &Integer) -> Result<Integer, EvaluationError> {
        self.budget.charge(1)?;
        self.size(a.bit_len().max(b.bit_len()).saturating_add(1))?;
        Ok(a - b)
    }

    pub(crate) fn add(&mut self, a: &Integer, b: &Integer) -> Result<Integer, EvaluationError> {
        self.budget.charge(1)?;
        self.size(a.bit_len().max(b.bit_len()).saturating_add(1))?;
        Ok(a + b)
    }

    pub(crate) fn divide(
        &mut self,
        a: &Integer,
        b: &Integer,
    ) -> Result<(Integer, Integer), EvaluationError> {
        self.budget.charge(1)?;
        self.size(a.bit_len())?;
        self.size(b.bit_len())?;
        a.div_rem_euclidean(b)
            .ok_or(EvaluationError::DivisionByZero)
    }
}

fn magnitude(n: &Integer) -> Integer {
    if n < &Integer::zero() { -n } else { n.clone() }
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

fn admit(ctx: &EvaluationContext, a: &Integer, b: &Integer) -> Result<u64, EvaluationError> {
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
    let result = generate_bezout(a, b, cap, &mut meter)?;
    verify_with_meter(a, b, &result, cap, &mut meter)?;
    Ok(result)
}

fn generate_bezout(
    a: &Integer,
    b: &Integer,
    cap: u64,
    meter: &mut Meter,
) -> Result<IntegerBezout, IntegerCongruenceError> {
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
    Ok(IntegerBezout {
        gcd: r0,
        u: restore_sign(u0, a),
        v: restore_sign(v0, b),
        divisions,
    })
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
        if r1.is_zero() || step.quotient < zero || step.remainder < zero || step.remainder >= r1 {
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
    if !meter.divide(a, &evidence.gcd)?.1.is_zero() || !meter.divide(b, &evidence.gcd)?.1.is_zero()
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModularInverse {
    /// None proves the input is a nonunit, using the accompanying gcd.
    pub inverse: Option<Integer>,
    pub bezout: IntegerBezout,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModularPowerStep {
    pub exponent_division: IntegerDivision,
    pub multiply: Option<IntegerDivision>,
    pub square: Option<IntegerDivision>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModularPower {
    /// None denotes a negative exponent applied to a certified nonunit.
    pub value: Option<Integer>,
    pub inverse: Option<ModularInverse>,
    pub initial: Option<IntegerDivision>,
    pub steps: Vec<ModularPowerStep>,
}

fn admit_modulus(
    ctx: &EvaluationContext,
    a: &Integer,
    m: &Integer,
) -> Result<u64, IntegerCongruenceError> {
    if m <= &Integer::one() {
        return Err(IntegerCongruenceError::InvalidModulus);
    }
    if m.bit_len() > ctx.limits().max_scalar_bits.min(2048) {
        return Err(EvaluationError::Limit(ResourceLimitKind::ScalarBits).into());
    }
    Ok(admit(ctx, a, m)?)
}

fn generate_inverse(
    a: &Integer,
    m: &Integer,
    cap: u64,
    meter: &mut Meter,
) -> Result<ModularInverse, IntegerCongruenceError> {
    let bezout = generate_bezout(a, m, cap, meter)?;
    let inverse = if bezout.gcd.is_one() {
        Some(meter.divide(&bezout.u, m)?.1)
    } else {
        None
    };
    Ok(ModularInverse { inverse, bezout })
}

fn verify_inverse(
    a: &Integer,
    m: &Integer,
    evidence: &ModularInverse,
    cap: u64,
    meter: &mut Meter,
) -> Result<(), IntegerCongruenceError> {
    verify_with_meter(a, m, &evidence.bezout, cap, meter)?;
    match &evidence.inverse {
        Some(value) => {
            meter.size(value.bit_len())?;
            if !evidence.bezout.gcd.is_one() || value < &Integer::zero() || value >= m {
                return Err(IntegerCongruenceError::InvalidCertificate);
            }
            let product = meter.mul(a, value)?;
            if !meter.divide(&product, m)?.1.is_one() {
                return Err(IntegerCongruenceError::InvalidCertificate);
            }
        }
        None if !evidence.bezout.gcd.is_one() => {}
        None => return Err(IntegerCongruenceError::InvalidCertificate),
    }
    Ok(())
}

/// Exact inverse in Z/mZ, m >= 2, or checked nonunit evidence.
pub fn integer_modular_inverse(
    ctx: &EvaluationContext,
    a: &Integer,
    m: &Integer,
) -> Result<ModularInverse, IntegerCongruenceError> {
    let cap = admit_modulus(ctx, a, m)?;
    let mut meter = Meter::new(ctx);
    let result = generate_inverse(a, m, cap, &mut meter)?;
    verify_inverse(a, m, &result, cap, &mut meter)?;
    Ok(result)
}

pub fn verify_integer_modular_inverse(
    ctx: &EvaluationContext,
    a: &Integer,
    m: &Integer,
    evidence: &ModularInverse,
) -> Result<(), IntegerCongruenceError> {
    let cap = admit_modulus(ctx, a, m)?;
    verify_inverse(a, m, evidence, cap, &mut Meter::new(ctx))
}

fn division(
    meter: &mut Meter,
    a: &Integer,
    d: &Integer,
) -> Result<IntegerDivision, EvaluationError> {
    let (quotient, remainder) = meter.divide(a, d)?;
    Ok(IntegerDivision {
        quotient,
        remainder,
    })
}

fn check_division(
    meter: &mut Meter,
    a: &Integer,
    d: &Integer,
    claim: &IntegerDivision,
) -> Result<(), IntegerCongruenceError> {
    meter.size(claim.quotient.bit_len())?;
    meter.size(claim.remainder.bit_len())?;
    if claim.remainder < Integer::zero() || &claim.remainder >= d {
        return Err(IntegerCongruenceError::InvalidCertificate);
    }
    let product = meter.mul(&claim.quotient, d)?;
    if &meter.add(&product, &claim.remainder)? != a {
        return Err(IntegerCongruenceError::InvalidCertificate);
    }
    Ok(())
}

fn admit_power(
    ctx: &EvaluationContext,
    a: &Integer,
    e: &Integer,
    m: &Integer,
) -> Result<u64, IntegerCongruenceError> {
    let cap = admit_modulus(ctx, a, m)?;
    admit(ctx, e, m)?;
    Ok(cap)
}

/// Exact signed modular exponentiation. Exponent zero is the empty
/// product, including when the base is zero. Negative exponents require units.
pub fn integer_modular_power(
    ctx: &EvaluationContext,
    a: &Integer,
    e: &Integer,
    m: &Integer,
) -> Result<ModularPower, IntegerCongruenceError> {
    let cap = admit_power(ctx, a, e, m)?;
    let mut meter = Meter::new(ctx);
    let inverse = if e < &Integer::zero() {
        Some(generate_inverse(a, m, cap, &mut meter)?)
    } else {
        None
    };
    let mut result = ModularPower {
        value: None,
        inverse,
        initial: None,
        steps: Vec::new(),
    };
    let effective = match &result.inverse {
        Some(proof) => proof.inverse.as_ref(),
        None => Some(a),
    };
    if let Some(base) = effective {
        let initial = division(&mut meter, base, m)?;
        let mut b = initial.remainder.clone();
        result.initial = Some(initial);
        let mut n = magnitude(e);
        let mut r = Integer::one();
        let two = Integer::from(2);
        while !n.is_zero() {
            let exponent_division = division(&mut meter, &n, &two)?;
            let multiply = if exponent_division.remainder.is_one() {
                let product = meter.mul(&r, &b)?;
                let reduced = division(&mut meter, &product, m)?;
                r = reduced.remainder.clone();
                Some(reduced)
            } else {
                None
            };
            let square = if !exponent_division.quotient.is_zero() {
                let product = meter.mul(&b, &b)?;
                let reduced = division(&mut meter, &product, m)?;
                b = reduced.remainder.clone();
                Some(reduced)
            } else {
                None
            };
            n = exponent_division.quotient.clone();
            result.steps.push(ModularPowerStep {
                exponent_division,
                multiply,
                square,
            });
        }
        result.value = Some(r);
    }
    verify_power(a, e, m, &result, cap, &mut meter)?;
    Ok(result)
}

pub fn verify_integer_modular_power(
    ctx: &EvaluationContext,
    a: &Integer,
    e: &Integer,
    m: &Integer,
    evidence: &ModularPower,
) -> Result<(), IntegerCongruenceError> {
    let cap = admit_power(ctx, a, e, m)?;
    verify_power(a, e, m, evidence, cap, &mut Meter::new(ctx))
}

fn verify_power(
    a: &Integer,
    e: &Integer,
    m: &Integer,
    evidence: &ModularPower,
    cap: u64,
    meter: &mut Meter,
) -> Result<(), IntegerCongruenceError> {
    let invalid = IntegerCongruenceError::InvalidCertificate;
    meter.budget.charge(1)?;
    let effective = match (&evidence.inverse, e < &Integer::zero()) {
        (Some(proof), true) => {
            verify_inverse(a, m, proof, cap, meter)?;
            proof.inverse.as_ref()
        }
        (None, false) => Some(a),
        _ => return Err(invalid),
    };
    let Some(base) = effective else {
        return if evidence.value.is_none()
            && evidence.initial.is_none()
            && evidence.steps.is_empty()
        {
            Ok(())
        } else {
            Err(invalid)
        };
    };
    if evidence.steps.len() as u64 > e.bit_len() {
        return Err(invalid);
    }
    let initial = evidence.initial.as_ref().ok_or(invalid)?;
    check_division(meter, base, m, initial)?;
    let mut b = initial.remainder.clone();
    let mut n = magnitude(e);
    let mut r = Integer::one();
    let two = Integer::from(2);
    for step in &evidence.steps {
        if n.is_zero() {
            return Err(invalid);
        }
        check_division(meter, &n, &two, &step.exponent_division)?;
        match (&step.multiply, step.exponent_division.remainder.is_one()) {
            (Some(reduction), true) => {
                let product = meter.mul(&r, &b)?;
                check_division(meter, &product, m, reduction)?;
                r = reduction.remainder.clone();
            }
            (None, false) => {}
            _ => return Err(invalid),
        }
        match (&step.square, step.exponent_division.quotient.is_zero()) {
            (Some(reduction), false) => {
                let product = meter.mul(&b, &b)?;
                check_division(meter, &product, m, reduction)?;
                b = reduction.remainder.clone();
            }
            (None, true) => {}
            _ => return Err(invalid),
        }
        n = step.exponent_division.quotient.clone();
    }
    let value = evidence.value.as_ref().ok_or(invalid)?;
    meter.size(value.bit_len())?;
    if !n.is_zero() || value != &r {
        return Err(invalid);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerCongruence {
    pub residue: Integer,
    pub modulus: Integer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CrtStep {
    pub bezout: IntegerBezout,
    /// None proves inconsistency at this intersection.
    pub combined: Option<IntegerCongruence>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IntegerCrt {
    /// The unique canonical coset modulo the LCM, or an empty intersection.
    pub solution: Option<IntegerCongruence>,
    pub steps: Vec<CrtStep>,
}

fn admit_crt(
    ctx: &EvaluationContext,
    inputs: &[IntegerCongruence],
) -> Result<(), IntegerCongruenceError> {
    if !(2..=16).contains(&inputs.len()) {
        return Err(IntegerCongruenceError::InvalidInput);
    }
    for input in inputs {
        if input.modulus <= Integer::zero() {
            return Err(IntegerCongruenceError::InvalidModulus);
        }
        admit(ctx, &input.residue, &input.modulus)?;
    }
    Ok(())
}

fn normalize_congruence(
    meter: &mut Meter,
    input: &IntegerCongruence,
) -> Result<IntegerCongruence, EvaluationError> {
    Ok(IntegerCongruence {
        residue: meter.divide(&input.residue, &input.modulus)?.1,
        modulus: input.modulus.clone(),
    })
}

/// Intersect two to sixteen exact integer congruences, including noncoprime
/// moduli and modulus one. Each intersection carries a checked gcd witness.
pub fn solve_integer_crt(
    ctx: &EvaluationContext,
    inputs: &[IntegerCongruence],
) -> Result<IntegerCrt, IntegerCongruenceError> {
    admit_crt(ctx, inputs)?;
    let mut meter = Meter::new(ctx);
    let mut current = normalize_congruence(&mut meter, &inputs[0])?;
    let mut steps = Vec::new();
    let mut inconsistent = false;
    for input in &inputs[1..] {
        let next = normalize_congruence(&mut meter, input)?;
        let cap = admit(ctx, &current.modulus, &next.modulus)?;
        let bezout = generate_bezout(&current.modulus, &next.modulus, cap, &mut meter)?;
        let delta = meter.sub(&next.residue, &current.residue)?;
        let (delta_g, remainder) = meter.divide(&delta, &bezout.gcd)?;
        if !remainder.is_zero() {
            steps.push(CrtStep {
                bezout,
                combined: None,
            });
            inconsistent = true;
            break;
        }
        let reduced_n = meter.divide(&next.modulus, &bezout.gcd)?.0;
        let period = meter.mul(&current.modulus, &reduced_n)?;
        let multiplier = meter.mul(&delta_g, &bezout.u)?;
        let t = meter.divide(&multiplier, &reduced_n)?.1;
        let offset = meter.mul(&current.modulus, &t)?;
        let representative = meter.add(&current.residue, &offset)?;
        current = IntegerCongruence {
            residue: meter.divide(&representative, &period)?.1,
            modulus: period,
        };
        admit(ctx, &current.residue, &current.modulus)?;
        steps.push(CrtStep {
            bezout,
            combined: Some(current.clone()),
        });
    }
    let result = IntegerCrt {
        solution: if inconsistent { None } else { Some(current) },
        steps,
    };
    verify_crt_with_meter(ctx, inputs, &result, &mut meter)?;
    Ok(result)
}

pub fn verify_integer_crt(
    ctx: &EvaluationContext,
    inputs: &[IntegerCongruence],
    evidence: &IntegerCrt,
) -> Result<(), IntegerCongruenceError> {
    admit_crt(ctx, inputs)?;
    verify_crt_with_meter(ctx, inputs, evidence, &mut Meter::new(ctx))
}

fn verify_crt_with_meter(
    ctx: &EvaluationContext,
    inputs: &[IntegerCongruence],
    evidence: &IntegerCrt,
    meter: &mut Meter,
) -> Result<(), IntegerCongruenceError> {
    let invalid = IntegerCongruenceError::InvalidCertificate;
    meter.charge(1)?;
    if evidence.steps.is_empty() || evidence.steps.len() >= inputs.len() {
        return Err(invalid);
    }
    let mut current = normalize_congruence(meter, &inputs[0])?;
    for (index, (input, step)) in inputs[1..].iter().zip(&evidence.steps).enumerate() {
        let next = normalize_congruence(meter, input)?;
        let cap = admit(ctx, &current.modulus, &next.modulus)?;
        verify_with_meter(&current.modulus, &next.modulus, &step.bezout, cap, meter)?;
        let delta = meter.sub(&next.residue, &current.residue)?;
        let (_, remainder) = meter.divide(&delta, &step.bezout.gcd)?;
        if !remainder.is_zero() {
            return if step.combined.is_none()
                && evidence.solution.is_none()
                && index + 1 == evidence.steps.len()
            {
                Ok(())
            } else {
                Err(invalid)
            };
        }
        let combined = step.combined.as_ref().ok_or(invalid)?;
        admit(ctx, &combined.residue, &combined.modulus)?;
        let reduced_n = meter.divide(&next.modulus, &step.bezout.gcd)?.0;
        let period = meter.mul(&current.modulus, &reduced_n)?;
        if combined.modulus != period
            || combined.residue < Integer::zero()
            || combined.residue >= period
            || meter.divide(&combined.residue, &current.modulus)?.1 != current.residue
            || meter.divide(&combined.residue, &next.modulus)?.1 != next.residue
        {
            return Err(invalid);
        }
        current = combined.clone();
    }
    if evidence.steps.len() + 1 != inputs.len() || evidence.solution.as_ref() != Some(&current) {
        return Err(invalid);
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum IntegerLinearSolutions {
    Empty,
    AllPairs,
    /// (x,y)=(base_x,base_y)+t*(step_x,step_y), t in Z.
    Family {
        base_x: Integer,
        base_y: Integer,
        step_x: Integer,
        step_y: Integer,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinearDiophantine {
    pub solutions: IntegerLinearSolutions,
    pub bezout: Option<IntegerBezout>,
}

/// Complete two-variable linear integer equation ax+by=c.
pub fn solve_linear_diophantine(
    ctx: &EvaluationContext,
    a: &Integer,
    b: &Integer,
    c: &Integer,
) -> Result<LinearDiophantine, IntegerCongruenceError> {
    let cap = admit(ctx, a, b)?;
    admit(ctx, c, c)?;
    let mut meter = Meter::new(ctx);
    let result = if a.is_zero() && b.is_zero() {
        LinearDiophantine {
            solutions: if c.is_zero() {
                IntegerLinearSolutions::AllPairs
            } else {
                IntegerLinearSolutions::Empty
            },
            bezout: None,
        }
    } else {
        let bezout = generate_bezout(a, b, cap, &mut meter)?;
        let (scale, remainder) = meter.divide(c, &bezout.gcd)?;
        let solutions = if remainder.is_zero() {
            let base_x = meter.mul(&bezout.u, &scale)?;
            let base_y = meter.mul(&bezout.v, &scale)?;
            let step_x = meter.divide(b, &bezout.gcd)?.0;
            let step_y = -meter.divide(a, &bezout.gcd)?.0;
            IntegerLinearSolutions::Family {
                base_x,
                base_y,
                step_x,
                step_y,
            }
        } else {
            IntegerLinearSolutions::Empty
        };
        LinearDiophantine {
            solutions,
            bezout: Some(bezout),
        }
    };
    verify_diophantine_with_meter(ctx, a, b, c, &result, cap, &mut meter)?;
    Ok(result)
}

pub fn verify_linear_diophantine(
    ctx: &EvaluationContext,
    a: &Integer,
    b: &Integer,
    c: &Integer,
    evidence: &LinearDiophantine,
) -> Result<(), IntegerCongruenceError> {
    let cap = admit(ctx, a, b)?;
    admit(ctx, c, c)?;
    verify_diophantine_with_meter(ctx, a, b, c, evidence, cap, &mut Meter::new(ctx))
}

fn verify_diophantine_with_meter(
    ctx: &EvaluationContext,
    a: &Integer,
    b: &Integer,
    c: &Integer,
    evidence: &LinearDiophantine,
    cap: u64,
    meter: &mut Meter,
) -> Result<(), IntegerCongruenceError> {
    let invalid = IntegerCongruenceError::InvalidCertificate;
    meter.charge(1)?;
    if a.is_zero() && b.is_zero() {
        return if evidence.bezout.is_none()
            && if c.is_zero() {
                evidence.solutions == IntegerLinearSolutions::AllPairs
            } else {
                evidence.solutions == IntegerLinearSolutions::Empty
            }
        {
            Ok(())
        } else {
            Err(invalid)
        };
    }
    let bezout = evidence.bezout.as_ref().ok_or(invalid)?;
    verify_with_meter(a, b, bezout, cap, meter)?;
    let (_, remainder) = meter.divide(c, &bezout.gcd)?;
    if !remainder.is_zero() {
        return if evidence.solutions == IntegerLinearSolutions::Empty {
            Ok(())
        } else {
            Err(invalid)
        };
    }
    let IntegerLinearSolutions::Family {
        base_x,
        base_y,
        step_x,
        step_y,
    } = &evidence.solutions
    else {
        return Err(invalid);
    };
    admit(ctx, base_x, base_y)?;
    admit(ctx, step_x, step_y)?;
    // The canonical direction is primitive because a/g and b/g are coprime.
    if *step_x != meter.divide(b, &bezout.gcd)?.0
        || *step_y != -meter.divide(a, &bezout.gcd)?.0
    {
        return Err(invalid);
    }
    let ax = meter.mul(a, base_x)?;
    let by = meter.mul(b, base_y)?;
    if &meter.add(&ax, &by)? != c {
        return Err(invalid);
    }
    Ok(())
}
