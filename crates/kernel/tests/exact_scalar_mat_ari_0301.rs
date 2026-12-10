use mathema::{Integer, Rational};
use mathematishia_kernel::{
    EvaluationContext, ExactRootError, ResourceLimits, checked_rational_division, integer_nth_root,
    rational_nth_root, verify_checked_rational_division, verify_integer_nth_root,
    verify_rational_nth_root,
};

fn i(n: i32) -> Integer {
    Integer::from(n)
}

fn q(n: i32, d: i32) -> Rational {
    Rational::new(i(n), i(d)).unwrap()
}

#[test]
fn integer_roots_and_signed_exactness() {
    let ctx = EvaluationContext::default();
    for (n, k, floor, exact) in [
        (0, 2, 0, Some(0)),
        (1, 64, 1, Some(1)),
        (15, 2, 3, None),
        (-27, 3, 3, Some(-3)),
        (-9, 3, 2, None),
        (65536, 8, 4, Some(4)),
    ] {
        let result = integer_nth_root(&ctx, &i(n), k).unwrap();
        assert_eq!(result.magnitude_floor, i(floor));
        assert_eq!(result.exact_value, exact.map(i));
        verify_integer_nth_root(&ctx, &i(n), k, &result).unwrap();
    }
    assert_eq!(
        integer_nth_root(&ctx, &i(-4), 2),
        Err(ExactRootError::UndefinedEvenRoot)
    );
    assert_eq!(
        integer_nth_root(&ctx, &i(4), 1),
        Err(ExactRootError::InvalidDegree)
    );
}

#[test]
fn rational_roots_and_checked_division() {
    let ctx = EvaluationContext::default();
    for (value, degree, expected) in [
        (q(16, 81), 4, Some(q(2, 3))),
        (q(-8, 27), 3, Some(q(-2, 3))),
        (q(2, 1), 2, None),
        (q(0, 1), 2, Some(q(0, 1))),
        (q(4, 3), 2, None),
    ] {
        let root = rational_nth_root(&ctx, &value, degree).unwrap();
        assert_eq!(root.value, expected);
        verify_rational_nth_root(&ctx, &value, degree, &root).unwrap();
    }
    let result = checked_rational_division(&ctx, &q(-6, 35), &q(9, 14)).unwrap();
    assert_eq!(result, q(-4, 15));
    verify_checked_rational_division(&ctx, &q(-6, 35), &q(9, 14), &result).unwrap();
    assert!(checked_rational_division(&ctx, &q(1, 1), &q(0, 1)).is_err());
}

#[test]
fn forged_roots_and_resource_refusal() {
    let ctx = EvaluationContext::default();
    let n = "340282366920938463463374607431768211456"
        .parse::<Integer>()
        .unwrap();
    let result = integer_nth_root(&ctx, &n, 64).unwrap();
    assert_eq!(result.exact_value, Some(i(4)));
    let mut bad = integer_nth_root(&ctx, &i(15), 2).unwrap();
    bad.magnitude_floor = i(4);
    assert!(verify_integer_nth_root(&ctx, &i(15), 2, &bad).is_err());
    let mut bad = rational_nth_root(&ctx, &q(16, 81), 4).unwrap();
    bad.value = None;
    assert!(verify_rational_nth_root(&ctx, &q(16, 81), 4, &bad).is_err());
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    assert!(integer_nth_root(&tiny, &i(15), 2).is_err());
}
