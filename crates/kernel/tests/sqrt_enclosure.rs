use mathema::{Integer, Rational};
use mathematishia_kernel::{
    EvaluationContext, IntervalError, RationalInterval, ResourceLimits, sqrt_enclosure,
    verify_sqrt_enclosure,
};

fn q(n: i64, d: i64) -> Rational {
    Rational::new(Integer::from(n), Integer::from(d)).unwrap()
}

#[test]
fn dyadic_enclosures_and_exact_squares() {
    let ctx = EvaluationContext::default();
    for (radicand, lower, upper, k) in [
        (q(2, 1), q(11, 8), q(23, 16), 22),
        (q(9, 4), q(3, 2), q(3, 2), 24),
        (q(0, 1), q(0, 1), q(0, 1), 0),
    ] {
        let result = sqrt_enclosure(&ctx, &radicand, 4).unwrap();
        assert_eq!(result.interval.lower(), &lower);
        assert_eq!(result.interval.upper(), &upper);
        assert_eq!(result.scaled_floor, Integer::from(k));
        verify_sqrt_enclosure(&ctx, &radicand, 4, &result).unwrap();
    }
    let result = sqrt_enclosure(&ctx, &q(2, 1), 64).unwrap();
    assert!(result.interval.lower() * result.interval.lower() <= q(2, 1));
    assert!(result.interval.upper() * result.interval.upper() >= q(2, 1));
}

#[test]
fn rejects_wrong_precision_and_forgery() {
    let ctx = EvaluationContext::default();
    assert_eq!(
        sqrt_enclosure(&ctx, &q(-1, 1), 4),
        Err(IntervalError::Undefined)
    );
    assert_eq!(
        sqrt_enclosure(&ctx, &q(2, 1), 0),
        Err(IntervalError::InvalidPrecision)
    );
    let mut bad = sqrt_enclosure(&ctx, &q(2, 1), 4).unwrap();
    bad.interval = RationalInterval::new(&ctx, q(11, 8), q(11, 8)).unwrap();
    assert!(verify_sqrt_enclosure(&ctx, &q(2, 1), 4, &bad).is_err());
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    assert!(sqrt_enclosure(&tiny, &q(2, 1), 4).is_err());
}
