use super::*;
use crate::analytic_semantics::{
    DomainPreconditionStatus, RealAnalyticBranch, RealAnalyticDomainClaim, RealAnalyticOperation,
    RealAnalyticRequirement,
};
use crate::differentiate_expr::real_power::{
    PowerDerivativeRequirement, RealPowerDerivativeBranch, RealPowerDerivativeError,
    RealPowerDerivativeEvidence,
};

fn branch_id(branch: RealAnalyticBranch) -> &'static str {
    match branch {
        RealAnalyticBranch::IntegerPower => "integer_power",
        RealAnalyticBranch::PositiveBasePower => "positive_base",
        RealAnalyticBranch::OddDenominatorPower => "odd_denominator",
        RealAnalyticBranch::EvenDenominatorPower => "even_denominator",
        RealAnalyticBranch::LogAbs => "log_abs",
    }
}

fn status_id(status: ConditionStatus) -> &'static str {
    match status {
        ConditionStatus::Proven => "proven",
        ConditionStatus::Assumed => "assumed",
        ConditionStatus::Unknown => "unknown",
        ConditionStatus::Refuted => "refuted",
    }
}

fn requirement(w: &mut Encoder, item: &(RealAnalyticRequirement, ConditionStatus)) -> WireResult {
    object!(w,
        "requirement" => |w| match &item.0 {
            RealAnalyticRequirement::Condition(condition) => w.condition(condition),
            RealAnalyticRequirement::NonNegative(expression) => object!(w,
                "kind" => |w| w.string("nonnegative"),
                "expression" => |w| w.expression(expression, 0),
            ),
        },
        "status" => |w| w.string(status_id(item.1)),
    )
}

fn requirements(w: &mut Encoder, claim: &RealAnalyticDomainClaim) -> WireResult {
    object!(w,
        "source" => |w| w.array(&claim.source_requirements, requirement),
        "derivative" => |w| w.array(&claim.derivative_requirements, requirement),
    )
}

fn power_claim(
    context: &EvaluationContext,
    base: &DomainExpression,
    exponent: &DomainExpression,
) -> Result<RealAnalyticDomainClaim, SchoolError> {
    admit_source(context, base)?;
    admit_source(context, exponent)?;
    let assumptions = Assumptions::new();
    let operation = RealAnalyticOperation::Power {
        base: base.clone(),
        exponent: exponent.clone(),
    };
    let claim = DomainPreconditionReport::real_analytic_domain(&operation, &assumptions)
        .map_err(semantic_error)?;
    verified(
        DomainPreconditionReport::verify_real_analytic_domain(&operation, &assumptions, &claim)
            .map_err(semantic_error)?,
    )?;
    Ok(claim)
}

fn derivative_error(error: RealPowerDerivativeError) -> SchoolError {
    match error {
        RealPowerDerivativeError::Evaluation(error) => error.into(),
        RealPowerDerivativeError::Domain(error) => semantic_error(error),
        RealPowerDerivativeError::InvalidEvidence => SchoolError::Verification(error.to_string()),
        RealPowerDerivativeError::OutsideSourceDomain
        | RealPowerDerivativeError::OutsideDerivativeDomain => {
            SchoolError::Domain(error.to_string())
        }
        RealPowerDerivativeError::UnsupportedExponent => {
            SchoolError::Unsupported(error.to_string())
        }
    }
}

fn same_requirements(
    expected: &[(RealAnalyticRequirement, ConditionStatus)],
    actual: &[PowerDerivativeRequirement],
) -> bool {
    expected.len() == actual.len()
        && expected.iter().all(|(requirement, _)| {
            actual.iter().any(|value| match (requirement, value) {
                (
                    RealAnalyticRequirement::Condition(a),
                    PowerDerivativeRequirement::Condition(b),
                ) => a == b,
                (
                    RealAnalyticRequirement::NonNegative(a),
                    PowerDerivativeRequirement::NonNegative(b),
                ) => a == b,
                _ => false,
            })
        })
}

fn child_proof(w: &mut Encoder, proof: &SymbolicDerivative) -> WireResult {
    object!(w,
        "original" => |w| w.expression(proof.original(), 0),
        "derivative" => |w| w.expression(proof.derivative(), 0),
        "conditions" => |w| w.array(proof.conditions(), Encoder::condition),
        "rules" => |w| w.array(proof.steps(), |w, step| object!(w,
            "rule_id" => |w| w.string(step.rule().stable_id()),
            "before" => |w| w.expression(step.before(), 0),
            "derivative" => |w| w.expression(step.derivative(), 0),
        )),
    )
}

impl ProblemResult {
    /// Independent branch and local derivative obligations, not a power evaluator.
    pub fn real_power_domain_solution_json(
        context: &EvaluationContext,
        base: &DomainExpression,
        exponent: &DomainExpression,
    ) -> Result<String, SchoolError> {
        let claim = power_claim(context, base, exponent)?;
        let status = match claim.source_status() {
            DomainPreconditionStatus::Proven => "complete",
            DomainPreconditionStatus::Refuted => "refused",
            _ => "conditional",
        };
        Ok(solution_envelope(
            SolutionHeader {
                operation: "domain.real_power",
                method: Some("domain.real_power_branch"),
                domain: ScalarDomain::Real,
                coverage: "local_evidence",
            },
            |w| object!(w, "base" => |w| w.domain_expression(base), "exponent" => |w| w.domain_expression(exponent)),
            |w| requirements(w, &claim),
            |w| object!(w, "status" => |w| w.string(status), "branch" => |w| w.string(branch_id(claim.branch))),
            |w| object!(w, "derivative_requirements_are_local" => |w| w.boolean(true)),
            |w| object!(w, "status" => |w| w.string("not_requested")),
            |w| w.raw("[]"),
        )?)
    }

    /// Recheck the semantic and calculus contracts together before publication.
    pub fn real_power_derivative_solution_json(
        context: &EvaluationContext,
        base: &DomainExpression,
        exponent: &DomainExpression,
        variable: &Symbol,
    ) -> Result<String, SchoolError> {
        let claim = power_claim(context, base, exponent)?;
        let proof = context
            .differentiate_real_power(base, exponent, variable)
            .map_err(derivative_error)?;
        context
            .verify_real_power_derivative(base, exponent, variable, &proof)
            .map_err(derivative_error)?;
        let branch = match proof.branch() {
            RealPowerDerivativeBranch::PositiveBase => RealAnalyticBranch::PositiveBasePower,
            RealPowerDerivativeBranch::OddDenominator => RealAnalyticBranch::OddDenominatorPower,
            RealPowerDerivativeBranch::EvenDenominator => RealAnalyticBranch::EvenDenominatorPower,
        };
        verified(
            branch == claim.branch
                && same_requirements(&claim.source_requirements, proof.source_requirements())
                && same_requirements(
                    &claim.derivative_requirements,
                    proof.derivative_requirements(),
                )
                && claim.derivative_status() != DomainPreconditionStatus::Refuted,
        )?;
        let status = if claim.derivative_status() == DomainPreconditionStatus::Proven {
            "complete"
        } else {
            "conditional"
        };
        Ok(solution_envelope(
            SolutionHeader {
                operation: "calculus.real_power_derivative",
                method: Some(match branch {
                    RealAnalyticBranch::PositiveBasePower => "calculus.logarithmic_differentiation",
                    _ => "calculus.rational_power_chain",
                }),
                domain: ScalarDomain::Real,
                coverage: "local_evidence",
            },
            |w| {
                object!(w,
                    "base" => |w| w.domain_expression(base),
                    "exponent" => |w| w.domain_expression(exponent),
                    "variable" => |w| w.string(variable.name()),
                    "branch" => |w| w.string(branch_id(branch)),
                )
            },
            |w| requirements(w, &claim),
            |w| object!(w, "status" => |w| w.string(status), "answer" => |w| w.expression(proof.derivative(), 0)),
            |w| match proof.evidence() {
                RealPowerDerivativeEvidence::Logarithmic {
                    expansion,
                    cancelled_self_power,
                } => object!(w,
                    "kind" => |w| w.string("logarithmic_expansion"),
                    "cancelled_self_power" => |w| w.boolean(*cancelled_self_power),
                    "child_derivative" => |w| child_proof(w, expansion),
                ),
                RealPowerDerivativeEvidence::Rational { base_derivative } => object!(w,
                    "kind" => |w| w.string("rational_power_chain"),
                    "child_derivative" => |w| child_proof(w, base_derivative),
                ),
            },
            |w| object!(w, "status" => |w| w.string("not_requested")),
            |w| w.raw("[]"),
        )?)
    }
}
