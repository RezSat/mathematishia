use mathema::{Integer, Rational};
use mathematishia_kernel::{
    EvaluationContext, RadixDigits, RadixError, ResourceLimits, expand_radix, parse_radix,
    verify_radix_expansion, verify_radix_value,
};

fn q(n: i64, d: i64) -> Rational {
    Rational::new(Integer::from(n), Integer::from(d)).unwrap()
}

fn digits(
    radix: u8,
    negative: bool,
    integer: &str,
    prefix: &str,
    repeat: Option<&str>,
) -> RadixDigits {
    RadixDigits {
        radix,
        negative,
        integer: integer.to_owned(),
        prefix: prefix.to_owned(),
        repeat: repeat.map(str::to_owned),
    }
}

#[test]
fn exact_repeating_and_finite_input() {
    let ctx = EvaluationContext::default();
    for (input, expected) in [
        (digits(10, false, "0", "", Some("3")), q(1, 3)),
        (digits(10, false, "0", "1", Some("6")), q(1, 6)),
        (digits(10, false, "12", "34", Some("56")), q(61111, 4950)),
        (digits(10, false, "0", "", Some("9")), q(1, 1)),
        (digits(2, false, "0", "", Some("01")), q(1, 3)),
        (digits(16, false, "a", "f", None), q(175, 16)),
        (digits(10, true, "0", "", Some("142857")), q(-1, 7)),
    ] {
        assert_eq!(parse_radix(&ctx, &input).unwrap(), expected);
        verify_radix_value(&ctx, &input, &expected).unwrap();
    }
}

#[test]
fn canonical_expansions_and_round_trip() {
    let ctx = EvaluationContext::default();
    for (value, expected) in [
        (q(1, 8), digits(10, false, "0", "125", None)),
        (q(1, 6), digits(10, false, "0", "1", Some("6"))),
        (q(-1, 3), digits(2, true, "0", "", Some("01"))),
        (q(175, 16), digits(16, false, "A", "F", None)),
        (q(0, 1), digits(36, false, "0", "", None)),
        (q(1, 11), digits(10, false, "0", "", Some("09"))),
    ] {
        let result = expand_radix(&ctx, &value, expected.radix).unwrap();
        assert_eq!(result.digits, expected);
        verify_radix_expansion(&ctx, &value, &result).unwrap();
        assert_eq!(parse_radix(&ctx, &result.digits).unwrap(), value);
    }
}

#[test]
fn rejects_malformed_digits_forged_cycles_and_limits() {
    let ctx = EvaluationContext::default();
    for input in [
        digits(1, false, "0", "", None),
        digits(2, false, "2", "", None),
        digits(10, false, "", "", None),
        digits(10, false, "0", "", Some("")),
        digits(10, false, " 0", "", None),
    ] {
        assert_eq!(parse_radix(&ctx, &input), Err(RadixError::InvalidDigits));
    }
    let value = q(1, 6);
    let good = expand_radix(&ctx, &value, 10).unwrap();
    let mut bad = good.clone();
    bad.fractional_divisions[0].remainder = Integer::zero();
    assert!(verify_radix_expansion(&ctx, &value, &bad).is_err());
    bad = good;
    bad.digits.prefix.clear();
    bad.digits.repeat = Some("16".to_owned());
    assert!(verify_radix_expansion(&ctx, &value, &bad).is_err());
    assert!(verify_radix_value(&ctx, &digits(10, false, "0", "", Some("3")), &q(1, 4)).is_err());
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 2,
        ..ResourceLimits::default()
    });
    assert!(expand_radix(&tiny, &value, 10).is_err());
    assert_eq!(
        expand_radix(&ctx, &q(1, 983), 10),
        Err(RadixError::DigitLimit)
    );
}
