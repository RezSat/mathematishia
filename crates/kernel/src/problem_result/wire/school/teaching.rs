use super::*;
use crate::step_records::teaching::{
    TeachingClaim, TeachingEvidenceIndex, TeachingRecord, record_teaching_steps,
    verify_teaching_steps,
};

pub(super) fn checked_trace(
    projection: Projection,
    context: &EvaluationContext,
    evidence: TeachingEvidence<'_>,
) -> Result<Option<TeachingTrace>, SchoolError> {
    if matches!(projection, Projection::V1) {
        return Ok(None);
    }
    let mut limits = StepLimits::default();
    limits.max_work_units = limits.max_work_units.min(context.limits().max_work_units);
    let trace = match record_teaching_steps(evidence, limits) {
        Ok(trace) => trace,
        Err(
            StepRecordError::ResourceLimit | StepRecordError::Evaluation(EvaluationError::Limit(_)),
        ) => return Ok(None),
        Err(error) => return Err(ProblemWireError::StepVerification(error).into()),
    };
    verify_teaching_steps(evidence, &trace, limits).map_err(ProblemWireError::StepVerification)?;
    Ok(Some(trace))
}

fn algebraic_proof(w: &mut Encoder, proof: &crate::AlgebraicRootResult) -> WireResult {
    use crate::{AlgebraicRootEvidence, AlgebraicRootSet};
    object!(w,
        "polynomial" => |w| w.polynomial(proof.original()),
        "roots" => |w| match proof.roots() {
            AlgebraicRootSet::Finite(roots) => w.array(roots, Encoder::root),
            AlgebraicRootSet::AllComplexNumbers => w.raw("null"),
        },
        "evidence" => |w| w.array(proof.evidence(), |w, item| object!(w,
            "rule_id" => |w| w.string(item.rule().stable_id()),
            "value" => |w| match item {
                AlgebraicRootEvidence::MonicNormalization(p) => w.polynomial(p),
                AlgebraicRootEvidence::Discriminant(d) => w.rational(d),
                AlgebraicRootEvidence::Classification(_) => w.raw("null"),
            },
        )),
    )
}

fn teaching_index(w: &mut Encoder, index: TeachingEvidenceIndex) -> WireResult {
    use TeachingEvidenceIndex as E;
    let (kind, ordinal) = match index {
        E::EquationResidual => ("equation_residual", None),
        E::EquationTransform => ("equation_transform", None),
        E::RepeatedPoleDecomposition => ("repeated_pole_decomposition", None),
        E::RepeatedPolePrimitive => ("repeated_pole_primitive", None),
        E::Pattern => ("pattern", None),
        E::OuterRoots => ("outer_roots", None),
        E::Lift(i) => ("lift", Some(i)),
        E::Factorization => ("factorization", None),
        E::FactorRoots(i) => ("factor_roots", Some(i)),
        E::SolutionSet => ("solution_set", None),
        E::RationalNormalization => ("rational_normalization", None),
        E::Derivative(i) => ("derivative", Some(i)),
        E::InequalityResidual => ("inequality_residual", None),
        E::CriticalPoint(i) => ("critical_point", Some(i)),
        E::OpenCell(i) => ("open_cell", Some(i)),
        E::Endpoint(i) => ("endpoint", Some(i)),
        E::IntervalUnion => ("interval_union", None),
    };
    object!(w,
        "kind" => |w| w.string(kind),
        "index" => |w| match ordinal { Some(i) => w.count(i), None => w.raw("null") },
    )
}

// Presentation is derived from the same expressions as the typed claim.
// The caller emits these records only after source-bound teaching verification.
fn root_display(root: &ExactQuadraticRoot, variable: &Symbol) -> String {
    match root {
        ExactQuadraticRoot::Rational(value) => value.to_string(),
        ExactQuadraticRoot::Algebraic {
            minimal_polynomial,
            branch,
        } => format!(
            "{} root of {} = 0",
            branch.stable_id(),
            minimal_polynomial.to_expr(variable)
        ),
    }
}

fn bound_display(bound: &RealBound, variable: &Symbol) -> String {
    match bound {
        RealBound::NegativeInfinity => "-infinity".into(),
        RealBound::PositiveInfinity => "infinity".into(),
        RealBound::Finite(root) => root_display(root, variable),
    }
}

fn interval_display(interval: &RealInterval, variable: &Symbol) -> String {
    format!(
        "{}{}, {}{}",
        if interval.lower_closed { "[" } else { "(" },
        bound_display(&interval.lower, variable),
        bound_display(&interval.upper, variable),
        if interval.upper_closed { "]" } else { ")" }
    )
}

fn calculus_display(w: &mut Encoder, before: &Expr, after: &Expr) -> WireResult {
    object!(w,
        "before" => |w| w.string(&before.to_string()),
        "after" => |w| w.string(&after.to_string()),
    )
}

pub(super) fn teaching_record(
    w: &mut Encoder,
    record: &TeachingRecord,
    variable: &Symbol,
) -> WireResult {
    use TeachingClaim as C;
    object!(w,
        "index" => |w| w.count(record.index),
        "rule_id" => |w| w.string(record.rule.stable_id()),
        "premises" => |w| w.array(&record.premises, |w, index| w.count(*index)),
        "evidence" => |w| teaching_index(w, record.evidence),
        "claim" => |w| match &record.claim {
            C::EquationResidual(value) => object!(w,
                "kind" => |w| w.string("equation_residual"),
                "polynomial" => |w| w.polynomial(value),
                "display" => |w| w.string(&format!("{} = 0", value.to_expr(variable))),
            ),
            C::LinearIsolation { coefficient, constant, root } => object!(w,
                "kind" => |w| w.string("linear_isolation"),
                "coefficient" => |w| w.rational(coefficient),
                "constant" => |w| w.rational(constant),
                "root" => |w| w.rational(root),
                "display" => |w| w.string(&format!("{} = {}", variable.name(), root)),
            ),
            C::CompleteSquare { leading_coefficient, shift, squared_value } => object!(w,
                "kind" => |w| w.string("complete_square"),
                "leading_coefficient" => |w| w.rational(leading_coefficient),
                "shift" => |w| w.rational(shift),
                "squared_value" => |w| w.rational(squared_value),
                "display" => |w| w.string(&format!("({} + ({}))^2 = {}", variable.name(), shift, squared_value)),
            ),
            C::RepeatedPoleDecomposition { numerator, denominator, polynomial_part, pole, log_residue, double_residue } => object!(w,
                "kind" => |w| w.string("repeated_pole_decomposition"),
                "numerator" => |w| w.polynomial(numerator),
                "denominator" => |w| w.polynomial(denominator),
                "polynomial_part" => |w| w.polynomial(polynomial_part),
                "pole" => |w| w.rational(pole),
                "log_residue" => |w| w.rational(log_residue),
                "double_residue" => |w| w.rational(double_residue),
            ),
            C::RepeatedPolePrimitive(value) => object!(w,
                "kind" => |w| w.string("primitive"),
                "after" => |w| w.domain_expression(value),
                "constant_scope" => |w| w.string("one_arbitrary_constant_per_connected_component"),
                "display" => |w| w.string(&value.expression().to_string()),
            ),
            C::PowerSubstitution { original, power, reduced } => object!(w,
                "kind" => |w| w.string("power_substitution"),
                "original" => |w| w.polynomial(original),
                "power" => |w| w.count(*power),
                "reduced" => |w| w.polynomial(reduced),
                "display" => |w| w.string(&format!("{} = 0; substitute an auxiliary variable for {}^{}", original.to_expr(variable), variable.name(), power)),
            ),
            C::Roots(proof) => object!(w,
                "kind" => |w| w.string("roots"),
                "proof" => |w| algebraic_proof(w, proof),
            ),
            C::Lift { power, lift } => object!(w,
                "kind" => |w| w.string("power_lift"),
                "power" => |w| w.count(*power),
                "factor" => |w| w.polynomial(&lift.factor),
                "multiplicity" => |w| w.count(lift.multiplicity),
                "classification" => |w| match &lift.evidence {
                    PolynomialLiftEvidence::Excluded(reason) => w.string(match reason {
                        crate::PatternExclusion::Nonrational => "nonrational",
                        crate::PatternExclusion::Nonreal => "nonreal",
                        crate::PatternExclusion::NegativeEven => "negative_even",
                    }),
                    PolynomialLiftEvidence::Quadratic(_) => w.string("quadratic"),
                    PolynomialLiftEvidence::FactorSearch(_) => w.string("factor_search"),
                },
                "proof" => |w| match &lift.evidence {
                    PolynomialLiftEvidence::Excluded(_) => w.raw("null"),
                    PolynomialLiftEvidence::Quadratic(proof) => algebraic_proof(w, proof),
                    PolynomialLiftEvidence::FactorSearch(search) => match search.zero_set() {
                        crate::PolynomialZeroSet::AllComplexNumbers => w.raw("null"),
                        crate::PolynomialZeroSet::Finite { roots, unresolved_cofactor, complete } => object!(w,
                            "roots" => |w| w.array(roots, Encoder::root_multiplicity),
                            "unresolved_cofactor" => |w| match unresolved_cofactor { Some(p) => w.polynomial(p), None => w.raw("null") },
                            "complete" => |w| w.boolean(*complete),
                        ),
                    },
                },
            ),
            C::Factorization { original, unit, factors } => object!(w,
                "kind" => |w| w.string("factorization"),
                "original" => |w| w.polynomial(original),
                "unit" => |w| w.rational(unit),
                "factors" => |w| w.array(factors, Encoder::polynomial),
                "display" => |w| w.string(&format!("{} = {} * {}", original.to_expr(variable), unit, factors.iter().map(|p| format!("({})", p.to_expr(variable))).collect::<Vec<_>>().join(" * "))),
            ),
            C::PolynomialSolution(value) => object!(w,
                "kind" => |w| w.string("solution_set"),
                "status" => |w| w.string(solution_status(value)),
                "solutions" => |w| solution_set(w, value),
            ),
            C::RationalNormalization(value) | C::ComparisonResidual(value) => object!(w,
                "kind" => |w| w.string(if matches!(&record.claim, C::RationalNormalization(_)) { "rational_normalization" } else { "comparison_residual" }),
                "value" => |w| w.rational_function(value),
                "display" => |w| w.string(&format!("({}) / ({})", value.numerator().to_expr(variable), value.denominator().to_expr(variable))),
            ),
            C::RationalCalculus(value) => object!(w,
                "kind" => |w| w.string(match value.relation { crate::RationalCalculusRelation::Derivative => "derivative_of", crate::RationalCalculusRelation::Identity => "equal" }),
                "before" => |w| w.domain_expression(&value.source),
                "after" => |w| w.domain_expression(&value.candidate),
                "value" => |w| w.rational_function(&value.value),
                "display" => |w| calculus_display(w, value.source.expression(), value.candidate.expression()),
            ),
            C::CriticalPoint(point) => object!(w,
                "kind" => |w| w.string("critical_point"),
                "root" => |w| w.root(point.root()),
                "numerator_multiplicity" => |w| w.count(usize::from(point.numerator_multiplicity())),
                "denominator_multiplicity" => |w| w.count(usize::from(point.denominator_multiplicity())),
                "excluded" => |w| w.boolean(point.is_excluded()),
                "display" => |w| w.string(&format!("{} = {}", variable.name(), root_display(point.root(), variable))),
            ),
            C::OpenCell { lower, upper, sign, included } => object!(w,
                "kind" => |w| w.string("open_cell"),
                "lower" => |w| w.bound(lower),
                "upper" => |w| w.bound(upper),
                "sign" => |w| w.raw(&sign.to_string()),
                "included" => |w| w.boolean(*included),
                "display" => |w| w.string(&format!("({}, {}): residual sign {}", bound_display(lower, variable), bound_display(upper, variable), sign)),
            ),
            C::Endpoint { root, sign, included } => object!(w,
                "kind" => |w| w.string("endpoint"),
                "root" => |w| w.root(root),
                "sign" => |w| match sign { Some(sign) => w.raw(&sign.to_string()), None => w.raw("null") },
                "included" => |w| w.boolean(*included),
            ),
            C::IntervalUnion(intervals) => object!(w,
                "kind" => |w| w.string("interval_union"),
                "intervals" => |w| w.array(intervals, Encoder::interval),
                "display" => |w| w.string(&if intervals.is_empty() { "empty set".into() } else { intervals.iter().map(|interval| interval_display(interval, variable)).collect::<Vec<_>>().join(" union ") }),
            ),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculus_display_obeys_the_remaining_wire_budget() {
        let before = Expr::from(123);
        let after = Expr::from(4);
        let mut complete = Encoder::default();
        calculus_display(&mut complete, &before, &after).unwrap();
        let mut almost_full = Encoder {
            text: " ".repeat(MAX_BYTES - complete.text.len() + 1),
        };
        assert_eq!(
            calculus_display(&mut almost_full, &before, &after),
            Err(ProblemWireError::OutputLimit)
        );
    }
}
