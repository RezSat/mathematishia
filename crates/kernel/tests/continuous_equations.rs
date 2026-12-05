use mathema::{DomainExpression, Integer, Rational, ScalarDomain, Symbol};
use mathematishia_kernel::{
    CertifiedSolutionSet, EvaluationContext, EvaluationError, ExactQuadraticRoot,
    PolynomialEquationError, PolynomialRootMultiplicity, ProblemOperation, ProblemRequest,
    ProblemResult, ProblemStatement, QuadraticBranch, RationalPolynomial, ResourceLimitKind,
    ResourceLimits, SchoolFactorRule, SchoolPolynomialResult,
};

fn polynomial(coefficients: &[i64]) -> RationalPolynomial {
    RationalPolynomial::new(
        coefficients
            .iter()
            .map(|&coefficient| Rational::from(Integer::from(coefficient)))
            .collect(),
    )
}

fn source(
    polynomial: &RationalPolynomial,
    variable: &Symbol,
    domain: ScalarDomain,
) -> DomainExpression {
    DomainExpression::from_expr_in_domain(polynomial.to_expr(variable), domain, 128, 32).unwrap()
}

fn rational_root(value: i64, multiplicity: usize) -> PolynomialRootMultiplicity {
    PolynomialRootMultiplicity::new(
        ExactQuadraticRoot::Rational(Rational::from(Integer::from(value))),
        multiplicity,
    )
}

#[test]
fn grouped_quartic_retains_scalar_and_repeated_root() {
    let context = EvaluationContext::default();
    let variable = Symbol::new("x").unwrap();
    let domain = ScalarDomain::Real;
    // 3(x² − 1)(x² + x − 2) = 3(x + 1)(x + 2)(x − 1)².
    let left = source(&polynomial(&[6, -3, -9, 3, 3]), &variable, domain);
    let right = source(&polynomial(&[]), &variable, domain);
    let result = context
        .solve_school_polynomial_equation(&left, &right, &variable, domain)
        .unwrap()
        .unwrap();
    let SchoolPolynomialResult::Factored(proof) = &result else {
        panic!("expected grouped factors");
    };
    assert_eq!(proof.rule, SchoolFactorRule::GroupedBlocks);
    assert_eq!(proof.unit, Rational::from(Integer::from(3)));
    assert_eq!(
        proof.factors,
        [polynomial(&[-1, 0, 1]), polynomial(&[-2, 1, 1])]
    );
    assert_eq!(
        result.solutions(),
        &CertifiedSolutionSet::Finite(vec![
            rational_root(-2, 1),
            rational_root(-1, 1),
            rational_root(1, 2)
        ])
    );
    assert!(
        context
            .verify_school_polynomial_equation(&left, &right, &variable, domain, &result)
            .unwrap()
    );

    let request = ProblemRequest {
        operation: ProblemOperation::SolveSourceEquation,
        statement: ProblemStatement::SourceEquation { left, right },
        variables: vec![variable],
        domain,
    };
    let json = ProblemResult::school_solution_json(&context, &request, false).unwrap();
    assert!(json.contains("polynomial.grouped_blocks"), "{json}");
    assert!(json.contains("\"multiplicity\":2"), "{json}");
}

#[test]
fn grouped_quartic_verifies_complex_and_real_classification() {
    let context = EvaluationContext::default();
    let variable = Symbol::new("x").unwrap();
    // (x² + 2)(x + 2)(x − 1) has two rational roots and two imaginary roots.
    for domain in [
        ScalarDomain::Rational,
        ScalarDomain::Real,
        ScalarDomain::Complex,
    ] {
        let left = source(&polynomial(&[-4, 2, 0, 1, 1]), &variable, domain);
        let right = source(&polynomial(&[]), &variable, domain);
        let result = context
            .solve_school_polynomial_equation(&left, &right, &variable, domain)
            .unwrap()
            .unwrap();
        let mut expected = vec![rational_root(-2, 1), rational_root(1, 1)];
        if domain == ScalarDomain::Complex {
            for branch in [
                QuadraticBranch::NegativeImaginary,
                QuadraticBranch::PositiveImaginary,
            ] {
                expected.push(PolynomialRootMultiplicity::new(
                    ExactQuadraticRoot::Algebraic {
                        minimal_polynomial: polynomial(&[2, 0, 1]),
                        branch,
                    },
                    1,
                ));
            }
        }
        let CertifiedSolutionSet::Finite(roots) = result.solutions() else {
            panic!("expected a complete finite solution set over {domain:?}");
        };
        assert_eq!(roots.len(), expected.len());
        assert!(expected.iter().all(|root| roots.contains(root)));
    }
}

#[test]
fn grouped_quartic_rejects_forged_factors_and_exhausted_budget() {
    let context = EvaluationContext::default();
    let variable = Symbol::new("x").unwrap();
    let domain = ScalarDomain::Real;
    let left = source(&polynomial(&[2, -2, -3, 1, 1]), &variable, domain);
    let right = source(&polynomial(&[]), &variable, domain);
    let result = context
        .solve_school_polynomial_equation(&left, &right, &variable, domain)
        .unwrap()
        .unwrap();

    let mut forged = result.clone();
    let SchoolPolynomialResult::Factored(proof) = &mut forged else {
        panic!("expected grouped factors");
    };
    proof.factors[0] = polynomial(&[-3, 0, 1]);
    assert!(
        !context
            .verify_school_polynomial_equation(&left, &right, &variable, domain, &forged)
            .unwrap()
    );

    let changed_constant = source(&polynomial(&[3, -2, -3, 1, 1]), &variable, domain);
    assert!(
        context
            .solve_school_polynomial_equation(&changed_constant, &right, &variable, domain)
            .unwrap()
            .is_none()
    );

    let x = source(&polynomial(&[0, 1]), &variable, domain);
    let canceled_term = right.clone().divide(x, 32).unwrap();
    let restricted = DomainExpression::add([left.clone(), canceled_term], 32).unwrap();
    assert_eq!(restricted.expression(), left.expression());
    assert!(!restricted.conditions().is_empty());
    assert!(matches!(
        context.solve_school_polynomial_equation(&restricted, &right, &variable, domain),
        Err(PolynomialEquationError::Certificate(
            mathematishia_kernel::SolutionCertificateError::UnsupportedDomain
        ))
    ));

    let limited = EvaluationContext::new(ResourceLimits {
        max_work_units: 0,
        ..ResourceLimits::default()
    });
    assert_eq!(
        limited.verify_school_polynomial_equation(&left, &right, &variable, domain, &result),
        Err(PolynomialEquationError::Evaluation(EvaluationError::Limit(
            ResourceLimitKind::WorkUnits
        )))
    );
}
