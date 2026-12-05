use mathema::{Integer, Rational};
use mathema_frontend::advanced::AdvancedError;
use mathema_frontend::natural::{NaturalV3Request, parse_v1, parse_v2, parse_v3};
use mathema_frontend::school::evaluate_solution_json;
use mathematishia_kernel::{EvaluationContext, ProblemOperation, ResourceLimits, TrigFunction};

fn rational(numerator: i64, denominator: i64) -> Rational {
    Rational::new(Integer::from(numerator), Integer::from(denominator)).unwrap()
}

#[test]
fn periodic_equations_accept_a_rational_target_on_either_side() {
    let context = EvaluationContext::new(ResourceLimits::default());
    for (left_target, right_target, expected_function, expected_target) in [
        (
            "solve: (1+1)/4 = sin(2x−π/3)",
            "solve: sin(2x−π/3) = 1/2",
            TrigFunction::Sin,
            rational(1, 2),
        ),
        (
            "0 = cos(2x−π/3)",
            "cos(2x−π/3) = 0",
            TrigFunction::Cos,
            rational(0, 1),
        ),
        (
            "1 = tan(2x−π/3)",
            "tan(2x−π/3) = 1",
            TrigFunction::Tan,
            rational(1, 1),
        ),
    ] {
        let request = parse_v3(&context, left_target, "x").unwrap();
        let NaturalV3Request::Periodic {
            ref function,
            ref slope,
            ref shift,
            ref target,
            ref variable,
        } = request
        else {
            panic!("expected a checked periodic request for {left_target}");
        };
        assert_eq!(*function, expected_function);
        assert_eq!(slope, &rational(2, 1));
        assert_eq!(shift.coefficient(), &rational(-1, 3));
        assert_eq!(target, &expected_target);
        assert_eq!(variable.name(), "x");
        assert_eq!(request, parse_v3(&context, right_target, "x").unwrap());

        let solution = evaluate_solution_json(&context, &["natural", left_target]).unwrap();
        assert!(solution.contains("trig.periodic_families"), "{solution}");
        assert_eq!(
            solution,
            evaluate_solution_json(&context, &["natural", right_target]).unwrap()
        );
    }
}

#[test]
fn reversing_the_sides_does_not_expand_periodic_admission() {
    let context = EvaluationContext::new(ResourceLimits::default());
    for input in [
        "cos(x) = sin(x)",
        "0/x = sin(x)",
        "1/2x = sin(x)",
        "1/2 = sin(0/x+2x)",
        "1/2 = sin(2y)",
        "1/2 = sin(x+1)",
        "1/2 = 2sin(x)",
        "evaluate: 1/2 = sin(2x)",
        "1 = 0 = cos(x)",
    ] {
        assert!(parse_v3(&context, input, "x").is_err(), "{input}");
    }

    let input = "1/2 = sin(2x)";
    assert!(parse_v1(&context, input, "x").is_err());
    let legacy = parse_v2(&context, input, "x").unwrap();
    assert_eq!(legacy.operation, ProblemOperation::SolveSourceEquation);

    let padded = format!("{input:4096}");
    assert!(parse_v3(&context, &padded, "x").is_ok());
    assert!(matches!(
        parse_v3(&context, &(padded + " "), "x"),
        Err(AdvancedError::Resource(_))
    ));
}
