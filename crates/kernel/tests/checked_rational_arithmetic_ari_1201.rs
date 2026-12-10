use mathema::{Integer, Rational};
use mathematishia_kernel::{
    CheckedRationalOp, EvaluationContext, ResourceLimits, checked_rational_arithmetic,
    verify_checked_rational_arithmetic,
};

fn q(n: i64, d: i64) -> Rational {
    Rational::new(Integer::from(n), Integer::from(d)).unwrap()
}

#[test]
fn exact_arithmetic_and_inverse_checks() {
    use CheckedRationalOp::*;
    let ctx = EvaluationContext::default();
    for (a, b, op, expected) in [
        (q(2, 3), q(5, 6), Add, q(3, 2)),
        (q(1, 6), q(1, 15), Add, q(7, 30)),
        (q(1, 2), q(1, 2), Subtract, q(0, 1)),
        (q(-6, 35), q(9, 14), Divide, q(-4, 15)),
        (q(3, 5), q(-10, 9), Multiply, q(-2, 3)),
        (q(0, 1), q(-7, 13), Divide, q(0, 1)),
    ] {
        let result = checked_rational_arithmetic(&ctx, &a, &b, op).unwrap();
        assert_eq!(result, expected);
        verify_checked_rational_arithmetic(&ctx, &a, &b, op, &result).unwrap();
        assert!(
            verify_checked_rational_arithmetic(&ctx, &a, &b, op, &(&result + &q(1, 1))).is_err()
        );
    }
}

#[test]
fn cancellation_precedes_large_products() {
    let big = "340282366920938463463374607431768211457"
        .parse::<Integer>()
        .unwrap();
    let a = Rational::new(big.clone(), Integer::from(3)).unwrap();
    let b = Rational::new(Integer::from(3), big.clone()).unwrap();
    let ctx = EvaluationContext::new(ResourceLimits {
        max_scalar_bits: 130,
        max_intermediate_scalar_bits: 130,
        ..ResourceLimits::default()
    });
    assert_eq!(
        checked_rational_arithmetic(&ctx, &a, &b, CheckedRationalOp::Multiply).unwrap(),
        q(1, 1)
    );
    assert_eq!(
        checked_rational_arithmetic(&ctx, &a, &a, CheckedRationalOp::Divide).unwrap(),
        q(1, 1)
    );
    assert!(checked_rational_arithmetic(&ctx, &a, &a, CheckedRationalOp::Multiply).is_err());
    assert!(checked_rational_arithmetic(&ctx, &a, &q(0, 1), CheckedRationalOp::Divide).is_err());
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    assert!(checked_rational_arithmetic(&tiny, &a, &b, CheckedRationalOp::Multiply).is_err());
}
