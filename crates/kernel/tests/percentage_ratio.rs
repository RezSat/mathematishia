use mathema::{Integer, Rational};
use mathematishia_kernel::{
    ElementaryError, ElementaryOperation, ElementaryResult, EvaluationContext, ResourceLimits,
    evaluate_elementary, verify_elementary,
};

fn q(n: i32, d: i32) -> Rational {
    Rational::new(Integer::from(n), Integer::from(d)).unwrap()
}

fn n(v: i32) -> Rational {
    q(v, 1)
}

#[test]
fn percentage_conventions_and_degenerate_reverse() {
    use ElementaryOperation::*;
    use ElementaryResult::*;
    let ctx = EvaluationContext::default();
    for (operation, expected) in [
        (
            PercentOf {
                percent: n(15),
                base: n(80),
            },
            Value(n(12)),
        ),
        (
            PercentChange {
                old: n(80),
                new: n(100),
            },
            Value(n(25)),
        ),
        (
            PercentChange {
                old: n(0),
                new: n(5),
            },
            Undefined,
        ),
        (
            ApplyChange {
                base: n(100),
                percent: n(-20),
            },
            Value(n(80)),
        ),
        (
            ReverseChange {
                changed: n(80),
                percent: n(-20),
            },
            Unique(n(100)),
        ),
        (
            ReverseChange {
                changed: n(0),
                percent: n(-100),
            },
            AllRationals,
        ),
        (
            ReverseChange {
                changed: n(5),
                percent: n(-100),
            },
            Empty,
        ),
        (
            PercentPointDifference {
                from: n(20),
                to: n(25),
            },
            Value(n(5)),
        ),
        (
            PercentOf {
                percent: q(1, 2),
                base: q(3, 7),
            },
            Value(q(3, 1400)),
        ),
    ] {
        let actual = evaluate_elementary(&ctx, &operation).unwrap();
        assert_eq!(actual, expected);
        verify_elementary(&ctx, &operation, &actual).unwrap();
    }
    assert_eq!(
        evaluate_elementary(
            &ctx,
            &PercentChange {
                old: n(-1),
                new: n(2)
            }
        ),
        Err(ElementaryError::UnsupportedNegativeBase)
    );
}

#[test]
fn ratios_and_quotient_proportions() {
    let ctx = EvaluationContext::default();
    for (a, b, first, second) in [
        (q(1, 2), q(3, 4), 2, 3),
        (n(-2), n(-4), 1, 2),
        (n(2), n(0), 1, 0),
        (n(0), n(-4), 0, 1),
        (n(2), n(-3), -2, 3),
    ] {
        let operation = ElementaryOperation::Ratio {
            first: a,
            second: b,
        };
        let actual = evaluate_elementary(&ctx, &operation).unwrap();
        assert_eq!(
            actual,
            ElementaryResult::Ratio {
                first: Integer::from(first),
                second: Integer::from(second)
            }
        );
        verify_elementary(&ctx, &operation, &actual).unwrap();
    }
    use ElementaryResult::*;
    for (entries, expected) in [
        ([Some(n(2)), Some(n(3)), None, Some(n(9))], Unique(n(6))),
        ([Some(n(0)), Some(n(3)), None, Some(n(9))], Unique(n(0))),
        (
            [Some(n(0)), None, Some(n(0)), Some(n(2))],
            AllNonzeroRationals,
        ),
        ([Some(n(1)), None, Some(n(0)), Some(n(2))], Empty),
        ([Some(n(0)), None, Some(n(1)), Some(n(2))], Empty),
        ([None, Some(n(3)), Some(n(2)), Some(n(9))], Unique(q(2, 3))),
    ] {
        let operation = ElementaryOperation::Proportion(entries);
        assert_eq!(evaluate_elementary(&ctx, &operation).unwrap(), expected);
        verify_elementary(&ctx, &operation, &expected).unwrap();
    }
}

#[test]
fn invalid_and_forged_claims() {
    let ctx = EvaluationContext::default();
    let operation = ElementaryOperation::Ratio {
        first: n(2),
        second: n(3),
    };
    let bad = ElementaryResult::Ratio {
        first: Integer::from(4),
        second: Integer::from(6),
    };
    assert!(verify_elementary(&ctx, &operation, &bad).is_err());
    let operation = ElementaryOperation::Proportion([Some(n(0)), None, Some(n(0)), Some(n(2))]);
    assert!(verify_elementary(&ctx, &operation, &ElementaryResult::AllRationals).is_err());
    let invalid = ElementaryOperation::Proportion([Some(n(1)), Some(n(0)), None, Some(n(2))]);
    assert_eq!(
        evaluate_elementary(&ctx, &invalid),
        Err(ElementaryError::InvalidInput)
    );
    let invalid = ElementaryOperation::Ratio {
        first: n(0),
        second: n(0),
    };
    assert_eq!(
        evaluate_elementary(&ctx, &invalid),
        Err(ElementaryError::InvalidInput)
    );
    let tiny = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    assert!(evaluate_elementary(&tiny, &operation).is_err());
}
