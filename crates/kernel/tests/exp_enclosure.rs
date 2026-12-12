use mathema::{Integer, Rational};
use mathematishia_kernel::{
    EvaluationContext, IntervalError, ResourceLimits, exp_small_enclosure,
    verify_exp_small_enclosure,
};

fn q(n: i64, d: i64) -> Rational {
    Rational::new(Integer::from(n), Integer::from(d)).unwrap()
}

#[test]
fn exact_taylor_bounds_and_zero() {
    let ctx = EvaluationContext::default();
    for (x, sum, lower, upper) in [
        (q(1, 1), q(5, 2), q(41, 18), q(49, 18)),
        (q(-1, 1), q(1, 2), q(5, 18), q(13, 18)),
    ] {
        let result = exp_small_enclosure(&ctx, &x, &q(4, 9)).unwrap();
        assert_eq!(result.degree, 2);
        assert_eq!(result.partial_sum, sum);
        assert_eq!(result.tail_bound, q(2, 9));
        assert_eq!(result.interval.lower(), &lower);
        assert_eq!(result.interval.upper(), &upper);
        verify_exp_small_enclosure(&ctx, &x, &q(4, 9), &result).unwrap();
    }
    let exact = exp_small_enclosure(&ctx, &q(0, 1), &q(1, 100)).unwrap();
    assert_eq!(exact.interval.lower(), &q(1, 1));
    assert_eq!(exact.interval.upper(), &q(1, 1));
}

#[test]
fn rejects_too_small_tail_and_outside_domain() {
    let ctx = EvaluationContext::default();
    let mut bad = exp_small_enclosure(&ctx, &q(1, 1), &q(1, 10)).unwrap();
    bad.tail_bound = q(0, 1);
    assert!(verify_exp_small_enclosure(&ctx, &q(1, 1), &q(1, 10), &bad).is_err());
    assert_eq!(
        exp_small_enclosure(&ctx, &q(2, 1), &q(1, 10)),
        Err(IntervalError::UnsupportedDomain)
    );
    assert_eq!(
        exp_small_enclosure(&ctx, &q(1, 1), &q(0, 1)),
        Err(IntervalError::InvalidWidth)
    );
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    assert!(exp_small_enclosure(&tiny, &q(1, 1), &q(1, 10)).is_err());
}
