use mathema::{DomainExpression, Integer, Rational, ScalarDomain, Symbol};
use mathematishia_kernel::step_records::{
    StepLimits, StepRecordError,
    quadratic::{record_quadratic_steps, verify_quadratic_steps},
};
use mathematishia_kernel::{
    CertifiedSolutionSet, EvaluationContext, ExactQuadraticRoot, PolynomialRootMultiplicity,
    RationalPolynomial, certify_solution_set,
};

fn q(numerator: i64, denominator: i64) -> Rational {
    Rational::new(Integer::from(numerator), Integer::from(denominator)).unwrap()
}

fn operand(coefficients: &[i64], variable: &Symbol) -> DomainExpression {
    let polynomial = RationalPolynomial::new(coefficients.iter().map(|&n| q(n, 1)).collect());
    DomainExpression::from_expr_in_domain(polynomial.to_expr(variable), ScalarDomain::Real, 128, 32)
        .unwrap()
}

#[test]
fn completing_the_square_binds_coefficients_and_complete_roots() {
    let variable = Symbol::new("x").unwrap();
    let left = operand(&[0, 3, 2], &variable);
    let right = operand(&[2], &variable);
    let domain = ScalarDomain::Real;
    let context = EvaluationContext::default();
    let evidence = certify_solution_set(&context, &left, &right, &variable, domain, &[]).unwrap();
    let limits = StepLimits::default();
    let trace =
        record_quadratic_steps(&left, &right, &variable, domain, &evidence, limits).unwrap();

    // 2x² + 3x = 2 gives (x + 3/4)² = 25/16.
    assert_eq!(trace.leading_coefficient, q(2, 1));
    assert_eq!(trace.shift, q(3, 4));
    assert_eq!(trace.squared_value, q(25, 16));
    assert_eq!(
        trace.solutions,
        CertifiedSolutionSet::Finite(vec![
            PolynomialRootMultiplicity::new(ExactQuadraticRoot::Rational(q(-2, 1)), 1),
            PolynomialRootMultiplicity::new(ExactQuadraticRoot::Rational(q(1, 2)), 1),
        ])
    );
    assert_eq!(
        verify_quadratic_steps(&left, &right, &variable, domain, &evidence, &trace, limits),
        Ok(())
    );

    let mut forged = trace;
    forged.shift = q(-3, 4);
    assert_eq!(
        verify_quadratic_steps(&left, &right, &variable, domain, &evidence, &forged, limits),
        Err(StepRecordError::InvalidRecord)
    );
    let other = operand(&[0], &variable);
    assert_eq!(
        record_quadratic_steps(&left, &other, &variable, domain, &evidence, limits),
        Err(StepRecordError::InvalidEvidence)
    );
    assert_eq!(
        record_quadratic_steps(
            &left,
            &right,
            &variable,
            domain,
            &evidence,
            StepLimits {
                max_steps: 2,
                ..limits
            },
        ),
        Err(StepRecordError::ResourceLimit)
    );
}

#[test]
fn checked_source_equation_records_reject_missing_reordered_and_forged_claims() {
    use mathematishia_kernel::step_records::teaching::{
        TeachingClaim, TeachingCoverage, TeachingEvidence, record_teaching_steps,
        verify_teaching_steps,
    };
    let variable = Symbol::new("x").unwrap();
    let context = EvaluationContext::default();
    let limits = StepLimits::default();
    for coefficients in [&[0, 3][..], &[0, 3, 2][..]] {
        let left = operand(coefficients, &variable);
        let right = operand(&[2], &variable);
        let proof =
            certify_solution_set(&context, &left, &right, &variable, ScalarDomain::Real, &[])
                .unwrap();
        let evidence = TeachingEvidence::SourcePolynomial {
            left: &left,
            right: &right,
            variable: &variable,
            domain: ScalarDomain::Real,
            result: &proof,
        };
        let trace = record_teaching_steps(evidence, limits).unwrap();
        assert_eq!(trace.coverage, TeachingCoverage::CompleteTrace);
        assert_eq!(trace.records.len(), 3);
        assert_eq!(
            trace.records[2].claim,
            TeachingClaim::PolynomialSolution(proof.solutions.clone())
        );
        assert_eq!(verify_teaching_steps(evidence, &trace, limits), Ok(()));
        let mut missing = trace.clone();
        missing.records.pop();
        assert!(verify_teaching_steps(evidence, &missing, limits).is_err());
        let mut reordered = trace.clone();
        reordered.records.swap(0, 1);
        assert!(verify_teaching_steps(evidence, &reordered, limits).is_err());
        let mut forged = trace;
        forged.records[1].claim =
            TeachingClaim::EquationResidual(RationalPolynomial::new(vec![q(1, 1)]));
        assert!(verify_teaching_steps(evidence, &forged, limits).is_err());
        assert!(
            record_teaching_steps(
                evidence,
                StepLimits {
                    max_steps: 2,
                    ..limits
                }
            )
            .is_err()
        );
    }
}

#[test]
fn repeated_pole_records_preserve_source_and_reject_forged_primitive() {
    use mathematishia_kernel::step_records::teaching::{
        TeachingClaim, TeachingCoverage, TeachingEvidence, record_teaching_steps,
        verify_teaching_steps,
    };
    let variable = Symbol::new("x").unwrap();
    let source = operand(&[1], &variable)
        .divide(operand(&[4, -4, 1], &variable), 32)
        .unwrap();
    let context = EvaluationContext::default();
    let proof = context
        .integrate_real_repeated_pole(&source, &variable)
        .unwrap();
    let evidence = TeachingEvidence::RepeatedPoleIntegral {
        source: &source,
        variable: &variable,
        result: &proof,
    };
    let limits = StepLimits::default();
    let trace = record_teaching_steps(evidence, limits).unwrap();
    assert_eq!(trace.coverage, TeachingCoverage::CompleteTrace);
    assert_eq!(trace.records.len(), 2);
    assert_eq!(
        trace.records[1].claim,
        TeachingClaim::RepeatedPolePrimitive(proof.primitive().clone())
    );
    assert_eq!(verify_teaching_steps(evidence, &trace, limits), Ok(()));
    let mut forged = trace;
    forged.records[1].claim = TeachingClaim::RepeatedPolePrimitive(operand(&[0], &variable));
    assert!(verify_teaching_steps(evidence, &forged, limits).is_err());
}
