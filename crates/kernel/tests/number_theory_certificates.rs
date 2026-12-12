use mathema::Integer;
use mathematishia_kernel::{
    EvaluationContext, PrimeCertificate, PrimeOutcome, ResourceLimits, arithmetic_functions,
    classify_prime, prime_sieve, search_integer_factors, verify_arithmetic_functions,
    verify_prime_outcome, verify_prime_sieve, verify_search_factorization,
};

#[test]
fn prime_proofs_and_composites() {
    let ctx = EvaluationContext::default();
    for p in [2, 3, 7, 101, 257] {
        let n = Integer::from(p);
        let result = classify_prime(&ctx, &n).unwrap();
        assert!(matches!(&result, PrimeOutcome::Prime(_)));
        verify_prime_outcome(&ctx, &n, &result).unwrap();
    }
    for c in [4, 15, 561, 8051] {
        let n = Integer::from(c);
        let result = classify_prime(&ctx, &n).unwrap();
        assert!(matches!(&result, PrimeOutcome::Composite { .. }));
        verify_prime_outcome(&ctx, &n, &result).unwrap();
    }
    let n = Integer::from(7);
    let PrimeOutcome::Prime(mut cert) = classify_prime(&ctx, &n).unwrap() else {
        panic!("prime");
    };
    if let PrimeCertificate::Lucas { factors, .. } = &mut cert {
        factors.pop();
    }
    assert!(verify_prime_outcome(&ctx, &n, &PrimeOutcome::Prime(cert)).is_err());
    assert!(
        verify_prime_outcome(
            &ctx,
            &n,
            &PrimeOutcome::Composite {
                divisor: Integer::from(3)
            }
        )
        .is_err()
    );
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    assert!(classify_prime(&tiny, &n).is_err());
    assert!(classify_prime(&ctx, &Integer::one()).is_err());
}

#[test]
fn factorization_and_mutation() {
    let ctx = EvaluationContext::default();
    for (n, keys) in [
        (91, vec![(7, 1), (13, 1)]),
        (8051, vec![(83, 1), (97, 1)]),
        (1_065_023, vec![(1031, 1), (1033, 1)]),
        (101, vec![(101, 1)]),
        (1, vec![]),
        (27, vec![(3, 3)]),
    ] {
        let n = Integer::from(n);
        let result = search_integer_factors(&ctx, &n).unwrap();
        assert!(result.is_complete());
        let expected: Vec<_> = keys.iter().map(|&(p, e)| (Integer::from(p), e)).collect();
        let actual: Vec<_> = result
            .factors
            .iter()
            .map(|p| (p.prime.value(), p.exponent))
            .collect();
        assert_eq!(actual, expected);
        verify_search_factorization(&ctx, &n, &result).unwrap();
        if !result.factors.is_empty() {
            let mut bad = result;
            bad.factors.pop();
            assert!(verify_search_factorization(&ctx, &n, &bad).is_err());
        }
    }
}

#[test]
fn multiplicative_functions_and_sieve() {
    let ctx = EvaluationContext::default();
    let n = Integer::from(12);
    let factors = search_integer_factors(&ctx, &n).unwrap();
    let result = arithmetic_functions(&ctx, &n, 1, &factors).unwrap();
    assert_eq!(result.divisor_count, Integer::from(6));
    assert_eq!(result.divisor_sum, Integer::from(28));
    assert_eq!(result.totient, Integer::from(4));
    assert_eq!(result.mobius, 0);
    assert_eq!(result.divisors, [1, 2, 3, 4, 6, 12].map(Integer::from));
    verify_arithmetic_functions(&ctx, &n, 1, &factors, &result).unwrap();
    let mut bad = result;
    bad.divisors.pop();
    assert!(verify_arithmetic_functions(&ctx, &n, 1, &factors, &bad).is_err());
    let n = Integer::from(30);
    let f = search_integer_factors(&ctx, &n).unwrap();
    let r = arithmetic_functions(&ctx, &n, 0, &f).unwrap();
    assert_eq!(r.mobius, -1);
    assert_eq!(r.totient, Integer::from(8));
    assert_eq!(r.divisor_count, r.divisor_sum);
    assert_eq!(prime_sieve(&ctx, 10).unwrap(), vec![2, 3, 5, 7]);
    verify_prime_sieve(&ctx, 10, &[2, 3, 5, 7]).unwrap();
    assert!(verify_prime_sieve(&ctx, 10, &[2, 3, 7]).is_err());
}

#[test]
fn unit_and_partial_factorization() {
    let ctx = EvaluationContext::default();
    let unit = Integer::one();
    let factors = search_integer_factors(&ctx, &unit).unwrap();
    let result = arithmetic_functions(&ctx, &unit, 8, &factors).unwrap();
    assert_eq!(result.divisor_count, unit);
    assert_eq!(result.divisor_sum, unit);
    assert_eq!(result.totient, unit);
    assert_eq!(result.mobius, 1);
    assert_eq!(result.divisors, vec![unit.clone()]);
    let n = Integer::from(12);
    let factors = search_integer_factors(&ctx, &n).unwrap();
    let result = arithmetic_functions(&ctx, &n, 8, &factors).unwrap();
    assert_eq!(result.divisor_sum, Integer::from(431_733_666));
    let partial = mathematishia_kernel::SearchFactorization {
        factors: Vec::new(),
        unresolved_cofactor: Some(n.clone()),
    };
    verify_search_factorization(&ctx, &n, &partial).unwrap();
    assert!(arithmetic_functions(&ctx, &n, 1, &partial).is_err());
    assert_eq!(prime_sieve(&ctx, 0).unwrap(), Vec::<u32>::new());
    assert_eq!(prime_sieve(&ctx, 1).unwrap(), Vec::<u32>::new());
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 0,
        ..ResourceLimits::default()
    });
    assert!(search_integer_factors(&tiny, &unit).is_err());
}
