use mathema::Integer;
use mathematishia_kernel::{
    EvaluationContext, EvaluationError, IntegerCongruenceError, ResourceLimitKind, ResourceLimits,
    integer_extended_gcd, verify_integer_bezout,
};

#[test]
fn signed_euclidean_division() {
    for (a, d, q, r) in [
        (-13, 5, -3, 2),
        (-13, -5, 3, 2),
        (13, -5, -2, 3),
        (0, -5, 0, 0),
        (-1, -2, 1, 1),
        (12, -3, -4, 0),
    ] {
        assert_eq!(
            Integer::from(a).div_rem_euclidean(&Integer::from(d)),
            Some((Integer::from(q), Integer::from(r)))
        );
    }
    assert_eq!(Integer::one().div_rem_euclidean(&Integer::zero()), None);
}

#[test]
fn exact_gcd_and_bezout_cases() {
    let ctx = EvaluationContext::default();
    for (a, b, g) in [
        (240, 46, 2),
        (-12, 18, 6),
        (0, -7, 7),
        (0, 0, 0),
        (391, 299, 23),
    ] {
        let (a, b) = (Integer::from(a), Integer::from(b));
        let result = integer_extended_gcd(&ctx, &a, &b).unwrap();
        assert_eq!(result.gcd, Integer::from(g));
        assert_eq!(&a * &result.u + &b * &result.v, result.gcd);
        verify_integer_bezout(&ctx, &a, &b, &result).unwrap();
        assert_eq!(integer_extended_gcd(&ctx, &b, &a).unwrap().gcd, result.gcd);
    }
}

#[test]
fn rejects_forged_witness_and_trace() {
    let ctx = EvaluationContext::default();
    let (a, b) = (Integer::from(240), Integer::from(46));
    let good = integer_extended_gcd(&ctx, &a, &b).unwrap();
    let mut bad = good.clone();
    bad.gcd = Integer::from(-2);
    assert!(verify_integer_bezout(&ctx, &a, &b, &bad).is_err());
    bad = good.clone();
    bad.u = Integer::zero();
    assert!(verify_integer_bezout(&ctx, &a, &b, &bad).is_err());
    bad = good.clone();
    bad.divisions[0].remainder = Integer::from(46);
    assert!(verify_integer_bezout(&ctx, &a, &b, &bad).is_err());
    bad = good.clone();
    assert!(bad.divisions.pop().is_some());
    assert!(verify_integer_bezout(&ctx, &a, &b, &bad).is_err());
    assert!(verify_integer_bezout(&ctx, &b, &a, &good).is_err());
}

#[test]
fn cumulative_work_and_input_limits() {
    let a = Integer::from(240);
    let b = Integer::from(46);
    let ctx = EvaluationContext::new(ResourceLimits {
        max_work_units: 0,
        ..ResourceLimits::default()
    });
    assert_eq!(
        integer_extended_gcd(&ctx, &a, &b),
        Err(IntegerCongruenceError::Evaluation(EvaluationError::Limit(
            ResourceLimitKind::WorkUnits
        )))
    );
    let ctx = EvaluationContext::new(ResourceLimits {
        max_scalar_bits: 4,
        ..ResourceLimits::default()
    });
    assert_eq!(
        integer_extended_gcd(&ctx, &a, &b),
        Err(IntegerCongruenceError::Evaluation(EvaluationError::Limit(
            ResourceLimitKind::ScalarBits
        )))
    );
}

#[test]
fn arbitrary_precision_and_forged_coefficient() {
    let ctx = EvaluationContext::default();
    let a = "340282366920938463463374607431768211456"
        .parse::<Integer>()
        .unwrap();
    let b = Integer::from(3);
    let good = integer_extended_gcd(&ctx, &a, &b).unwrap();
    assert_eq!(good.gcd, Integer::one());
    let mut bad = good.clone();
    bad.v = &bad.v + &Integer::one();
    assert!(verify_integer_bezout(&ctx, &a, &b, &bad).is_err());
    bad = good;
    bad.divisions[0].quotient = Integer::zero();
    assert!(verify_integer_bezout(&ctx, &a, &b, &bad).is_err());
}
