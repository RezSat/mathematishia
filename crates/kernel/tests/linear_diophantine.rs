use mathema::Integer;
use mathematishia_kernel::{
    EvaluationContext, IntegerLinearSolutions, ResourceLimits, solve_linear_diophantine,
    verify_linear_diophantine,
};

fn i(n: i32) -> Integer {
    Integer::from(n)
}

#[test]
fn primitive_families_and_degenerate_cases() {
    let ctx = EvaluationContext::default();
    for (a, b, c, dx, dy) in [(6, 9, 3, 3, -2), (0, 4, 8, 1, 0), (-6, 9, 3, 3, 2)] {
        let (a, b, c) = (i(a), i(b), i(c));
        let result = solve_linear_diophantine(&ctx, &a, &b, &c).unwrap();
        let IntegerLinearSolutions::Family {
            base_x,
            base_y,
            step_x,
            step_y,
        } = &result.solutions
        else {
            panic!("expected family");
        };
        assert_eq!((step_x, step_y), (&i(dx), &i(dy)));
        for t in [-7, 0, 9] {
            let x = base_x + &(step_x * &i(t));
            let y = base_y + &(step_y * &i(t));
            assert_eq!(&a * &x + &b * &y, c);
        }
        verify_linear_diophantine(&ctx, &a, &b, &c, &result).unwrap();
    }
    for (a, b, c, expected) in [
        (0, 0, 0, IntegerLinearSolutions::AllPairs),
        (0, 0, 1, IntegerLinearSolutions::Empty),
        (6, 9, 2, IntegerLinearSolutions::Empty),
    ] {
        let result = solve_linear_diophantine(&ctx, &i(a), &i(b), &i(c)).unwrap();
        assert_eq!(result.solutions, expected);
        verify_linear_diophantine(&ctx, &i(a), &i(b), &i(c), &result).unwrap();
    }
}

#[test]
fn rejects_nonprimitive_direction_wrong_base_and_missing_case() {
    let ctx = EvaluationContext::default();
    let (a, b, c) = (i(6), i(9), i(3));
    let good = solve_linear_diophantine(&ctx, &a, &b, &c).unwrap();
    let mut bad = good.clone();
    if let IntegerLinearSolutions::Family { step_x, step_y, .. } = &mut bad.solutions {
        *step_x = &*step_x * &i(2);
        *step_y = &*step_y * &i(2);
    }
    assert!(verify_linear_diophantine(&ctx, &a, &b, &c, &bad).is_err());
    bad = good.clone();
    if let IntegerLinearSolutions::Family { base_x, .. } = &mut bad.solutions {
        *base_x = &*base_x + &i(1);
    }
    assert!(verify_linear_diophantine(&ctx, &a, &b, &c, &bad).is_err());
    bad = good;
    bad.solutions = IntegerLinearSolutions::Empty;
    assert!(verify_linear_diophantine(&ctx, &a, &b, &c, &bad).is_err());
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 0,
        ..ResourceLimits::default()
    });
    assert!(solve_linear_diophantine(&tiny, &a, &b, &c).is_err());
}
