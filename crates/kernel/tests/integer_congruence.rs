use mathema::Integer;
use mathematishia_kernel::{
    EvaluationContext, IntegerCongruence, IntegerCongruenceError, ResourceLimits,
    solve_integer_crt, verify_integer_crt,
};

fn c(a: i32, m: i32) -> IntegerCongruence {
    IntegerCongruence {
        residue: Integer::from(a),
        modulus: Integer::from(m),
    }
}

#[test]
fn generalized_crt_and_modulus_one() {
    let ctx = EvaluationContext::default();
    for (input, expected) in [
        (vec![c(2, 6), c(5, 9)], Some(c(14, 18))),
        (vec![c(2, 3), c(3, 5)], Some(c(8, 15))),
        (vec![c(-1, 4), c(3, 6)], Some(c(3, 12))),
        (vec![c(42, 1), c(8, 11), c(-3, 11)], Some(c(8, 11))),
        (vec![c(0, 2), c(1, 4)], None),
        (vec![c(2, 3), c(3, 5), c(0, 15)], None),
    ] {
        let result = solve_integer_crt(&ctx, &input).unwrap();
        assert_eq!(result.solution, expected);
        verify_integer_crt(&ctx, &input, &result).unwrap();
        let reversed: Vec<_> = input.iter().cloned().rev().collect();
        assert_eq!(
            solve_integer_crt(&ctx, &reversed).unwrap().solution,
            expected
        );
    }
}

#[test]
fn inconsistent_and_forged_evidence() {
    let ctx = EvaluationContext::default();
    let input = vec![c(2, 6), c(5, 9)];
    let good = solve_integer_crt(&ctx, &input).unwrap();
    let mut bad = good.clone();
    bad.steps[0].combined = Some(c(14, 36));
    assert!(verify_integer_crt(&ctx, &input, &bad).is_err());
    bad = good.clone();
    bad.solution = Some(c(2, 18));
    assert!(verify_integer_crt(&ctx, &input, &bad).is_err());
    bad = good;
    bad.steps[0].combined = None;
    assert!(verify_integer_crt(&ctx, &input, &bad).is_err());
    assert_eq!(
        solve_integer_crt(&ctx, &[c(0, 2), c(1, 4), c(0, 0)]),
        Err(IntegerCongruenceError::InvalidModulus)
    );
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    assert!(solve_integer_crt(&tiny, &input).is_err());
}
