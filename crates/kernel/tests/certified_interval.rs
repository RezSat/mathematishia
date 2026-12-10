use mathema::{Integer, Rational};
use mathematishia_kernel::{
    EvaluationContext, IntervalError, IntervalOp, RationalInterval, ResourceLimits,
    interval_arithmetic, interval_reciprocal, verify_interval_arithmetic,
    verify_interval_reciprocal,
};

fn q(n: i64, d: i64) -> Rational {
    Rational::new(Integer::from(n), Integer::from(d)).unwrap()
}

fn r(l: Rational, u: Rational) -> RationalInterval {
    RationalInterval::new(&EvaluationContext::default(), l, u).unwrap()
}

#[test]
fn exact_endpoints_and_division_domains() {
    let ctx = EvaluationContext::default();
    let a = r(q(1, 1), q(2, 1));
    let b = r(q(-3, 1), q(4, 1));
    for (op, expected) in [
        (IntervalOp::Add, r(q(-2, 1), q(6, 1))),
        (IntervalOp::Subtract, r(q(-3, 1), q(5, 1))),
        (IntervalOp::Multiply, r(q(-6, 1), q(8, 1))),
    ] {
        let result = interval_arithmetic(&ctx, &a, &b, op).unwrap();
        assert_eq!(result, expected);
        verify_interval_arithmetic(&ctx, &a, &b, op, &result).unwrap();
    }
    for (input, expected) in [
        (r(q(2, 1), q(3, 1)), r(q(1, 3), q(1, 2))),
        (r(q(-3, 1), q(-2, 1)), r(q(-1, 2), q(-1, 3))),
    ] {
        let actual = interval_reciprocal(&ctx, &input).unwrap();
        assert_eq!(actual, expected);
        verify_interval_reciprocal(&ctx, &input, &actual).unwrap();
    }
    assert_eq!(
        interval_arithmetic(&ctx, &a, &b, IntervalOp::Divide),
        Err(IntervalError::ZeroInDivisor)
    );
    assert_eq!(
        interval_reciprocal(&ctx, &r(q(0, 1), q(0, 1))),
        Err(IntervalError::ZeroInDivisor)
    );
    assert_eq!(
        interval_arithmetic(&ctx, &a, &r(q(2, 1), q(4, 1)), IntervalOp::Divide).unwrap(),
        r(q(1, 4), q(1, 1))
    );
}

#[test]
fn forged_interval_invalid_order_and_work_limit() {
    let ctx = EvaluationContext::default();
    assert_eq!(
        RationalInterval::new(&ctx, q(2, 1), q(1, 1)),
        Err(IntervalError::InvalidInterval)
    );
    let a = r(q(1, 1), q(2, 1));
    let b = r(q(-3, 1), q(4, 1));
    assert!(
        verify_interval_arithmetic(&ctx, &a, &b, IntervalOp::Multiply, &r(q(-5, 1), q(8, 1)))
            .is_err()
    );
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    assert!(interval_arithmetic(&tiny, &a, &b, IntervalOp::Multiply).is_err());
}
