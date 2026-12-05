use mathema::{Condition, DefinednessError, DomainExpression, Expr, ScalarDomain, Symbol};
use mathematishia_kernel::{
    Assumptions, DomainPreconditionReport, DomainPreconditionStatus, substitute_domain,
};

const DOMAIN: ScalarDomain = ScalarDomain::Real;
const MAX_NODES: usize = 128;
const MAX_CONDITIONS: usize = 16;

fn bound(expression: Expr, domain: ScalarDomain) -> DomainExpression {
    DomainExpression::from_expr_in_domain(expression, domain, MAX_NODES, MAX_CONDITIONS).unwrap()
}

fn substitute(
    source: &DomainExpression,
    symbol: &Symbol,
    replacement: &DomainExpression,
) -> Result<DomainExpression, DefinednessError> {
    substitute_domain(source, symbol, replacement, MAX_NODES, MAX_CONDITIONS)
}

#[test]
fn bound_substitution_rebuilds_the_value_and_guards_once() {
    let x = Symbol::new("x").unwrap();
    let source = bound(Expr::log(Expr::from(x.clone())), DOMAIN);
    let replacement = Expr::add([Expr::from(x.clone()), Expr::from(1)]);
    let result = substitute(&source, &x, &bound(replacement.clone(), DOMAIN)).unwrap();

    assert_eq!(result.expression(), &Expr::log(replacement.clone()));
    assert_eq!(result.conditions(), &[Condition::Positive(replacement)]);
    assert_eq!(result.construction_domain(), Some(DOMAIN));
    assert!(!result.has_external_history());
    assert!(DomainPreconditionReport::check_bound(&result, DOMAIN, &Assumptions::new()).is_ok());
}

#[test]
fn substitution_through_a_retained_guard_inherits_used_replacement_conditions() {
    let x = Symbol::new("x").unwrap();
    let y = Expr::from(Symbol::new("y").unwrap());
    let source = DomainExpression::multiply(
        [
            bound(Expr::from(0), DOMAIN),
            bound(Expr::log(Expr::from(x.clone())), DOMAIN),
        ],
        MAX_CONDITIONS,
    )
    .unwrap();
    assert_eq!(source.expression(), &Expr::from(0));
    let inverse = Expr::pow(y.clone(), Expr::from(-1));
    let replacement = bound(inverse.clone(), DOMAIN);
    let result = substitute(&source, &x, &replacement).unwrap();

    assert_eq!(result.expression(), &Expr::from(0));
    assert_eq!(
        result.conditions(),
        &[Condition::Positive(inverse), Condition::NonZero(y)]
    );
    assert!(!result.has_external_history());
    assert!(DomainPreconditionReport::check_bound(&result, DOMAIN, &Assumptions::new()).is_ok());
    assert_eq!(
        substitute_domain(&source, &x, &replacement, MAX_NODES, 1),
        Err(DefinednessError::ConditionLimitExceeded)
    );
    assert_eq!(
        substitute_domain(&source, &x, &replacement, 1, MAX_CONDITIONS),
        Err(DefinednessError::NodeLimitExceeded)
    );

    let contradicted = substitute(&source, &x, &bound(Expr::from(0), DOMAIN)).unwrap();
    let report =
        DomainPreconditionReport::check_bound(&contradicted, DOMAIN, &Assumptions::new()).unwrap();
    assert_eq!(report.status(), DomainPreconditionStatus::Refuted);
    assert_eq!(
        contradicted.conditions(),
        &[Condition::Positive(Expr::from(0))]
    );
}

#[test]
fn bound_substitution_does_not_upgrade_unbound_or_external_history() {
    let x = Symbol::new("x").unwrap();
    let y = Expr::from(Symbol::new("y").unwrap());
    let source = bound(Expr::log(Expr::from(x.clone())), DOMAIN);
    let unbound = DomainExpression::from_expr(y.clone(), MAX_NODES).unwrap();
    let external = DomainExpression::with_conditions(
        y.clone(),
        [Condition::NonZero(y.clone())],
        MAX_NODES,
        MAX_CONDITIONS,
    )
    .unwrap();
    let bound_external =
        DomainExpression::add([external, bound(Expr::from(0), DOMAIN)], MAX_CONDITIONS).unwrap();

    for replacement in [unbound, bound_external] {
        let result = substitute(&source, &x, &replacement).unwrap();
        assert_eq!(result.construction_domain(), Some(DOMAIN));
        assert!(result.has_external_history());
        assert!(
            result
                .conditions()
                .contains(&Condition::Positive(y.clone()))
        );
    }
    assert_eq!(
        substitute(&source, &x, &bound(y, ScalarDomain::Complex)),
        Err(DefinednessError::DomainMismatch {
            left: DOMAIN,
            right: ScalarDomain::Complex,
        })
    );
}
