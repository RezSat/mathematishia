//! Checked completing-the-square records for total quadratic equations.
//!
//! The source operands remain attached to the equivalent square equation.
//! Root classification uses a separately verified native solution certificate.

use mathema::{DomainExpression, Integer, Rational, ScalarDomain, Symbol};

use super::{Budget, StepLimits, StepRecordError, check_name, teaching::TeachingSource};
use crate::{
    CertifiedSolutionSet, RationalPolynomial, SolutionCertificateError, SolutionSetCertificate,
    verify_solution_set,
};

/// An exact derivation for an admitted source equation:
///
/// 1. Subtract the right operand from the left and set the residual to zero.
/// 2. Divide by its nonzero leading coefficient and complete the square:
///    `(x + shift)^2 = squared_value`.
/// 3. Classify all solutions in the source domain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuadraticTeachingTrace {
    pub source: TeachingSource,
    pub residual: RationalPolynomial,
    pub leading_coefficient: Rational,
    pub shift: Rational,
    pub squared_value: Rational,
    pub solutions: CertifiedSolutionSet,
}

/// Project the equivalent square equation and independently checked roots.
/// Only total, construction-bound quadratic equations over Q, R or C are
/// admitted. A normalized polynomial does not attest erased source restrictions.
pub fn record_quadratic_steps(
    left: &DomainExpression,
    right: &DomainExpression,
    variable: &Symbol,
    domain: ScalarDomain,
    certificate: &SolutionSetCertificate,
    limits: StepLimits,
) -> Result<QuadraticTeachingTrace, StepRecordError> {
    let mut budget = Budget::new(limits);
    budget.check_steps(3)?;
    check_name(variable)?;
    if domain == ScalarDomain::Integer
        || [left, right].iter().any(|source| {
            source.construction_domain() != Some(domain)
                || source.has_external_history()
                || !source.conditions().is_empty()
        })
    {
        return Err(StepRecordError::UnsupportedDomain);
    }
    budget.expression(left.expression())?;
    budget.expression(right.expression())?;
    let lhs = budget.work.convert(left.expression(), variable)?;
    let rhs = budget.work.convert(right.expression(), variable)?;
    let residual = budget.work.subtract(&lhs, &rhs)?;
    budget.polynomial(&residual)?;
    let [c, b, a] = residual.coefficients() else {
        return Err(StepRecordError::UnsupportedDomain);
    };

    // After dividing by a ≠ 0, add (b/(2a))² to both sides.
    let two = Rational::from(Integer::from(2));
    let twice_a = budget.work.multiply_scalar(&two, a)?;
    let shift = budget.work.quotient(b, &twice_a)?;
    let shift_squared = budget.work.multiply_scalar(&shift, &shift)?;
    let normalized_constant = budget.work.quotient(c, a)?;
    let squared_value = budget
        .work
        .subtract_scalar(&shift_squared, &normalized_constant)?;

    if !matches!(
        certificate.solutions,
        CertifiedSolutionSet::None | CertifiedSolutionSet::Finite(_)
    ) || !verify_solution_set(&budget.context, left, right, variable, domain, certificate)
        .map_err(|error| match error {
            SolutionCertificateError::Evaluation(error) => error.into(),
            _ => StepRecordError::InvalidEvidence,
        })?
    {
        return Err(StepRecordError::InvalidEvidence);
    }

    Ok(QuadraticTeachingTrace {
        source: TeachingSource::Polynomial {
            left: left.clone(),
            right: right.clone(),
            variable: variable.clone(),
            domain,
        },
        leading_coefficient: a.clone(),
        residual,
        shift,
        squared_value,
        solutions: certificate.solutions.clone(),
    })
}

/// Verify every field against the external source and checked native evidence.
pub fn verify_quadratic_steps(
    left: &DomainExpression,
    right: &DomainExpression,
    variable: &Symbol,
    domain: ScalarDomain,
    certificate: &SolutionSetCertificate,
    claimed: &QuadraticTeachingTrace,
    limits: StepLimits,
) -> Result<(), StepRecordError> {
    let expected = record_quadratic_steps(left, right, variable, domain, certificate, limits)?;
    if expected == *claimed {
        Ok(())
    } else {
        Err(StepRecordError::InvalidRecord)
    }
}
