use mathema::Integer;
use mathematishia_kernel::{
    EvaluationContext, IntegerCongruenceError, ResourceLimits, integer_modular_inverse,
    integer_modular_power, verify_integer_modular_inverse, verify_integer_modular_power,
};

#[test]
fn inverse_units_and_nonunits() {
    let ctx = EvaluationContext::default();
    for (a, m, expected) in [(3, 11, Some(4)), (-3, 11, Some(7)), (6, 9, None)] {
        let (a, m) = (Integer::from(a), Integer::from(m));
        let result = integer_modular_inverse(&ctx, &a, &m).unwrap();
        assert_eq!(result.inverse, expected.map(Integer::from));
        verify_integer_modular_inverse(&ctx, &a, &m, &result).unwrap();
        let mut bad = result;
        bad.inverse = Some(Integer::zero());
        assert!(verify_integer_modular_inverse(&ctx, &a, &m, &bad).is_err());
    }
    assert_eq!(
        integer_modular_inverse(&ctx, &Integer::one(), &Integer::one()),
        Err(IntegerCongruenceError::InvalidModulus)
    );
}

#[test]
fn signed_powers() {
    let ctx = EvaluationContext::default();
    for (a, e, m, expected) in [
        (2, 10, 17, Some(4)),
        (3, -2, 11, Some(5)),
        (-2, 3, 5, Some(2)),
        (0, 0, 7, Some(1)),
        (0, -1, 7, None),
        (6, -3, 9, None),
        (7, 4, 13, Some(9)),
    ] {
        let (a, e, m) = (Integer::from(a), Integer::from(e), Integer::from(m));
        let result = integer_modular_power(&ctx, &a, &e, &m).unwrap();
        assert_eq!(result.value, expected.map(Integer::from));
        verify_integer_modular_power(&ctx, &a, &e, &m, &result).unwrap();
        let shifted = &a + &m;
        assert_eq!(
            integer_modular_power(&ctx, &shifted, &e, &m).unwrap().value,
            result.value
        );
    }
}

#[test]
fn rejects_mutated_exponent_and_residue() {
    let ctx = EvaluationContext::default();
    let (a, e, m) = (Integer::from(3), Integer::from(-5), Integer::from(11));
    let good = integer_modular_power(&ctx, &a, &e, &m).unwrap();
    let mut bad = good.clone();
    bad.steps[0].exponent_division.remainder = Integer::zero();
    assert!(verify_integer_modular_power(&ctx, &a, &e, &m, &bad).is_err());
    bad = good.clone();
    bad.steps[0].multiply = None;
    assert!(verify_integer_modular_power(&ctx, &a, &e, &m, &bad).is_err());
    bad = good.clone();
    bad.value = None;
    assert!(verify_integer_modular_power(&ctx, &a, &e, &m, &bad).is_err());
    assert!(verify_integer_modular_power(&ctx, &a, &e, &Integer::from(13), &good).is_err());
    let ctx = EvaluationContext::new(ResourceLimits {
        max_work_units: 5,
        ..ResourceLimits::default()
    });
    assert!(integer_modular_power(&ctx, &a, &e, &m).is_err());
}
