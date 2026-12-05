//! Opt-in unified solution projection. The v1 encoders remain independent.

use super::*;

pub(super) struct SolutionHeader<'a> {
    pub operation: &'a str,
    pub method: Option<&'a str>,
    pub domain: ScalarDomain,
    pub coverage: &'static str,
}

pub(super) fn solution_envelope(
    header: SolutionHeader<'_>,
    request: impl FnOnce(&mut Encoder) -> WireResult,
    restrictions: impl FnOnce(&mut Encoder) -> WireResult,
    outcome: impl FnOnce(&mut Encoder) -> WireResult,
    evidence: impl FnOnce(&mut Encoder) -> WireResult,
    alternative: impl FnOnce(&mut Encoder) -> WireResult,
    steps: impl FnOnce(&mut Encoder) -> WireResult,
) -> Result<String, ProblemWireError> {
    let mut writer = Encoder::default();
    object!(writer,
        "schema_version" => |w| w.count(2),
        "kind" => |w| w.string("checked_solution"),
        "operation" => |w| w.string(header.operation),
        "method" => |w| match header.method {
            Some(method) => w.string(method),
            None => w.raw("null"),
        },
        "request" => request,
        "result_domain" => |w| w.string(domain_id(header.domain)),
        "restrictions" => restrictions,
        "outcome" => outcome,
        "evidence" => evidence,
        "teaching" => |w| object!(w,
            "coverage" => |w| w.string(header.coverage),
            "steps" => steps,
        ),
        "warnings" => |w| match header.coverage {
            "none" | "complete_trace" => w.raw("[]"),
            "partial_trace" => w.array(&["teaching_trace_partial"], |w, warning| w.string(warning)),
            _ => w.array(&["teaching_trace_unavailable"], |w, warning| w.string(warning)),
        },
        "alternative" => alternative,
    )?;
    Ok(writer.text)
}

impl Encoder {
    // The typed statement retains conditions; record original history flags too.
    fn source_history(&mut self, statement: &ProblemStatement) -> WireResult {
        match statement {
            ProblemStatement::Expression(source) | ProblemStatement::Limit { source, .. } => self
                .array(std::slice::from_ref(source), |w, s| {
                    w.boolean(s.has_external_history())
                }),
            ProblemStatement::Comparison { left, right, .. }
            | ProblemStatement::SourceEquation { left, right } => {
                self.array(&[left, right], |w, s| w.boolean(s.has_external_history()))
            }
            ProblemStatement::Ideal { generators, target } => {
                self.raw("[")?;
                for (index, source) in generators.iter().chain(target.iter()).enumerate() {
                    if index != 0 {
                        self.raw(",")?;
                    }
                    self.boolean(source.has_external_history())?;
                }
                self.raw("]")
            }
            _ => self.raw("[]"),
        }
    }

    pub(super) fn condition_restrictions(&mut self, conditions: &[Condition]) -> WireResult {
        self.array(conditions, |w, condition| {
            object!(w,
                "kind" => |w| w.string("condition"),
                "condition" => |w| w.condition(condition),
            )
        })
    }

    pub(super) fn solution_request(&mut self, request: &ProblemRequest) -> WireResult {
        object!(self,
            "operation" => |w| w.string(request.operation.stable_id()),
            "statement" => |w| w.statement(&request.statement),
            "variables" => |w| w.array(&request.variables, |w, symbol| w.string(symbol.name())),
            "domain" => |w| w.string(domain_id(request.domain)),
            "source_external_history" => |w| w.source_history(&request.statement),
        )
    }
}

impl super::super::methods::MethodEnvelope {
    /// Projects an already checked, immutable method envelope. No wire input
    /// can assert a method, an alternative, or teaching completeness.
    pub fn to_solution_json(&self) -> Result<String, ProblemWireError> {
        self.to_solution_json_with_teaching(None)
    }

    pub(super) fn to_solution_json_with_teaching(
        &self,
        trace: Option<&crate::step_records::teaching::TeachingTrace>,
    ) -> Result<String, ProblemWireError> {
        use crate::step_records::teaching::TeachingCoverage;
        let primary = self.primary();
        let trace = trace.filter(|_| {
            primary.checked_by().is_some()
                && !matches!(
                    primary.outcome(),
                    ProblemOutcome::Partial { .. } | ProblemOutcome::PartialScope { .. }
                )
        });
        let coverage = if primary.checked_by().is_none() {
            "none"
        } else if matches!(
            primary.outcome(),
            ProblemOutcome::Partial { .. } | ProblemOutcome::PartialScope { .. }
        ) {
            "local_evidence"
        } else if let Some(trace) = trace {
            match trace.coverage {
                TeachingCoverage::CheckedFinalAnswer => "checked_final_answer",
                TeachingCoverage::LocalEvidence => "local_evidence",
                TeachingCoverage::PartialTrace => "partial_trace",
                TeachingCoverage::CompleteTrace => "complete_trace",
            }
        } else {
            "checked_final_answer"
        };
        solution_envelope(
            SolutionHeader {
                operation: primary.request().operation.stable_id(),
                method: self.primary_method().map(|method| method.stable_id()),
                domain: primary.result_domain(),
                coverage,
            },
            |w| w.solution_request(primary.request()),
            |w| w.array(primary.restrictions(), Encoder::restriction),
            |w| w.outcome(primary.outcome()),
            |w| w.evidence(primary),
            |w| w.alternative(self.alternative()),
            |w| match trace {
                Some(trace) => super::school::write_teaching_trace(w, trace),
                None => w.raw("[]"),
            },
        )
    }
}

impl ProblemResult {
    /// Dispatch and independently check the legacy result and optional second
    /// method before producing the unified version-2 projection.
    pub fn dispatch_solution_json(
        context: &EvaluationContext,
        request: &ProblemRequest,
        include_alternative: bool,
    ) -> Result<String, SchoolError> {
        Ok(
            Self::dispatch_with_methods(context, request, include_alternative)?
                .to_solution_json()?,
        )
    }

    /// Bind a legacy derivative and its structural records to the original
    /// request, independently checking both before serializing either.
    pub fn checked_derivative_solution_json(
        context: &EvaluationContext,
        request: &ProblemRequest,
        proof: &SymbolicDerivative,
        records: &StepRecords,
        limits: StepLimits,
    ) -> Result<String, SchoolError> {
        let (ProblemOperation::Differentiate, ProblemStatement::Expression(source), [variable]) = (
            &request.operation,
            &request.statement,
            request.variables.as_slice(),
        ) else {
            return Err(ProblemError::StatementMismatch.into());
        };
        let primary = adapt_verified_problem(context, request, ProblemEvidence::Derivative(proof))?;
        if primary.checked_by() != Some(CheckedBy::SymbolicDerivativeRules) {
            return Err(ProblemError::InvalidEvidence.into());
        }
        verify_step_records(
            StepEvidence::Derivative {
                source,
                domain: request.domain,
                variable,
                result: proof,
            },
            records,
            limits,
        )
        .map_err(ProblemWireError::StepVerification)?;
        Ok(solution_envelope(
            SolutionHeader {
                operation: request.operation.stable_id(),
                method: Some(super::super::methods::MethodId::SymbolicDerivative.stable_id()),
                domain: primary.result_domain(),
                coverage: if records.steps.is_empty() {
                    "checked_final_answer"
                } else {
                    "partial_trace"
                },
            },
            |w| w.solution_request(request),
            |w| w.array(primary.restrictions(), Encoder::restriction),
            |w| w.outcome(primary.outcome()),
            |w| w.evidence(&primary),
            |w| w.alternative(&super::super::methods::AlternativeStatus::NotRequested),
            |w| {
                w.array(&records.steps, |w, record| {
                    object!(w,
                        "index" => |w| w.count(record.index),
                        "rule_id" => |w| w.string(record.rule.stable_id()),
                        "claim" => |w| w.step_claim(&record.claim),
                        "premises" => |w| w.array(&record.premises, |w, index| w.count(*index)),
                        "conditions" => |w| w.array(&record.conditions, Encoder::step_condition),
                        "evidence" => |w| w.step_source(record.evidence),
                        "display" => |w| match &record.claim {
                            StepClaim::DerivativeOf { before, after, .. } => object!(w,
                                "before" => |w| w.string(&before.to_string()),
                                "after" => |w| w.string(&after.to_string()),
                            ),
                            _ => w.raw("null"),
                        },
                    )
                })
            },
        )?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mathema::Integer;

    fn request(coefficients: &[i64], domain: ScalarDomain) -> ProblemRequest {
        ProblemRequest {
            operation: ProblemOperation::PolynomialEquation,
            statement: ProblemStatement::PolynomialZero(RationalPolynomial::new(
                coefficients
                    .iter()
                    .map(|&n| Rational::from(Integer::from(n)))
                    .collect(),
            )),
            variables: vec![Symbol::new("x").unwrap()],
            domain,
        }
    }

    #[test]
    fn unified_legacy_and_independent_alternative_preserve_v1() {
        let context = EvaluationContext::default();
        let request = request(&[18, -12, 2], ScalarDomain::Complex);
        let methods = ProblemResult::dispatch_with_methods(&context, &request, true).unwrap();
        let original = methods.to_json().unwrap();
        let json = methods.to_solution_json().unwrap();
        assert!(json.contains("\"schema_version\":2,\"kind\":\"checked_solution\""));
        assert!(json.contains("\"operation\":\"polynomial.equation\""));
        assert!(json.contains("\"method\":\"equation.direct_quadratic\""));
        assert!(json.contains("\"coverage\":\"checked_final_answer\",\"steps\":[]"));
        assert!(
            json.contains(
                "\"status\":\"verified\",\"method\":\"equation.square_free_linear_factor\""
            )
        );
        assert!(!json.contains("complete_teaching_trace"));
        assert_eq!(json, methods.to_solution_json().unwrap());
        assert_eq!(original, methods.to_json().unwrap());
        assert!(original.contains("\"schema_version\":1"));
    }

    #[test]
    fn unsupported_primary_cannot_claim_teaching_or_alternative() {
        let context = EvaluationContext::default();
        let request = request(&[1, -2, 1], ScalarDomain::Integer);
        let json = ProblemResult::dispatch_solution_json(&context, &request, true).unwrap();
        assert!(json.contains("\"status\":\"unsupported\""));
        assert!(json.contains("\"coverage\":\"none\",\"steps\":[]"));
        assert!(json.contains("\"alternative\":{\"status\":\"primary_not_complete\"}"));
        assert!(json.contains("\"evidence\":null"));
    }

    #[test]
    fn supplied_derivative_records_are_rechecked_against_the_request() {
        let context = EvaluationContext::default();
        let variable = Symbol::new("x").unwrap();
        let source = DomainExpression::from_expr_in_domain(
            Expr::pow(variable.clone().into(), 2.into()),
            ScalarDomain::Real,
            128,
            16,
        )
        .unwrap();
        let request = ProblemRequest {
            operation: ProblemOperation::Differentiate,
            statement: ProblemStatement::Expression(source.clone()),
            variables: vec![variable.clone()],
            domain: ScalarDomain::Real,
        };
        let proof = context
            .differentiate_domain_expression(&source, &variable, request.domain)
            .unwrap();
        let limits = StepLimits::default();
        let records = crate::step_records::record_steps(
            StepEvidence::Derivative {
                source: &source,
                domain: request.domain,
                variable: &variable,
                result: &proof,
            },
            limits,
        )
        .unwrap();
        let checked = |request: &ProblemRequest, records: &StepRecords, limits| {
            ProblemResult::checked_derivative_solution_json(
                &context, request, &proof, records, limits,
            )
        };
        let json = checked(&request, &records, limits).unwrap();
        assert!(json.contains("\"coverage\":\"partial_trace\""));
        assert!(json.contains("\"kind\":\"derivative_of\""));
        assert_eq!(json, checked(&request, &records, limits).unwrap());
        let mut forged = records.clone();
        forged.steps.pop();
        assert!(checked(&request, &forged, limits).is_err());
        let mut wrong_request = request.clone();
        wrong_request.statement = ProblemStatement::Expression(
            DomainExpression::from_expr_in_domain(1.into(), ScalarDomain::Real, 128, 16).unwrap(),
        );
        assert!(checked(&wrong_request, &records, limits).is_err());
        assert!(
            checked(
                &request,
                &records,
                StepLimits {
                    max_steps: 0,
                    ..limits
                }
            )
            .is_err()
        );
    }

    #[test]
    fn failed_alternative_is_explicit_and_never_a_solution() {
        let mut writer = Encoder::default();
        writer
            .alternative(&super::super::super::methods::AlternativeStatus::Failed(
                super::super::super::methods::AlternativeError::DifferentResult,
            ))
            .unwrap();
        assert_eq!(
            writer.text,
            "{\"status\":\"failed\",\"reason\":\"different_result\",\"resource\":null}"
        );
    }

    #[test]
    fn unified_aggregate_limit_is_not_a_truncated_success() {
        let huge = "x".repeat(MAX_BYTES);
        let result = solution_envelope(
            SolutionHeader {
                operation: "test",
                method: None,
                domain: ScalarDomain::Real,
                coverage: "none",
            },
            |w| w.string(&huge),
            |w| w.raw("[]"),
            |w| w.raw("null"),
            |w| w.raw("null"),
            |w| w.raw("null"),
            |w| w.raw("[]"),
        );
        assert_eq!(result, Err(ProblemWireError::OutputLimit));
    }
}
