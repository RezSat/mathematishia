use mathema::{Integer, Rational};
use mathematishia_kernel::{
    EvaluationContext, IntervalError, ResourceLimits, pi_enclosure, verify_pi_enclosure,
};

fn q(n: i64, d: i64) -> Rational {
    Rational::new(Integer::from(n), Integer::from(d)).unwrap()
}

#[test]
fn machin_directed_bounds_and_narrow_enclosure() {
    let ctx = EvaluationContext::default();
    let coarse = pi_enclosure(&ctx, &q(1, 20)).unwrap();
    assert_eq!(coarse.atan_one_fifth.terms, 1);
    assert_eq!(coarse.atan_one_over_239.terms, 1);
    assert_eq!(coarse.interval.lower(), &(q(16 * 74, 375) - q(4, 239)));
    let upper = q(16, 5) - q(4, 239) + q(4, 3 * 239 * 239 * 239);
    assert_eq!(coarse.interval.upper(), &upper);
    verify_pi_enclosure(&ctx, &q(1, 20), &coarse).unwrap();
    let narrow = pi_enclosure(&ctx, &q(1, 1_000_000)).unwrap();
    assert!(narrow.interval.lower() > &q(314159, 100000));
    assert!(narrow.interval.upper() < &q(314160, 100000));
    assert!(narrow.interval.upper() < &q(22, 7));
    verify_pi_enclosure(&ctx, &q(1, 1_000_000), &narrow).unwrap();
}

#[test]
fn rejects_altered_series_and_width() {
    let ctx = EvaluationContext::default();
    let mut bad = pi_enclosure(&ctx, &q(1, 20)).unwrap();
    bad.atan_one_fifth.next_term = q(0, 1);
    assert!(verify_pi_enclosure(&ctx, &q(1, 20), &bad).is_err());
    assert_eq!(
        pi_enclosure(&ctx, &q(0, 1)),
        Err(IntervalError::InvalidWidth)
    );
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    assert!(pi_enclosure(&tiny, &q(1, 20)).is_err());
}
