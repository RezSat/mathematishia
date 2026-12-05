//! Source-checked projections for the opt-in school mathematics strategies.

use super::solution::{SolutionHeader, solution_envelope};
use super::*;
use crate::step_records::teaching::{TeachingCoverage, TeachingEvidence, TeachingTrace};
mod analytic;
mod teaching;
use crate::absolute_equations::{
    PiecewiseAffine, PiecewiseBranch, PiecewiseEquation, PiecewiseEquationError, PiecewiseInterval,
};
use crate::analytic_semantics::{
    DomainPreconditionError, DomainPreconditionReport, PrincipalSquareRootValue,
};
use crate::calculus_rule_checks::RationalCalculusError;
use crate::elementary_integration::polynomial_analytic::{
    PolynomialSubstitutionPrimitive, PolynomialTrigonometricPrimitive,
};
use crate::limits::{AnalyticLimitError, InfinityEnd, LimitLeadingTerm, StandardLimitRule};
use crate::polynomial_equation_dispatch::{
    PolynomialEquationError, PolynomialLiftEvidence, SchoolPolynomialResult,
};
use crate::trigonometry::{PeriodicFamily, PeriodicTrigEquation, TrigError, TrigLimits};
use crate::{CertifiedSolutionSet, PolynomialConversionError};
use teaching::{checked_trace, teaching_record};

#[derive(Debug)]
pub enum SchoolError {
    Evaluation(EvaluationError),
    Problem(ProblemError),
    Wire(ProblemWireError),
    Unsupported(String),
    Verification(String),
    Domain(String),
    Resource(String),
}

impl fmt::Display for SchoolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Evaluation(error) => error.fmt(f),
            Self::Problem(error) => error.fmt(f),
            Self::Wire(error) => error.fmt(f),
            Self::Unsupported(message)
            | Self::Verification(message)
            | Self::Domain(message)
            | Self::Resource(message) => f.write_str(message),
        }
    }
}

impl std::error::Error for SchoolError {}

impl From<ProblemWireError> for SchoolError {
    fn from(error: ProblemWireError) -> Self {
        Self::Wire(error)
    }
}

impl From<ProblemError> for SchoolError {
    fn from(error: ProblemError) -> Self {
        Self::Problem(error)
    }
}

impl From<EvaluationError> for SchoolError {
    fn from(error: EvaluationError) -> Self {
        Self::Evaluation(error)
    }
}

fn verified(ok: bool) -> Result<(), SchoolError> {
    if ok {
        Ok(())
    } else {
        Err(SchoolError::Verification(
            "school mathematics certificate failed verification".into(),
        ))
    }
}

fn bound(
    context: &EvaluationContext,
    source: &DomainExpression,
    domain: ScalarDomain,
) -> Result<(), SchoolError> {
    admit_source(context, source)?;
    if source.construction_domain() != Some(domain) || source.has_external_history() {
        return Err(SchoolError::Unsupported(
            "explicitly bound original source required".into(),
        ));
    }
    if source_is_refuted(source) {
        return Err(SchoolError::Domain(
            "original source has a refuted condition".into(),
        ));
    }
    Ok(())
}

fn envelope(
    status: &str,
    method: &str,
    request: impl FnOnce(&mut Encoder) -> WireResult,
    answer: impl FnOnce(&mut Encoder) -> WireResult,
    evidence: impl FnOnce(&mut Encoder) -> WireResult,
) -> Result<String, SchoolError> {
    let mut writer = Encoder::default();
    object!(writer,
        "schema_version" => |w| w.count(VERSION),
        "kind" => |w| w.string("checked_school_result"),
        "status" => |w| w.string(status),
        "method" => |w| w.string(method),
        "request" => request,
        "answer" => answer,
        "evidence" => evidence,
    )?;
    Ok(writer.text)
}

#[derive(Clone, Copy)]
enum Projection {
    V1,
    Unified { include_alternative: bool },
}

impl Projection {
    fn legacy(
        self,
        context: &EvaluationContext,
        request: &ProblemRequest,
    ) -> Result<String, SchoolError> {
        match self {
            Self::V1 => Ok(dispatch_problem(context, request)?.to_json()?),
            Self::Unified {
                include_alternative,
            } => ProblemResult::dispatch_solution_json(context, request, include_alternative),
        }
    }
}

struct SchoolHeader<'a> {
    operation: &'a str,
    domain: ScalarDomain,
    status: &'a str,
    method: &'a str,
    coverage: &'static str,
}

fn school_envelope(
    projection: Projection,
    header: SchoolHeader<'_>,
    request: impl FnOnce(&mut Encoder) -> WireResult,
    restrictions: impl FnOnce(&mut Encoder) -> WireResult,
    answer: impl FnOnce(&mut Encoder) -> WireResult,
    evidence: impl FnOnce(&mut Encoder) -> WireResult,
    steps: impl FnOnce(&mut Encoder) -> WireResult,
) -> Result<String, SchoolError> {
    match projection {
        Projection::V1 => envelope(header.status, header.method, request, answer, evidence),
        Projection::Unified {
            include_alternative,
        } => Ok(solution_envelope(
            SolutionHeader {
                operation: header.operation,
                method: Some(header.method),
                domain: header.domain,
                coverage: header.coverage,
            },
            request,
            restrictions,
            |w| {
                object!(w,
                    "status" => |w| w.string(header.status),
                    "answer" => answer,
                )
            },
            evidence,
            |w| {
                object!(w,
                    "status" => |w| w.string(if include_alternative {
                        "not_available"
                    } else {
                        "not_requested"
                    }),
                )
            },
            steps,
        )?),
    }
}

fn school_response(
    projection: Projection,
    request: &ProblemRequest,
    status: &str,
    method: &str,
    answer: impl FnOnce(&mut Encoder) -> WireResult,
    evidence: impl FnOnce(&mut Encoder) -> WireResult,
) -> Result<String, SchoolError> {
    school_response_with_trace(projection, request, status, method, answer, evidence, None)
}

fn school_response_with_trace(
    projection: Projection,
    request: &ProblemRequest,
    status: &str,
    method: &str,
    answer: impl FnOnce(&mut Encoder) -> WireResult,
    evidence: impl FnOnce(&mut Encoder) -> WireResult,
    trace: Option<&TeachingTrace>,
) -> Result<String, SchoolError> {
    school_envelope(
        projection,
        SchoolHeader {
            operation: request.operation.stable_id(),
            domain: request.domain,
            status,
            method,
            coverage: trace.map_or("local_evidence", |trace| match trace.coverage {
                TeachingCoverage::CheckedFinalAnswer => "checked_final_answer",
                TeachingCoverage::LocalEvidence => "local_evidence",
                TeachingCoverage::PartialTrace => "partial_trace",
                TeachingCoverage::CompleteTrace => "complete_trace",
            }),
        },
        |w| match projection {
            Projection::V1 => w.request(request),
            Projection::Unified { .. } => w.solution_request(request),
        },
        |w| w.array(&restrictions(&request.statement), Encoder::restriction),
        answer,
        evidence,
        |w| match trace {
            Some(trace) => write_teaching_trace(w, trace),
            None => w.raw("[]"),
        },
    )
}

pub(super) fn write_teaching_trace(w: &mut Encoder, trace: &TeachingTrace) -> WireResult {
    use crate::step_records::teaching::TeachingSource;
    let variable = match &trace.source {
        TeachingSource::Polynomial { variable, .. }
        | TeachingSource::RationalDerivative { variable, .. }
        | TeachingSource::RepeatedPoleIntegral { variable, .. }
        | TeachingSource::Inequality { variable, .. } => variable,
    };
    w.array(&trace.records, |w, record| {
        teaching_record(w, record, variable)
    })
}

fn conditional(source: &DomainExpression) -> &'static str {
    if source.conditions().is_empty() {
        "complete"
    } else {
        "conditional"
    }
}

fn polynomial_error(error: PolynomialEquationError) -> SchoolError {
    match error {
        PolynomialEquationError::Evaluation(error) => error.into(),
        PolynomialEquationError::Certificate(crate::SolutionCertificateError::Evaluation(
            error,
        )) => error.into(),
        PolynomialEquationError::UnsupportedDomain
        | PolynomialEquationError::Certificate(
            crate::SolutionCertificateError::UnsupportedDomain,
        ) => SchoolError::Unsupported(error.to_string()),
        _ => SchoolError::Verification(error.to_string()),
    }
}

fn calculus_error(error: RationalCalculusError) -> SchoolError {
    match error {
        RationalCalculusError::Evaluation(error) => error.into(),
        RationalCalculusError::NameLimit => SchoolError::Resource(error.to_string()),
        RationalCalculusError::NewExclusion | RationalCalculusError::DomainMismatch => {
            SchoolError::Domain(error.to_string())
        }
        RationalCalculusError::IncorrectCertificate | RationalCalculusError::IncorrectIdentity => {
            SchoolError::Verification(error.to_string())
        }
        _ => SchoolError::Unsupported(error.to_string()),
    }
}

fn integration_error(error: ElementaryIntegrationError) -> SchoolError {
    use ElementaryIntegrationError as E;
    match error {
        E::Evaluation(error) => error.into(),
        E::UnsupportedArgument(PolynomialConversionError::DegreeLimitExceeded) => {
            SchoolError::Resource(error.to_string())
        }
        E::Definedness(
            DefinednessError::NodeLimitExceeded | DefinednessError::ConditionLimitExceeded,
        ) => SchoolError::Resource(error.to_string()),
        E::UnsupportedForm
        | E::UnsupportedFunction
        | E::UnsupportedArgument(_)
        | E::NonAffineArgument
        | E::ZeroSlope
        | E::UnsupportedScalarDomain
        | E::UnsupportedNormalization => SchoolError::Unsupported(error.to_string()),
        E::MissingDomainCondition | E::Definedness(_) => SchoolError::Domain(error.to_string()),
        _ => SchoolError::Verification(error.to_string()),
    }
}

fn solution_status(value: &CertifiedSolutionSet) -> &'static str {
    match value {
        CertifiedSolutionSet::None => "no_solutions",
        CertifiedSolutionSet::AllAdmissible => "all_admissible",
        CertifiedSolutionSet::Finite(_) => "complete",
        CertifiedSolutionSet::Partial { .. } => "partial",
    }
}

fn solution_set(w: &mut Encoder, value: &CertifiedSolutionSet) -> WireResult {
    match value {
        CertifiedSolutionSet::None => {
            w.array::<PolynomialRootMultiplicity>(&[], Encoder::root_multiplicity)
        }
        CertifiedSolutionSet::Finite(roots) => w.array(roots, Encoder::root_multiplicity),
        CertifiedSolutionSet::Partial {
            roots,
            unresolved_cofactor,
        } => object!(w,
            "known_roots" => |w| w.array(roots, Encoder::root_multiplicity),
            "unresolved_cofactor" => |w| w.polynomial(unresolved_cofactor),
        ),
        CertifiedSolutionSet::AllAdmissible => w.raw("null"),
    }
}

fn pattern_json(
    projection: Projection,
    context: &EvaluationContext,
    request: &ProblemRequest,
    left: &DomainExpression,
    right: &DomainExpression,
    variable: &Symbol,
) -> Result<Option<String>, SchoolError> {
    if !left.conditions().is_empty() || !right.conditions().is_empty() {
        return Ok(None);
    }
    let proof =
        match context.solve_school_polynomial_equation(left, right, variable, request.domain) {
            Ok(Some(proof)) => proof,
            Ok(None)
            | Err(PolynomialEquationError::Evaluation(EvaluationError::Polynomial(
                PolynomialConversionError::OtherSymbol
                | PolynomialConversionError::UnsupportedFunction
                | PolynomialConversionError::UnsupportedPower,
            ))) => return Ok(None),
            Err(error) => return Err(polynomial_error(error)),
        };
    verified(
        context
            .verify_school_polynomial_equation(left, right, variable, request.domain, &proof)
            .map_err(polynomial_error)?,
    )?;
    let teaching = checked_trace(
        projection,
        context,
        TeachingEvidence::Polynomial {
            left,
            right,
            variable,
            domain: request.domain,
            result: &proof,
        },
    )?;
    Ok(Some(school_response_with_trace(
        projection,
        request,
        solution_status(proof.solutions()),
        proof.method_id(),
        |w| solution_set(w, proof.solutions()),
        |w| match &proof {
            SchoolPolynomialResult::Substitution(value) => object!(w,
                "original" => |w| w.polynomial(&value.original),
                "substitution_power" => |w| w.count(value.power),
                "outer_polynomial" => |w| w.polynomial(value.outer.original()),
                "lifts" => |w| w.array(&value.lifts, |w, lift| object!(w,
                    "factor" => |w| w.polynomial(&lift.factor),
                    "multiplicity" => |w| w.count(lift.multiplicity),
                    "kind" => |w| w.string(match &lift.evidence {
                        PolynomialLiftEvidence::Excluded(_) => "excluded",
                        PolynomialLiftEvidence::Quadratic(_) => "quadratic",
                        PolynomialLiftEvidence::FactorSearch(_) => "factor_search",
                    }),
                )),
            ),
            SchoolPolynomialResult::Factored(value) => object!(w,
                "original" => |w| w.polynomial(&value.original),
                "unit" => |w| w.rational(&value.unit),
                "factors" => |w| w.array(&value.factors, Encoder::polynomial),
            ),
        },
        teaching.as_ref(),
    )?))
}

fn rational_derivative_json(
    projection: Projection,
    context: &EvaluationContext,
    request: &ProblemRequest,
    source: &DomainExpression,
    variable: &Symbol,
) -> Result<Option<String>, SchoolError> {
    let trace = match context.differentiate_rational_domain_expression(source, variable) {
        Ok(trace) => trace,
        Err(
            RationalCalculusError::UnsupportedSymbol
            | RationalCalculusError::UnsupportedFunction
            | RationalCalculusError::UnsupportedExponent
            | RationalCalculusError::UnsupportedCondition,
        ) => return Ok(None),
        Err(error) => return Err(calculus_error(error)),
    };
    context
        .verify_rational_domain_derivative(source, variable, &trace)
        .map_err(calculus_error)?;
    let teaching = checked_trace(
        projection,
        context,
        TeachingEvidence::RationalDerivative {
            source,
            variable,
            result: &trace,
        },
    )?;
    Ok(Some(school_response_with_trace(
        projection,
        request,
        conditional(source),
        "calculus.rational_quotient_rule",
        |w| w.domain_expression(&trace[1].candidate),
        |w| {
            w.array(&trace, |w, step| object!(w,
            "rule" => |w| w.string(match step.relation {
                crate::RationalCalculusRelation::Derivative => "calculus.quotient_rule",
                crate::RationalCalculusRelation::Identity => "algebra.rational_simplification",
            }),
            "before" => |w| w.domain_expression(&step.source),
            "after" => |w| w.domain_expression(&step.candidate),
            "rational_value" => |w| w.rational_function(&step.value),
        ))
        },
        teaching.as_ref(),
    )?))
}

fn parts_json(
    projection: Projection,
    request: &ProblemRequest,
    proof: &PolynomialTrigonometricPrimitive,
) -> Result<String, SchoolError> {
    school_response(
        projection,
        request,
        conditional(proof.source()),
        "calculus.polynomial_trigonometric_parts",
        |w| w.domain_expression(proof.primitive()),
        |w| {
            object!(w,
                "slope" => |w| w.rational(proof.slope()),
                "intercept" => |w| w.rational(proof.intercept()),
                "sine_polynomial" => |w| w.polynomial(proof.sine_polynomial()),
                "cosine_polynomial" => |w| w.polynomial(proof.cosine_polynomial()),
                "reductions" => |w| w.array(proof.steps(), |w, step| object!(w,
                    "rule" => |w| w.string(step.rule().stable_id()),
                    "multiplier" => |w| w.polynomial(step.multiplier()),
                    "boundary" => |w| w.polynomial(step.boundary()),
                    "remainder" => |w| w.polynomial(step.remainder()),
                )),
            )
        },
    )
}

fn substitution_json(
    projection: Projection,
    request: &ProblemRequest,
    proof: &PolynomialSubstitutionPrimitive,
) -> Result<String, SchoolError> {
    school_response(
        projection,
        request,
        conditional(proof.source()),
        "calculus.polynomial_substitution",
        |w| w.domain_expression(proof.primitive()),
        |w| {
            object!(w,
                "rule" => |w| w.string(proof.rule().stable_id()),
                "inner" => |w| w.polynomial(proof.inner()),
                "inner_derivative" => |w| w.polynomial(proof.inner_derivative()),
                "scale" => |w| w.rational(proof.scale()),
            )
        },
    )
}

fn integral_json(
    projection: Projection,
    context: &EvaluationContext,
    request: &ProblemRequest,
    source: &DomainExpression,
    variable: &Symbol,
) -> Result<Option<String>, SchoolError> {
    if matches!(projection, Projection::Unified { .. }) && request.domain == ScalarDomain::Real {
        match context.integrate_real_logarithmic(source, variable) {
            Ok(proof) => {
                context
                    .verify_real_logarithmic_primitive(source, variable, &proof)
                    .map_err(integration_error)?;
                return Ok(Some(school_response(
                    projection,
                    request,
                    conditional(source),
                    proof.stable_id(),
                    |w| w.domain_expression(proof.primitive()),
                    |w| {
                        object!(w,
                            "numerator" => |w| w.polynomial(proof.numerator()),
                            "denominator" => |w| w.polynomial(proof.denominator()),
                            "polynomial_part" => |w| w.polynomial(proof.polynomial_part()),
                            "log_scale" => |w| w.rational(proof.log_scale()),
                            "constant_scope" => |w| w.string("one_arbitrary_constant_per_connected_component"),
                        )
                    },
                )?));
            }
            Err(error) => match integration_error(error) {
                SchoolError::Unsupported(_) => {}
                other => return Err(other),
            },
        }
        match context.integrate_real_partial_fractions(source, variable) {
            Ok(proof) => {
                context
                    .verify_real_partial_fraction_primitive(source, variable, &proof)
                    .map_err(integration_error)?;
                return Ok(Some(school_response(
                    projection,
                    request,
                    conditional(source),
                    proof.stable_id(),
                    |w| w.domain_expression(proof.primitive()),
                    |w| {
                        object!(w,
                            "numerator" => |w| w.polynomial(proof.numerator()),
                            "denominator" => |w| w.polynomial(proof.denominator()),
                            "polynomial_part" => |w| w.polynomial(proof.polynomial_part()),
                            "terms" => |w| w.array(proof.terms(), |w, term| object!(w,
                                "pole" => |w| w.rational(&term.pole),
                                "residue" => |w| w.rational(&term.residue),
                            )),
                            "constant_scope" => |w| w.string("one_arbitrary_constant_per_connected_component"),
                        )
                    },
                )?));
            }
            Err(error) => match integration_error(error) {
                SchoolError::Unsupported(_) => {}
                other => return Err(other),
            },
        }
        match context.integrate_real_repeated_pole(source, variable) {
            Ok(proof) => {
                context
                    .verify_real_repeated_pole_primitive(source, variable, &proof)
                    .map_err(integration_error)?;
                let teaching = checked_trace(
                    projection,
                    context,
                    TeachingEvidence::RepeatedPoleIntegral {
                        source,
                        variable,
                        result: &proof,
                    },
                )?;
                return Ok(Some(school_response_with_trace(
                    projection,
                    request,
                    conditional(source),
                    proof.stable_id(),
                    |w| w.domain_expression(proof.primitive()),
                    |w| {
                        object!(w,
                            "numerator" => |w| w.polynomial(proof.numerator()),
                            "denominator" => |w| w.polynomial(proof.denominator()),
                            "polynomial_part" => |w| w.polynomial(proof.polynomial_part()),
                            "pole" => |w| w.rational(proof.pole()),
                            "log_residue" => |w| w.rational(proof.log_residue()),
                            "double_residue" => |w| w.rational(proof.double_residue()),
                            "constant_scope" => |w| w.string("one_arbitrary_constant_per_connected_component"),
                        )
                    },
                    teaching.as_ref(),
                )?));
            }
            Err(error) => match integration_error(error) {
                SchoolError::Unsupported(_) => {}
                other => return Err(other),
            },
        }
    }
    match context.integrate_polynomial_substitution(source, variable, request.domain) {
        Ok(proof) => {
            context
                .verify_polynomial_substitution_primitive(source, variable, request.domain, &proof)
                .map_err(integration_error)?;
            return Ok(Some(substitution_json(projection, request, &proof)?));
        }
        Err(error) => match integration_error(error) {
            SchoolError::Unsupported(_) => {}
            other => return Err(other),
        },
    }
    match context.integrate_polynomial_trigonometric(source, variable, request.domain) {
        Ok(proof) => {
            context
                .verify_polynomial_trigonometric_primitive(source, variable, request.domain, &proof)
                .map_err(integration_error)?;
            Ok(Some(parts_json(projection, request, &proof)?))
        }
        Err(error) => match integration_error(error) {
            SchoolError::Unsupported(_) => Ok(None),
            other => Err(other),
        },
    }
}

fn inequality_error(error: InequalityError) -> SchoolError {
    match error {
        InequalityError::Evaluation(error)
        | InequalityError::Conversion(RationalExpressionError::Evaluation(error)) => error.into(),
        InequalityError::UnsupportedDegree => SchoolError::Unsupported(error.to_string()),
        InequalityError::Conversion(_) => SchoolError::Unsupported(error.to_string()),
        InequalityError::IncorrectCertificate => SchoolError::Verification(error.to_string()),
    }
}

fn analytic_error(error: AnalyticLimitError) -> SchoolError {
    match error {
        AnalyticLimitError::Evaluation(error) => error.into(),
        AnalyticLimitError::Unsupported => {
            SchoolError::Unsupported("analytic limit pattern is unsupported".into())
        }
        AnalyticLimitError::InvalidCertificate => {
            SchoolError::Verification("invalid analytic limit certificate".into())
        }
    }
}

/// Opt-in native strategies. Existing problem/result and text contracts remain unchanged.
pub fn checked_school_json(
    context: &EvaluationContext,
    request: &ProblemRequest,
) -> Result<String, SchoolError> {
    school_json(Projection::V1, context, request)
}

impl ProblemResult {
    /// Select the existing source-checked school routes before legacy fallback.
    pub fn school_solution_json(
        context: &EvaluationContext,
        request: &ProblemRequest,
        include_alternative: bool,
    ) -> Result<String, SchoolError> {
        let projection = Projection::Unified {
            include_alternative,
        };
        match school_json(projection, context, request) {
            Ok(json) => Ok(json),
            Err(error) => {
                let (status, reason) = match &error {
                    SchoolError::Unsupported(_) => ("unsupported", "school_scope"),
                    SchoolError::Domain(_) => ("refused", "source_domain"),
                    SchoolError::Resource(_) => ("resource_refusal", "school_limit"),
                    SchoolError::Evaluation(EvaluationError::Limit(kind)) => {
                        ("resource_refusal", resource_id(*kind))
                    }
                    _ => return Err(error),
                };
                let conditions = restrictions(&request.statement);
                Ok(solution_envelope(
                    SolutionHeader {
                        operation: request.operation.stable_id(),
                        method: None,
                        domain: request.domain,
                        coverage: "none",
                    },
                    |w| w.solution_request(request),
                    |w| w.array(&conditions, Encoder::restriction),
                    |w| {
                        object!(w,
                            "status" => |w| w.string(status),
                            "reason" => |w| w.string(reason),
                        )
                    },
                    |w| w.raw("null"),
                    |w| {
                        object!(w,
                            "status" => |w| w.string(if include_alternative {
                                "primary_not_complete"
                            } else {
                                "not_requested"
                            }),
                        )
                    },
                    |w| w.raw("[]"),
                )?)
            }
        }
    }
}

fn school_json(
    projection: Projection,
    context: &EvaluationContext,
    request: &ProblemRequest,
) -> Result<String, SchoolError> {
    admit_request(context, request)?;
    if let Some(rejection) = validate_request(request)? {
        return match projection {
            Projection::V1 => Ok(rejection.to_json()?),
            Projection::Unified { .. } => projection.legacy(context, request),
        };
    }
    let Some(variable) = request.variables.first() else {
        return projection.legacy(context, request);
    };
    match (&request.operation, &request.statement) {
        (
            ProblemOperation::SolveSourceEquation,
            ProblemStatement::SourceEquation { left, right },
        ) => {
            bound(context, left, request.domain)?;
            bound(context, right, request.domain)?;
            if let Some(json) = pattern_json(projection, context, request, left, right, variable)? {
                return Ok(json);
            }
            if let Projection::Unified {
                include_alternative,
            } = projection
                && left.conditions().is_empty()
                && right.conditions().is_empty()
                && let Ok(proof) =
                    crate::certify_solution_set(context, left, right, variable, request.domain, &[])
                && matches!(proof.residual.numerator().degree(), Some(1 | 2))
                && proof.residual.denominator().degree() == Some(0)
                && proof.residual.excluded_zero_sets().is_empty()
            {
                let teaching = checked_trace(
                    projection,
                    context,
                    TeachingEvidence::SourcePolynomial {
                        left,
                        right,
                        variable,
                        domain: request.domain,
                        result: &proof,
                    },
                )?;
                if let Some(trace) = teaching {
                    return Ok(ProblemResult::dispatch_with_methods(
                        context,
                        request,
                        include_alternative,
                    )?
                    .to_solution_json_with_teaching(Some(&trace))?);
                }
            }
        }
        (ProblemOperation::Differentiate, ProblemStatement::Expression(source))
            if request.domain == ScalarDomain::Real =>
        {
            bound(context, source, request.domain)?;
            if let Some(json) =
                rational_derivative_json(projection, context, request, source, variable)?
            {
                return Ok(json);
            }
            if matches!(projection, Projection::Unified { .. })
                && let Ok(proof) =
                    context.differentiate_domain_expression(source, variable, request.domain)
            {
                let mut limits = StepLimits::default();
                limits.max_work_units = limits.max_work_units.min(context.limits().max_work_units);
                let evidence = StepEvidence::Derivative {
                    source,
                    domain: request.domain,
                    variable,
                    result: &proof,
                };
                match crate::step_records::record_steps(evidence, limits) {
                    Ok(records) => {
                        return ProblemResult::checked_derivative_solution_json(
                            context, request, &proof, &records, limits,
                        );
                    }
                    Err(
                        StepRecordError::ResourceLimit
                        | StepRecordError::Evaluation(EvaluationError::Limit(_)),
                    ) => {}
                    Err(error) => return Err(ProblemWireError::StepVerification(error).into()),
                }
            }
        }
        (ProblemOperation::Integrate, ProblemStatement::Expression(source)) => {
            bound(context, source, request.domain)?;
            if let Some(json) = integral_json(projection, context, request, source, variable)? {
                return Ok(json);
            }
        }
        (
            ProblemOperation::Inequality,
            ProblemStatement::Comparison {
                left,
                right,
                operator,
            },
        ) => {
            bound(context, left, request.domain)?;
            bound(context, right, request.domain)?;
            let proof = context
                .solve_factored_expression_inequality(left, right, variable, *operator)
                .map_err(inequality_error)?;
            verified(
                context
                    .verify_expression_inequality(left, right, variable, *operator, &proof)
                    .map_err(inequality_error)?,
            )?;
            let teaching = checked_trace(
                projection,
                context,
                TeachingEvidence::Inequality {
                    left,
                    right,
                    variable,
                    comparison: *operator,
                    result: &proof,
                },
            )?;
            return school_response_with_trace(
                projection,
                request,
                if proof.intervals().is_empty() {
                    "no_solutions"
                } else {
                    "complete"
                },
                "inequality.factored_sign_chart",
                |w| w.array(proof.intervals(), Encoder::interval),
                |w| {
                    object!(w,
                        "residual" => |w| w.rational_function(proof.function()),
                        "critical_points" => |w| w.array(proof.critical_points(), |w, point| object!(w,
                            "root" => |w| w.root(point.root()),
                            "numerator_multiplicity" => |w| w.count(usize::from(point.numerator_multiplicity())),
                            "denominator_multiplicity" => |w| w.count(usize::from(point.denominator_multiplicity())),
                            "excluded" => |w| w.boolean(point.is_excluded()),
                        )),
                        "segment_signs" => |w| w.array(proof.segment_signs(), |w, sign| w.raw(&sign.to_string())),
                    )
                },
                teaching.as_ref(),
            );
        }
        (
            ProblemOperation::Limit,
            ProblemStatement::Limit {
                source,
                at,
                direction,
            },
        ) => {
            if at.numerator().is_zero() {
                bound(context, source, request.domain)?;
            }
            match context.analytic_limit_at(source, variable, at, *direction) {
                Ok(proof) => {
                    if !at.numerator().is_zero() {
                        bound(context, source, request.domain)?;
                    }
                    proof
                        .verify(context, source, variable, at, *direction)
                        .map_err(analytic_error)?;
                    return school_response(
                        projection,
                        request,
                        "complete",
                        "calculus.standard_limit",
                        |w| w.limit_value(proof.value()),
                        |w| {
                            object!(w,
                                "rule" => |w| w.string(match proof.rule() {
                                    StandardLimitRule::Sine => "sine",
                                    StandardLimitRule::OneMinusCosine => "one_minus_cosine",
                                    StandardLimitRule::ExponentialMinusOne => "exponential_minus_one",
                                    StandardLimitRule::NaturalLogarithm => "natural_logarithm",
                                }),
                                "argument_scale" => |w| w.rational(proof.argument_scale()),
                                "outer_scale" => |w| w.rational(proof.outer_scale()),
                                "denominator_order" => |w| w.count(proof.denominator_order()),
                            )
                        },
                    );
                }
                Err(AnalyticLimitError::Unsupported) => {}
                Err(error) => return Err(analytic_error(error)),
            }
        }
        _ => {}
    }
    projection.legacy(context, request)
}

fn semantic_error(error: DomainPreconditionError) -> SchoolError {
    match error {
        DomainPreconditionError::DepthLimit
        | DomainPreconditionError::ScalarLimit
        | DomainPreconditionError::NameLimit
        | DomainPreconditionError::Definedness(
            DefinednessError::NodeLimitExceeded | DefinednessError::ConditionLimitExceeded,
        ) => SchoolError::Resource(error.to_string()),
        _ => SchoolError::Unsupported(error.to_string()),
    }
}

pub fn checked_sqrt_json(
    context: &EvaluationContext,
    source: &DomainExpression,
) -> Result<String, SchoolError> {
    sqrt_json(Projection::V1, context, source)
}

impl ProblemResult {
    pub fn school_sqrt_solution_json(
        context: &EvaluationContext,
        source: &DomainExpression,
    ) -> Result<String, SchoolError> {
        sqrt_json(
            Projection::Unified {
                include_alternative: false,
            },
            context,
            source,
        )
    }
}

fn sqrt_json(
    projection: Projection,
    context: &EvaluationContext,
    source: &DomainExpression,
) -> Result<String, SchoolError> {
    admit_source(context, source)?;
    let assumptions = Assumptions::new();
    let proof = DomainPreconditionReport::principal_square_root(source, &assumptions)
        .map_err(semantic_error)?;
    verified(
        DomainPreconditionReport::verify_principal_square_root(source, &assumptions, &proof)
            .map_err(semantic_error)?,
    )?;
    let status = match &proof.value {
        PrincipalSquareRootValue::Undefined => "undefined",
        PrincipalSquareRootValue::Unsupported => "unsupported",
        _ => conditional(source),
    };
    school_envelope(
        projection,
        SchoolHeader {
            operation: "radical.principal_square_root",
            domain: ScalarDomain::Real,
            status,
            method: "radical.principal_real_square_root",
            coverage: if status == "unsupported" {
                "none"
            } else {
                "checked_final_answer"
            },
        },
        |w| w.domain_expression(source),
        |w| w.condition_restrictions(source.conditions()),
        |w| match &proof.value {
            PrincipalSquareRootValue::Exact(root) => w.root(root),
            PrincipalSquareRootValue::Symbolic(value) => w.domain_expression(value),
            _ => w.raw("null"),
        },
        |w| w.raw("null"),
        |w| w.raw("[]"),
    )
}

fn periodic_limits(context: &EvaluationContext) -> Result<TrigLimits, SchoolError> {
    if context.limits().max_work_units < 32 {
        return Err(EvaluationError::Limit(ResourceLimitKind::WorkUnits).into());
    }
    Ok(TrigLimits {
        max_input_bits: TrigLimits::default()
            .max_input_bits
            .min(context.limits().max_scalar_bits)
            .min(
                context
                    .limits()
                    .max_intermediate_scalar_bits
                    .saturating_sub(16)
                    / 2,
            ),
    })
}

fn trig_error(error: TrigError) -> SchoolError {
    match error {
        TrigError::InvalidEvidence => SchoolError::Verification(error.to_string()),
        TrigError::ScalarLimit | TrigError::InvalidLimits => {
            SchoolError::Resource(error.to_string())
        }
        _ => SchoolError::Unsupported(error.to_string()),
    }
}

fn periodic_family(w: &mut Encoder, family: &PeriodicFamily) -> WireResult {
    object!(w,
        "offset_pi" => |w| w.rational(family.offset.coefficient()),
        "period_pi" => |w| w.rational(family.period.coefficient()),
        "parameter_domain" => |w| w.string("Z"),
    )
}

pub fn checked_periodic_json(
    context: &EvaluationContext,
    equation: &PeriodicTrigEquation,
    variable: &Symbol,
) -> Result<String, SchoolError> {
    periodic_json(Projection::V1, context, equation, variable)
}

impl ProblemResult {
    pub fn school_periodic_solution_json(
        context: &EvaluationContext,
        equation: &PeriodicTrigEquation,
        variable: &Symbol,
    ) -> Result<String, SchoolError> {
        periodic_json(
            Projection::Unified {
                include_alternative: false,
            },
            context,
            equation,
            variable,
        )
    }
}

fn periodic_json(
    projection: Projection,
    context: &EvaluationContext,
    equation: &PeriodicTrigEquation,
    variable: &Symbol,
) -> Result<String, SchoolError> {
    let limits = periodic_limits(context)?;
    let proof = equation.solve(limits).map_err(trig_error)?;
    verified(equation.verify(&proof, limits).map_err(trig_error)?)?;
    school_envelope(
        projection,
        SchoolHeader {
            operation: "trig.periodic_equation",
            domain: equation.domain,
            status: if proof.families.is_empty() {
                "no_solutions"
            } else {
                "complete"
            },
            method: "trig.periodic_families",
            coverage: "local_evidence",
        },
        |w| {
            object!(w,
                "function" => |w| w.string(trig_id(equation.function)),
                "variable" => |w| w.string(variable.name()),
                "domain" => |w| w.string(domain_id(equation.domain)),
                "slope" => |w| w.rational(&equation.slope),
                "shift_pi" => |w| w.rational(equation.shift.coefficient()),
                "target" => |w| w.root(&equation.target),
            )
        },
        |w| match &proof.excluded_poles {
            Some(poles) => {
                w.raw("[")?;
                object!(w,
                    "kind" => |w| w.string("periodic_poles"),
                    "family" => |w| periodic_family(w, poles),
                )?;
                w.raw("]")
            }
            None => w.raw("[]"),
        },
        |w| w.array(&proof.families, periodic_family),
        |w| {
            object!(w,
                "principal" => |w| match &proof.principal { Some(value) => w.special_angle(value), None => w.raw("null") },
                "argument_period_pi" => |w| match &proof.argument_period { Some(value) => w.rational(value.coefficient()), None => w.raw("null") },
                "excluded_poles" => |w| match &proof.excluded_poles { Some(value) => periodic_family(w, value), None => w.raw("null") },
            )
        },
        |w| w.raw("[]"),
    )
}

pub fn checked_trig_identity_json(
    context: &EvaluationContext,
    coefficients: &[Rational; 4],
) -> Result<String, SchoolError> {
    trig_identity_json(Projection::V1, context, coefficients)
}

impl ProblemResult {
    pub fn school_trig_identity_solution_json(
        context: &EvaluationContext,
        coefficients: &[Rational; 4],
    ) -> Result<String, SchoolError> {
        trig_identity_json(
            Projection::Unified {
                include_alternative: false,
            },
            context,
            coefficients,
        )
    }
}

fn trig_identity_json(
    projection: Projection,
    context: &EvaluationContext,
    coefficients: &[Rational; 4],
) -> Result<String, SchoolError> {
    let limits = periodic_limits(context)?;
    let proof = TrigFunction::prove_squared_identity(coefficients, ScalarDomain::Real, limits)
        .map_err(trig_error)?;
    verified(
        proof
            .verify(coefficients, ScalarDomain::Real, limits)
            .map_err(trig_error)?,
    )?;
    school_envelope(
        projection,
        SchoolHeader {
            operation: "trig.identity",
            domain: ScalarDomain::Real,
            status: "complete",
            method: "trig.squared_identity",
            coverage: "local_evidence",
        },
        |w| w.array(coefficients, Encoder::rational),
        |w| w.raw("[]"),
        |w| w.boolean(true),
        |w| {
            object!(w,
                "circle_multiplier" => |w| w.rational(&proof.circle_multiplier),
                "addition_multiplier" => |w| w.rational(&proof.addition_multiplier),
            )
        },
        |w| w.raw("[]"),
    )
}

fn limit_error(error: LimitError) -> SchoolError {
    match error {
        LimitError::Evaluation(error)
        | LimitError::Conversion(RationalExpressionError::Evaluation(error))
        | LimitError::Verification(LimitVerificationError::Evaluation(error)) => error.into(),
        LimitError::Conversion(_) => SchoolError::Unsupported(error.to_string()),
        _ => SchoolError::Verification(error.to_string()),
    }
}

fn leading(w: &mut Encoder, term: &LimitLeadingTerm) -> WireResult {
    object!(w,
        "degree" => |w| w.count(term.degree),
        "coefficient" => |w| w.rational(&term.coefficient),
        "tail_bound" => |w| w.rational(&term.tail_bound),
    )
}

pub fn checked_infinity_json(
    context: &EvaluationContext,
    source: &DomainExpression,
    variable: &Symbol,
    end: InfinityEnd,
) -> Result<String, SchoolError> {
    infinity_json(Projection::V1, context, source, variable, end)
}

impl ProblemResult {
    pub fn school_infinity_solution_json(
        context: &EvaluationContext,
        source: &DomainExpression,
        variable: &Symbol,
        end: InfinityEnd,
    ) -> Result<String, SchoolError> {
        infinity_json(
            Projection::Unified {
                include_alternative: false,
            },
            context,
            source,
            variable,
            end,
        )
    }
}

fn infinity_json(
    projection: Projection,
    context: &EvaluationContext,
    source: &DomainExpression,
    variable: &Symbol,
    end: InfinityEnd,
) -> Result<String, SchoolError> {
    bound(context, source, ScalarDomain::Real)?;
    let function = context
        .rational_expression(source, variable)
        .map_err(|error| limit_error(LimitError::Conversion(error)))?;
    let proof = context
        .rational_infinity_limit(&function, end)
        .map_err(limit_error)?;
    proof
        .verify(context, &function, end)
        .map_err(|error| limit_error(LimitError::Verification(error)))?;
    school_envelope(
        projection,
        SchoolHeader {
            operation: "calculus.rational_infinity_limit",
            domain: ScalarDomain::Real,
            status: "complete",
            method: "calculus.rational_infinity_limit",
            coverage: "local_evidence",
        },
        |w| {
            object!(w,
                "source" => |w| w.domain_expression(source),
                "variable" => |w| w.string(variable.name()),
                "end" => |w| w.string(match end { InfinityEnd::Positive => "+infinity", InfinityEnd::Negative => "-infinity" }),
            )
        },
        |w| w.condition_restrictions(source.conditions()),
        |w| w.limit_value(&proof.value),
        |w| {
            object!(w,
                "rational_function" => |w| w.rational_function(&function),
                "numerator" => |w| match &proof.numerator { Some(value) => leading(w, value), None => w.raw("null") },
                "denominator" => |w| leading(w, &proof.denominator),
                "exclusions" => |w| w.array(&proof.exclusions, leading),
            )
        },
        |w| w.raw("[]"),
    )
}

fn piecewise_interval(w: &mut Encoder, interval: &PiecewiseInterval) -> WireResult {
    object!(w,
        "lower" => |w| match &interval.lower { Some(value) => w.rational(value), None => w.raw("null") },
        "upper" => |w| match &interval.upper { Some(value) => w.rational(value), None => w.raw("null") },
        "lower_closed" => |w| w.boolean(interval.lower_closed),
        "upper_closed" => |w| w.boolean(interval.upper_closed),
    )
}

fn piecewise_form(w: &mut Encoder, form: &PiecewiseAffine) -> WireResult {
    match form {
        PiecewiseAffine::AbsoluteSum { base, terms } => object!(w,
            "kind" => |w| w.string("absolute_sum"),
            "base" => |w| w.absolute_affine(base),
            "terms" => |w| w.array(terms, |w, term| object!(w,
                "weight" => |w| w.rational(&term.weight),
                "argument" => |w| w.absolute_affine(&term.argument),
            )),
        ),
        PiecewiseAffine::Explicit(cases) => object!(w,
            "kind" => |w| w.string("explicit"),
            "cases" => |w| w.array(cases, |w, case| object!(w,
                "guard" => |w| piecewise_interval(w, &case.guard),
                "form" => |w| w.absolute_affine(&case.form),
            )),
        ),
    }
}

fn piecewise_branch(w: &mut Encoder, branch: &PiecewiseBranch) -> WireResult {
    match branch {
        PiecewiseBranch::Signs(signs) => w.array(signs, |w, sign| {
            w.string(match sign {
                AbsoluteSign::Nonnegative => "nonnegative",
                AbsoluteSign::Nonpositive => "nonpositive",
            })
        }),
        PiecewiseBranch::Explicit(index) => w.count(*index),
    }
}

fn piecewise_error(error: PiecewiseEquationError) -> SchoolError {
    match error {
        PiecewiseEquationError::Arithmetic(crate::AbsoluteEquationError::Evaluation(error)) => {
            error.into()
        }
        PiecewiseEquationError::CaseLimit => SchoolError::Resource(error.to_string()),
        PiecewiseEquationError::VerificationFailed => SchoolError::Verification(error.to_string()),
        _ => SchoolError::Unsupported(error.to_string()),
    }
}

pub fn checked_piecewise_json(
    context: &EvaluationContext,
    equation: &PiecewiseEquation,
) -> Result<String, SchoolError> {
    piecewise_json(Projection::V1, context, equation)
}

impl ProblemResult {
    pub fn school_piecewise_solution_json(
        context: &EvaluationContext,
        equation: &PiecewiseEquation,
    ) -> Result<String, SchoolError> {
        piecewise_json(
            Projection::Unified {
                include_alternative: false,
            },
            context,
            equation,
        )
    }
}

fn piecewise_json(
    projection: Projection,
    context: &EvaluationContext,
    equation: &PiecewiseEquation,
) -> Result<String, SchoolError> {
    let proof = context
        .solve_piecewise_equation(equation)
        .map_err(piecewise_error)?;
    verified(
        context
            .verify_piecewise_equation(equation, &proof)
            .map_err(piecewise_error)?,
    )?;
    school_envelope(
        projection,
        SchoolHeader {
            operation: "equation.piecewise_affine",
            domain: ScalarDomain::Real,
            status: if proof.solutions.is_empty() {
                "no_solutions"
            } else {
                "complete"
            },
            method: proof.method_id(),
            coverage: "local_evidence",
        },
        |w| {
            object!(w,
                "variable" => |w| w.string(equation.variable.name()),
                "domain" => |w| w.string(domain_id(equation.domain)),
                "left" => |w| piecewise_form(w, &equation.left),
                "right" => |w| piecewise_form(w, &equation.right),
            )
        },
        |w| w.raw("[]"),
        |w| w.array(&proof.solutions, piecewise_interval),
        |w| {
            w.array(&proof.cases, |w, case| object!(w,
            "interval" => |w| piecewise_interval(w, &case.interval),
            "left" => |w| piecewise_branch(w, &case.left),
            "right" => |w| piecewise_branch(w, &case.right),
            "residual" => |w| w.absolute_affine(&case.residual),
            "solution" => |w| match &case.solution { Some(value) => piecewise_interval(w, value), None => w.raw("null") },
        ))
        },
        |w| w.raw("[]"),
    )
}

#[cfg(test)]
mod solution_tests {
    use super::*;
    use mathema::Integer;

    fn polynomial(coefficients: &[i64]) -> RationalPolynomial {
        RationalPolynomial::new(
            coefficients
                .iter()
                .map(|&n| Rational::from(Integer::from(n)))
                .collect(),
        )
    }

    fn bound_source(expression: Expr) -> DomainExpression {
        DomainExpression::from_expr_in_domain(expression, ScalarDomain::Real, 2048, 32).unwrap()
    }

    fn request(operation: ProblemOperation, statement: ProblemStatement) -> ProblemRequest {
        ProblemRequest {
            operation,
            statement,
            variables: vec![Symbol::new("x").unwrap()],
            domain: ScalarDomain::Real,
        }
    }

    #[test]
    fn priority_school_projections_are_source_bound_and_honest() {
        let context = EvaluationContext::default();
        let x = Symbol::new("x").unwrap();
        let left = bound_source(polynomial(&[4, 0, -5, 0, 1]).to_expr(&x));
        let zero = bound_source(0.into());
        let pattern = request(
            ProblemOperation::SolveSourceEquation,
            ProblemStatement::SourceEquation {
                left,
                right: zero.clone(),
            },
        );
        let legacy = checked_school_json(&context, &pattern).unwrap();
        let unified = ProblemResult::school_solution_json(&context, &pattern, true).unwrap();
        assert!(legacy.contains("\"schema_version\":1"));
        assert!(legacy.contains("\"kind\":\"checked_school_result\""));
        assert!(unified.contains("\"method\":\"polynomial.power_substitution\""));
        assert!(unified.contains("\"coverage\":\"complete_trace\""));
        assert!(unified.contains("\"kind\":\"power_substitution\""));
        assert!(unified.contains("\"status\":\"not_available\""));
        assert_eq!(legacy, checked_school_json(&context, &pattern).unwrap());

        let inequality = request(
            ProblemOperation::Inequality,
            ProblemStatement::Comparison {
                left: bound_source(polynomial(&[-1, 0, 1]).to_expr(&x)),
                right: zero,
                operator: ComparisonOperator::Greater,
            },
        );
        let unified = ProblemResult::school_solution_json(&context, &inequality, false).unwrap();
        assert!(unified.contains("\"method\":\"inequality.factored_sign_chart\""));
        assert!(unified.contains("\"critical_points\""));
        assert!(unified.contains("\"segment_signs\""));
        assert!(unified.contains("\"coverage\":\"complete_trace\""));

        let derivative = request(
            ProblemOperation::Differentiate,
            ProblemStatement::Expression(bound_source(Expr::pow(x.into(), (-1).into()))),
        );
        let unified = ProblemResult::school_solution_json(&context, &derivative, false).unwrap();
        assert!(unified.contains("\"status\":\"conditional\""));
        assert!(unified.contains("\"kind\":\"nonzero\""));
        assert!(unified.contains("\"coverage\":\"complete_trace\""));
        assert!(unified.contains("\"rule_id\":\"calculus.rational_quotient_rule\""));
        assert!(unified.contains("\"rule_id\":\"calculus.rational_derivative_reduction\""));
        assert!(unified.contains("\"kind\":\"rational_normalization\""));
        assert_eq!(
            unified,
            ProblemResult::school_solution_json(&context, &derivative, false).unwrap()
        );
    }

    #[test]
    fn unbound_school_input_and_resource_limits_do_not_publish_evidence() {
        let context = EvaluationContext::default();
        let unbound = DomainExpression::from_expr(1.into(), 16).unwrap();
        let unbound_request = request(
            ProblemOperation::Differentiate,
            ProblemStatement::Expression(unbound),
        );
        assert!(checked_school_json(&context, &unbound_request).is_err());
        let unified =
            ProblemResult::school_solution_json(&context, &unbound_request, true).unwrap();
        assert!(unified.contains("\"status\":\"unsupported\""));
        assert!(unified.contains("\"coverage\":\"none\""));
        assert!(unified.contains("\"evidence\":null"));
        let limited = EvaluationContext::new(crate::ResourceLimits {
            max_work_units: 1,
            ..crate::ResourceLimits::default()
        });
        let source = bound_source(Expr::pow(
            Expr::from(Symbol::new("x").unwrap()),
            (-1).into(),
        ));
        let request = request(
            ProblemOperation::Differentiate,
            ProblemStatement::Expression(source),
        );
        let unified = ProblemResult::school_solution_json(&limited, &request, false).unwrap();
        assert!(unified.contains("\"status\":\"resource_refusal\""));
        assert!(unified.contains("\"evidence\":null"));
    }

    #[test]
    fn standalone_square_root_uses_same_checked_value() {
        let context = EvaluationContext::default();
        let source = bound_source(2.into());
        let legacy = checked_sqrt_json(&context, &source).unwrap();
        let unified = ProblemResult::school_sqrt_solution_json(&context, &source).unwrap();
        assert!(legacy.contains("\"kind\":\"algebraic\""));
        assert!(unified.contains("\"kind\":\"algebraic\""));
        assert!(unified.contains("\"coverage\":\"checked_final_answer\""));
        assert!(
            ProblemResult::school_sqrt_solution_json(
                &context,
                &DomainExpression::from_expr(2.into(), 16).unwrap()
            )
            .is_err()
        );
    }
}
