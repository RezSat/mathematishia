use mathema::{Condition, DomainExpression, Expr, Integer, Rational, ScalarDomain, Symbol};
use mathematishia_kernel::{
    Assumptions, CertifiedSolutionSet, DomainPreconditionReport, DomainPreconditionStatus,
    EvaluationContext, ExactQuadraticRoot, PiMultiple, PrincipalSquareRootValue, QuadraticBranch,
    ResourceLimits, TrigFunction, TrigLimits,
};

fn r(n: i64) -> Rational {
    Rational::from(Integer::from(n))
}

fn bound(expression: Expr) -> DomainExpression {
    DomainExpression::from_expr_in_domain(expression, ScalarDomain::Real, 128, 32).unwrap()
}

#[test]
fn wave3_omitted_or_forged_periodic_families() {
    let limits = TrigLimits::default();
    let source = TrigFunction::Sin.periodic_equation(
        r(-7),
        PiMultiple::new(r(2)),
        ExactQuadraticRoot::Rational(Rational::new(Integer::from(1), Integer::from(2)).unwrap()),
        ScalarDomain::Real,
    );
    let good = source.solve(limits).unwrap();
    assert_eq!(good.families.len(), 2);
    assert!(source.verify(&good, limits).unwrap());
    let mut omitted = good.clone();
    omitted.families.pop();
    assert!(!source.verify(&omitted, limits).unwrap());
    let mut duplicated = good.clone();
    duplicated.families[1] = duplicated.families[0].clone();
    assert!(!source.verify(&duplicated, limits).unwrap());
    let mut wrong_period = good.clone();
    wrong_period.families[0].period = PiMultiple::new(r(1));
    assert!(!source.verify(&wrong_period, limits).unwrap());

    let tangent = TrigFunction::Tan.periodic_equation(
        r(-5),
        PiMultiple::new(r(3)),
        ExactQuadraticRoot::Rational(r(1)),
        ScalarDomain::Real,
    );
    let mut missing_poles = tangent.solve(limits).unwrap();
    assert!(tangent.verify(&missing_poles, limits).unwrap());
    missing_poles.excluded_poles = None;
    assert!(!tangent.verify(&missing_poles, limits).unwrap());
}

#[test]
fn wave3_principal_root_rejects_lower_branch() {
    let source = bound(Expr::from(19));
    let assumptions = Assumptions::new();
    let mut claim = DomainPreconditionReport::principal_square_root(&source, &assumptions).unwrap();
    assert!(
        DomainPreconditionReport::verify_principal_square_root(&source, &assumptions, &claim)
            .unwrap()
    );
    let PrincipalSquareRootValue::Exact(ExactQuadraticRoot::Algebraic { branch, .. }) =
        &mut claim.value
    else {
        panic!("expected exact algebraic root");
    };
    *branch = QuadraticBranch::LowerReal;
    assert!(
        !DomainPreconditionReport::verify_principal_square_root(&source, &assumptions, &claim)
            .unwrap()
    );
}

#[test]
fn wave3_derivative_trace_cannot_fill_holes_or_reorder_steps() {
    let context = EvaluationContext::default();
    let variable = Symbol::new("x").unwrap();
    let x = Expr::from(variable.clone());
    let numerator = bound(Expr::add([
        Expr::pow(x.clone(), Expr::from(2)),
        Expr::from(-169),
    ]));
    let denominator = bound(Expr::add([x, Expr::from(-13)]));
    let source = numerator.divide(denominator, 32).unwrap();
    let good = context
        .differentiate_rational_domain_expression(&source, &variable)
        .unwrap();
    assert_eq!(good[1].candidate.expression(), &Expr::from(1));
    assert!(good[0].value.evaluate(&r(13)).is_err());
    assert_eq!(good[0].value.evaluate(&r(12)), Ok(r(1)));
    assert!(
        context
            .verify_rational_domain_derivative(&source, &variable, &good)
            .is_ok()
    );
    let mut filled = good.clone();
    filled[1].candidate = bound(Expr::from(1));
    assert!(
        context
            .verify_rational_domain_derivative(&source, &variable, &filled)
            .is_err()
    );
    let mut swapped = good;
    swapped.swap(0, 1);
    assert!(
        context
            .verify_rational_domain_derivative(&source, &variable, &swapped)
            .is_err()
    );
}

#[test]
fn wave3_log_absolute_value_preserves_its_pole() {
    let assumptions = Assumptions::new();
    for (value, expected) in [
        (-17, DomainPreconditionStatus::Proven),
        (0, DomainPreconditionStatus::Refuted),
        (17, DomainPreconditionStatus::Proven),
    ] {
        let argument = Expr::from(value);
        let source = bound(Expr::log(Expr::abs(argument.clone())));
        assert_eq!(source.conditions(), &[Condition::NonZero(argument)]);
        let report = DomainPreconditionReport::check_bound(
            &source,
            ScalarDomain::Real,
            &assumptions,
        )
        .unwrap();
        assert_eq!(report.status(), expected);
    }
}

#[test]
fn wave3_partial_roots_cannot_be_relabelled_as_empty_or_verified_under_zero_budget() {
    let context = EvaluationContext::default();
    let variable = Symbol::new("x").unwrap();
    let domain = ScalarDomain::Real;
    let left = bound(Expr::add([
        Expr::pow(Expr::from(variable.clone()), Expr::from(4)),
        Expr::from(-11),
    ]));
    let right = bound(Expr::from(0));
    let good = context
        .solve_pattern_polynomial_equation(&left, &right, &variable, domain)
        .unwrap()
        .unwrap();
    assert!(matches!(good.solutions, CertifiedSolutionSet::Partial { .. }));
    assert!(
        context
            .verify_pattern_polynomial_equation(&left, &right, &variable, domain, &good)
            .unwrap()
    );
    let mut false_empty = good.clone();
    false_empty.solutions = CertifiedSolutionSet::None;
    assert!(
        !context
            .verify_pattern_polynomial_equation(&left, &right, &variable, domain, &false_empty)
            .unwrap()
    );
    let limited = EvaluationContext::new(ResourceLimits {
        max_work_units: 0,
        ..ResourceLimits::default()
    });
    assert!(
        limited
            .verify_pattern_polynomial_equation(&left, &right, &variable, domain, &good)
            .is_err()
    );
}
