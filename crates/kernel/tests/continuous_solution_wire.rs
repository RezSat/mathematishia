use mathema::{DomainExpression, Expr, ScalarDomain, Symbol};
use mathematishia_kernel::{
    EvaluationContext, ProblemOperation, ProblemRequest, ProblemResult, ProblemStatement,
    checked_school_json,
};

fn derivative_request(source: DomainExpression, variable: Symbol) -> ProblemRequest {
    ProblemRequest {
        operation: ProblemOperation::Differentiate,
        statement: ProblemStatement::Expression(source),
        variables: vec![variable],
        domain: ScalarDomain::Real,
    }
}

#[test]
fn checked_rational_teaching_has_display_and_keeps_the_source_hole() {
    let context = EvaluationContext::default();
    let variable = Symbol::new("x").unwrap();
    let x = Expr::from(variable.clone());
    let original = Expr::mul([
        Expr::add([Expr::pow(x.clone(), 2.into()), (-1).into()]),
        Expr::pow(Expr::add([x, (-1).into()]), (-1).into()),
    ]);
    let source =
        DomainExpression::from_expr_in_domain(original.clone(), ScalarDomain::Real, 128, 32)
            .unwrap();
    let request = derivative_request(source, variable);
    let legacy = checked_school_json(&context, &request).unwrap();
    let json = ProblemResult::school_solution_json(&context, &request, false).unwrap();
    assert!(json.contains(r#""schema_version":2"#));
    assert!(json.contains(r#""coverage":"complete_trace""#));
    assert!(json.contains(r#""kind":"nonzero""#));
    assert!(json.contains(r#""excluded_zero_sets":[[{"numerator":"-1","denominator":"1"},{"numerator":"1","denominator":"1"}]]"#));
    assert!(json.contains(&format!(r#""display":{{"before":"{original}","after":"#)));
    assert!(json.contains(r#""after":"1"}"#));
    assert_eq!(json.matches(r#""display":"#).count(), 3);
    assert!(json.contains(r#""kind":"rational_normalization""#));
    assert!(json.contains(r#""display":"("#));
    assert_eq!(
        json,
        ProblemResult::school_solution_json(&context, &request, false).unwrap()
    );
    assert!(json.contains(r#""alternative":{"status":"not_requested"}"#));
    let alternatives = ProblemResult::school_solution_json(&context, &request, true).unwrap();
    assert!(alternatives.contains(r#""alternative":{"status":"not_available"}"#));
    assert!(legacy.contains(r#""schema_version":1"#));
    assert!(!legacy.contains(r#""display":"#));
    assert_eq!(legacy, checked_school_json(&context, &request).unwrap());
}

#[test]
fn unbound_source_does_not_publish_display() {
    let context = EvaluationContext::default();
    let request = derivative_request(
        DomainExpression::from_expr(1.into(), 16).unwrap(),
        Symbol::new("x").unwrap(),
    );
    let json = ProblemResult::school_solution_json(&context, &request, true).unwrap();
    assert!(json.contains(r#""status":"unsupported""#));
    assert!(json.contains(r#""coverage":"none","steps":[]"#));
    assert!(json.contains(r#""status":"primary_not_complete""#));
    assert!(!json.contains(r#""display":"#));
}
