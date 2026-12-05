use mathema::{Condition, Expr, Symbol};
use mathema_frontend::{
    natural::{NaturalV3Request, parse_v1, parse_v2, parse_v3},
    school::evaluate_solution_json,
};
use mathematishia_kernel::{EvaluationContext, ProblemOperation, ProblemStatement};

#[test]
fn calculus_notation_reuses_checked_operations_and_source_restrictions() {
    let context = EvaluationContext::default();
    for (variable, notation, words, operation) in [
        (
            "x",
            "∫ (5*x+3)/(x-7) dx",
            "integrate (5*x+3)/(x-7)",
            ProblemOperation::Integrate,
        ),
        (
            "x",
            "d/dx: ln(abs(x))",
            "differentiate ln(abs(x))",
            ProblemOperation::Differentiate,
        ),
        ("τ", "∫1/τ dτ", "integrate 1/τ", ProblemOperation::Integrate),
    ] {
        let parsed = parse_v3(&context, notation, variable).unwrap();
        let NaturalV3Request::Problem(request) = &parsed else {
            panic!("expected a source-bound calculus request");
        };
        assert_eq!(request.operation, operation);
        let ProblemStatement::Expression(source) = &request.statement else {
            panic!("expected an expression");
        };
        assert!(!source.conditions().is_empty(), "{notation}");
        assert_eq!(parsed, parse_v3(&context, words, variable).unwrap());
        let json = evaluate_solution_json(&context, &["natural", notation, variable]).unwrap();
        assert_eq!(
            json,
            evaluate_solution_json(&context, &["natural", words, variable]).unwrap()
        );
        assert!(json.contains("\"status\":\"conditional\""), "{json}");
        if operation == ProblemOperation::Integrate {
            assert!(
                json.contains("calculus.integrate_real_logarithmic"),
                "{json}"
            );
        }
    }
}

#[test]
fn calculus_notation_does_not_erase_domain_or_admit_ambiguity() {
    let context = EvaluationContext::default();
    let NaturalV3Request::Problem(request) = parse_v3(&context, "∫ 0/x dx", "x").unwrap() else {
        panic!("expected integration request");
    };
    let ProblemStatement::Expression(source) = request.statement else {
        panic!("expected an expression");
    };
    assert_eq!(source.expression(), &Expr::from(0));
    assert_eq!(
        source.conditions(),
        &[Condition::NonZero(Expr::from(Symbol::new("x").unwrap()))]
    );

    for notation in [
        "∫ 1/x",
        "∫ 1/x dy",
        "∫ 1/2x dx",
        "∫ f(x) dx",
        "∫ sqrt(sqrt(x)) dx",
        "∫ x=1 dx",
        "d/dy x",
        "d/dx: x=1",
        "d/dx ln",
        "d/dx sin(pi/2)",
    ] {
        assert!(parse_v3(&context, notation, "x").is_err(), "{notation}");
    }
    for notation in ["∫ 1/x dx", "d/dx: x^2"] {
        assert!(parse_v1(&context, notation, "x").is_err());
        assert!(parse_v2(&context, notation, "x").is_err());
    }
    assert!(parse_v3(&context, "d/d", "d").is_ok());
}
