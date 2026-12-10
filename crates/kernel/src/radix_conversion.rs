//! Exact typed radix conversion; no change to the expression parser.

use std::collections::BTreeMap;

use mathema::{Integer, Rational};

use crate::integer_congruence::Meter;
use crate::{EvaluationContext, EvaluationError, IntegerDivision};

const MAX_DIGITS: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RadixError {
    InvalidDigits,
    InvalidCertificate,
    DigitLimit,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for RadixError {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadixDigits {
    pub radix: u8,
    pub negative: bool,
    pub integer: String,
    pub prefix: String,
    pub repeat: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RadixExpansion {
    pub digits: RadixDigits,
    /// Division of the absolute numerator by the positive denominator.
    pub integer_division: IntegerDivision,
    /// One division of radix times the current remainder per fractional digit.
    pub fractional_divisions: Vec<IntegerDivision>,
}

fn digit_value(digit: u8) -> Option<u8> {
    match digit {
        b'0'..=b'9' => Some(digit - b'0'),
        b'A'..=b'Z' => Some(digit - b'A' + 10),
        b'a'..=b'z' => Some(digit - b'a' + 10),
        _ => None,
    }
}

fn digit_char(value: &Integer) -> Result<char, RadixError> {
    let index = value
        .try_i64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|&n| n < 36)
        .ok_or(RadixError::InvalidCertificate)?;
    Ok(char::from(b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ"[index]))
}

fn validate(digits: &RadixDigits) -> Result<(), RadixError> {
    if !(2..=36).contains(&digits.radix)
        || digits.integer.is_empty()
        || digits.repeat.as_ref().is_some_and(String::is_empty)
    {
        return Err(RadixError::InvalidDigits);
    }
    let total = digits
        .integer
        .len()
        .saturating_add(digits.prefix.len())
        .saturating_add(digits.repeat.as_ref().map_or(0, String::len));
    if total > MAX_DIGITS {
        return Err(RadixError::DigitLimit);
    }
    for d in digits
        .integer
        .bytes()
        .chain(digits.prefix.bytes())
        .chain(digits.repeat.as_deref().unwrap_or("").bytes())
    {
        if digit_value(d).is_none_or(|v| v >= digits.radix) {
            return Err(RadixError::InvalidDigits);
        }
    }
    Ok(())
}

fn fold_digits(
    meter: &mut Meter,
    text: &str,
    base: &Integer,
    mut value: Integer,
) -> Result<Integer, RadixError> {
    for d in text.bytes() {
        let digit = digit_value(d).ok_or(RadixError::InvalidDigits)?;
        let product = meter.mul(&value, base)?;
        value = meter.add(&product, &Integer::from(digit))?;
    }
    Ok(value)
}

fn power(meter: &mut Meter, base: &Integer, n: usize) -> Result<Integer, EvaluationError> {
    let mut result = Integer::one();
    for _ in 0..n {
        result = meter.mul(&result, base)?;
    }
    Ok(result)
}

fn components(
    meter: &mut Meter,
    digits: &RadixDigits,
) -> Result<(Integer, Integer), RadixError> {
    validate(digits)?;
    let b = Integer::from(digits.radix);
    let integer = fold_digits(meter, &digits.integer, &b, Integer::zero())?;
    let mut numerator = fold_digits(meter, &digits.prefix, &b, integer)?;
    let mut denominator = power(meter, &b, digits.prefix.len())?;
    if let Some(repeat) = &digits.repeat {
        let r = fold_digits(meter, repeat, &b, Integer::zero())?;
        let cycle_power = power(meter, &b, repeat.len())?;
        let cycle = meter.sub(&cycle_power, &Integer::one())?;
        let product = meter.mul(&numerator, &cycle)?;
        numerator = meter.add(&product, &r)?;
        denominator = meter.mul(&denominator, &cycle)?;
    }
    if digits.negative {
        numerator = -numerator;
    }
    Ok((numerator, denominator))
}

fn check_value(
    meter: &mut Meter,
    numerator: &Integer,
    denominator: &Integer,
    value: &Rational,
) -> Result<(), RadixError> {
    let left = meter.mul(numerator, value.denominator())?;
    let right = meter.mul(denominator, value.numerator())?;
    if left != right {
        return Err(RadixError::InvalidCertificate);
    }
    Ok(())
}

pub fn parse_radix(
    ctx: &EvaluationContext,
    digits: &RadixDigits,
) -> Result<Rational, RadixError> {
    let mut meter = Meter::new(ctx);
    let (numerator, denominator) = components(&mut meter, digits)?;
    meter.charge(1)?;
    let value = Rational::new(numerator.clone(), denominator.clone())
        .map_err(|_| RadixError::InvalidDigits)?;
    ctx.check_rational(&value)?;
    check_value(&mut meter, &numerator, &denominator, &value)?;
    Ok(value)
}

pub fn verify_radix_value(
    ctx: &EvaluationContext,
    digits: &RadixDigits,
    value: &Rational,
) -> Result<(), RadixError> {
    ctx.check_rational(value)?;
    let mut meter = Meter::new(ctx);
    let (numerator, denominator) = components(&mut meter, digits)?;
    check_value(&mut meter, &numerator, &denominator, value)
}

fn division(
    meter: &mut Meter,
    a: &Integer,
    b: &Integer,
) -> Result<IntegerDivision, EvaluationError> {
    let (quotient, remainder) = meter.divide(a, b)?;
    Ok(IntegerDivision {
        quotient,
        remainder,
    })
}

fn magnitude(n: &Integer) -> Integer {
    if n < &Integer::zero() { -n } else { n.clone() }
}

fn integer_text(
    meter: &mut Meter,
    mut n: Integer,
    b: &Integer,
) -> Result<String, RadixError> {
    if n.is_zero() {
        return Ok("0".to_owned());
    }
    let mut reversed = Vec::new();
    while !n.is_zero() {
        if reversed.len() >= MAX_DIGITS {
            return Err(RadixError::DigitLimit);
        }
        let (q, r) = meter.divide(&n, b)?;
        reversed.push(digit_char(&r)?);
        n = q;
    }
    Ok(reversed.into_iter().rev().collect())
}

pub fn expand_radix(
    ctx: &EvaluationContext,
    value: &Rational,
    radix: u8,
) -> Result<RadixExpansion, RadixError> {
    if !(2..=36).contains(&radix) {
        return Err(RadixError::InvalidDigits);
    }
    ctx.check_rational(value)?;
    let mut meter = Meter::new(ctx);
    let base = Integer::from(radix);
    let den = value.denominator();
    let integer_division = division(&mut meter, &magnitude(value.numerator()), den)?;
    let integer = integer_text(&mut meter, integer_division.quotient.clone(), &base)?;
    let mut remainder = integer_division.remainder.clone();
    let mut seen = BTreeMap::new();
    let mut fraction = String::new();
    let mut divisions = Vec::new();
    let cycle = loop {
        if remainder.is_zero() {
            break None;
        }
        if let Some(&index) = seen.get(&remainder) {
            break Some(index);
        }
        if integer.len() + fraction.len() >= MAX_DIGITS {
            return Err(RadixError::DigitLimit);
        }
        seen.insert(remainder.clone(), fraction.len());
        let scaled = meter.mul(&remainder, &base)?;
        let step = division(&mut meter, &scaled, den)?;
        fraction.push(digit_char(&step.quotient)?);
        remainder = step.remainder.clone();
        divisions.push(step);
    };
    let repeat = cycle.map(|index| fraction.split_off(index));
    let result = RadixExpansion {
        digits: RadixDigits {
            radix,
            negative: value.numerator() < &Integer::zero(),
            integer,
            prefix: fraction,
            repeat,
        },
        integer_division,
        fractional_divisions: divisions,
    };
    verify_expansion_with_meter(value, &result, &mut meter)?;
    Ok(result)
}

pub fn verify_radix_expansion(
    ctx: &EvaluationContext,
    value: &Rational,
    evidence: &RadixExpansion,
) -> Result<(), RadixError> {
    ctx.check_rational(value)?;
    verify_expansion_with_meter(value, evidence, &mut Meter::new(ctx))
}

fn check_division(
    meter: &mut Meter,
    a: &Integer,
    d: &Integer,
    claim: &IntegerDivision,
) -> Result<(), RadixError> {
    meter.size(claim.quotient.bit_len())?;
    meter.size(claim.remainder.bit_len())?;
    if claim.quotient < Integer::zero()
        || claim.remainder < Integer::zero()
        || &claim.remainder >= d
    {
        return Err(RadixError::InvalidCertificate);
    }
    let product = meter.mul(&claim.quotient, d)?;
    if &meter.add(&product, &claim.remainder)? != a {
        return Err(RadixError::InvalidCertificate);
    }
    Ok(())
}

fn verify_expansion_with_meter(
    value: &Rational,
    evidence: &RadixExpansion,
    meter: &mut Meter,
) -> Result<(), RadixError> {
    let digits = &evidence.digits;
    validate(digits)?;
    if digits.negative != (value.numerator() < &Integer::zero())
        || (digits.integer.len() > 1 && digits.integer.starts_with('0'))
    {
        return Err(RadixError::InvalidCertificate);
    }
    let base = Integer::from(digits.radix);
    let den = value.denominator();
    let magnitude = magnitude(value.numerator());
    check_division(meter, &magnitude, den, &evidence.integer_division)?;
    let canonical_integer = integer_text(meter, evidence.integer_division.quotient.clone(), &base)?;
    if canonical_integer != digits.integer {
        return Err(RadixError::InvalidCertificate);
    }
    let fraction = digits
        .prefix
        .bytes()
        .chain(digits.repeat.as_deref().unwrap_or("").bytes());
    let count = digits.prefix.len() + digits.repeat.as_ref().map_or(0, String::len);
    if count != evidence.fractional_divisions.len() {
        return Err(RadixError::InvalidCertificate);
    }
    let mut remainder = evidence.integer_division.remainder.clone();
    let mut seen = BTreeMap::new();
    for (index, (d, step)) in fraction.zip(&evidence.fractional_divisions).enumerate() {
        if remainder.is_zero() || seen.insert(remainder.clone(), index).is_some() {
            return Err(RadixError::InvalidCertificate);
        }
        let scaled = meter.mul(&remainder, &base)?;
        check_division(meter, &scaled, den, step)?;
        if digit_char(&step.quotient)? != char::from(d) || step.quotient >= base {
            return Err(RadixError::InvalidCertificate);
        }
        remainder = step.remainder.clone();
    }
    match &digits.repeat {
        None if remainder.is_zero() => Ok(()),
        Some(_) if seen.get(&remainder) == Some(&digits.prefix.len()) => Ok(()),
        _ => Err(RadixError::InvalidCertificate),
    }
}
