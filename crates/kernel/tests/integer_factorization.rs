use mathema::Integer;
use mathematishia_kernel::{
    EvaluationContext, IntegerFactorizationError, IntegerPrimePower, ResourceLimits,
    factor_integer, verify_integer_factorization,
};

#[test]
fn signed_complete_factorizations() {
    let ctx = EvaluationContext::default();
    type Case = (i64, i8, &'static [(u64, u32)]);
    let cases: &[Case] = &[
        (-360, -1, &[(2, 3), (3, 2), (5, 1)]),
        (1, 1, &[]),
        (-1, -1, &[]),
        (49, 1, &[(7, 2)]),
        (561, 1, &[(3, 1), (11, 1), (17, 1)]),
        (10403, 1, &[(101, 1), (103, 1)]),
        (999983, 1, &[(999983, 1)]),
        (1_000_000_000_000, 1, &[(2, 12), (5, 12)]),
    ];
    for (n, sign, expected) in cases {
        let n = Integer::from(*n);
        let result = factor_integer(&ctx, &n).unwrap();
        assert!(result.is_complete());
        assert_eq!(result.sign, *sign);
        let actual: Vec<_> = result
            .factors
            .iter()
            .map(|p| (p.prime.clone(), p.exponent))
            .collect();
        let keys: Vec<_> = expected
            .iter()
            .map(|(p, e)| (Integer::from(*p), *e))
            .collect();
        assert_eq!(actual, keys);
        verify_integer_factorization(&ctx, &n, &result).unwrap();
    }
}

#[test]
fn rejects_invalid_factor_certificates() {
    let ctx = EvaluationContext::default();
    let n = Integer::from(49);
    let good = factor_integer(&ctx, &n).unwrap();
    let mut bad = good.clone();
    bad.factors = vec![IntegerPrimePower {
        prime: n.clone(),
        exponent: 1,
    }];
    assert!(verify_integer_factorization(&ctx, &n, &bad).is_err());
    bad = good.clone();
    bad.factors[0].exponent = 1;
    bad.unresolved_cofactor = Some(Integer::from(7));
    assert!(verify_integer_factorization(&ctx, &n, &bad).is_err());
    bad = good.clone();
    bad.factors.push(good.factors[0].clone());
    assert!(verify_integer_factorization(&ctx, &n, &bad).is_err());
    bad = good;
    bad.sign = -1;
    assert!(verify_integer_factorization(&ctx, &n, &bad).is_err());
}

#[test]
fn budget_returns_checked_partial_or_refuses() {
    let n = Integer::from(2 * 999983);
    let ctx = EvaluationContext::new(ResourceLimits {
        max_work_units: 20,
        ..ResourceLimits::default()
    });
    let result = factor_integer(&ctx, &n).unwrap();
    assert!(!result.is_complete());
    assert_eq!(result.factors[0].prime, Integer::from(2));
    assert_eq!(result.unresolved_cofactor, Some(Integer::from(999983)));
    verify_integer_factorization(&ctx, &n, &result).unwrap();
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 0,
        ..ResourceLimits::default()
    });
    assert!(factor_integer(&tiny, &n).is_err());
    assert_eq!(
        factor_integer(&ctx, &Integer::zero()),
        Err(IntegerFactorizationError::ZeroInput)
    );
    assert_eq!(
        factor_integer(&ctx, &Integer::from(1_000_000_000_001_u64)),
        Err(IntegerFactorizationError::UnsupportedMagnitude)
    );
}
