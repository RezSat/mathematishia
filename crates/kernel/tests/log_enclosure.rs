use mathema::{Integer, Rational};
use mathematishia_kernel::{
    EvaluationContext, IntervalError, ResourceLimits, log_near_one_enclosure,
    verify_log_near_one_enclosure,
};

fn q(n: i64, d: i64) -> Rational {
    Rational::new(Integer::from(n), Integer::from(d)).unwrap()
}

#[test]
fn signed_log_series_and_exact_one() {
    let ctx = EvaluationContext::default();
    for (x, width, lower, upper) in [
        (q(2, 1), q(1, 36), q(2, 3), q(25, 36)),
        (q(1, 2), q(1, 36), q(-25, 36), q(-2, 3)),
        (q(3, 2), q(1, 180), q(2, 5), q(73, 180)),
    ] {
        let result = log_near_one_enclosure(&ctx, &x, &width).unwrap();
        assert_eq!(result.terms, 1);
        assert_eq!(result.interval.lower(), &lower);
        assert_eq!(result.interval.upper(), &upper);
        verify_log_near_one_enclosure(&ctx, &x, &width, &result).unwrap();
    }
    let exact = log_near_one_enclosure(&ctx, &q(1, 1), &q(1, 10)).unwrap();
    assert_eq!(exact.interval.lower(), &q(0, 1));
    assert_eq!(exact.interval.upper(), &q(0, 1));
}

#[test]
fn rejects_forged_tail_domain_and_budget() {
    let ctx = EvaluationContext::default();
    let mut bad = log_near_one_enclosure(&ctx, &q(2, 1), &q(1, 36)).unwrap();
    bad.tail_bound = q(0, 1);
    assert!(verify_log_near_one_enclosure(&ctx, &q(2, 1), &q(1, 36), &bad).is_err());
    assert_eq!(
        log_near_one_enclosure(&ctx, &q(0, 1), &q(1, 10)),
        Err(IntervalError::Undefined)
    );
    assert_eq!(
        log_near_one_enclosure(&ctx, &q(3, 1), &q(1, 10)),
        Err(IntervalError::UnsupportedDomain)
    );
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    assert!(log_near_one_enclosure(&tiny, &q(2, 1), &q(1, 36)).is_err());
}
