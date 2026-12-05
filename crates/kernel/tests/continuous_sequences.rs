use mathema::{Integer, Rational};
use mathematishia_kernel::{
    EvaluationContext, EvaluationError, ExactSequence, MAX_SEQUENCE_TERMS, ResourceLimitKind,
    ResourceLimits, SequenceError, SequenceParameter, SequencePrefix,
};

fn integer(value: i32) -> Rational {
    Rational::from(Integer::from(value))
}

fn fraction(numerator: i32, denominator: i32) -> Rational {
    Rational::new(Integer::from(numerator), Integer::from(denominator)).unwrap()
}

#[test]
fn arithmetic_prefix_matches_independently_keyed_terms_and_sums() {
    let ctx = EvaluationContext::default();
    let sequence = ExactSequence::Arithmetic {
        first: integer(3),
        difference: integer(2),
    };
    // 3, 5, ..., 21. Pairing opposite terms gives five pairs of 24.
    let expected = SequencePrefix {
        last_term: Some(integer(21)),
        sum: integer(120),
    };
    assert_eq!(sequence.prefix(&ctx, 10).unwrap(), expected);
    assert_eq!(sequence.verify_prefix(&ctx, 10, &expected), Ok(()));

    let decreasing = ExactSequence::Arithmetic {
        first: fraction(3, 2),
        difference: fraction(-1, 2),
    };
    // 3/2 + 1 + 1/2 + 0 - 1/2 = 5/2.
    assert_eq!(
        decreasing.prefix(&ctx, 5).unwrap(),
        SequencePrefix {
            last_term: Some(fraction(-1, 2)),
            sum: fraction(5, 2),
        }
    );
}

#[test]
fn geometric_prefix_handles_rational_signs_and_degenerate_ratios() {
    let ctx = EvaluationContext::default();
    for (first, ratio, terms, last, sum) in [
        // 2 + 6 + 18 + 54 + 162 = 242.
        (integer(2), integer(3), 5, integer(162), integer(242)),
        // 8 - 4 + 2 - 1 + 1/2 = 11/2.
        (
            integer(8),
            fraction(-1, 2),
            5,
            fraction(1, 2),
            fraction(11, 2),
        ),
        (integer(7), integer(0), 1, integer(7), integer(7)),
        (integer(7), integer(0), 5, integer(0), integer(7)),
        (
            fraction(1, 3),
            integer(1),
            4,
            fraction(1, 3),
            fraction(4, 3),
        ),
        (integer(0), integer(-3), 4, integer(0), integer(0)),
    ] {
        let sequence = ExactSequence::Geometric { first, ratio };
        let expected = SequencePrefix {
            last_term: Some(last),
            sum,
        };
        assert_eq!(sequence.prefix(&ctx, terms).unwrap(), expected);
        assert_eq!(sequence.verify_prefix(&ctx, terms, &expected), Ok(()));
    }
}

#[test]
fn verifier_rejects_changed_term_sum_count_and_source() {
    let ctx = EvaluationContext::default();
    let sequence = ExactSequence::Geometric {
        first: integer(3),
        ratio: integer(-1),
    };
    let expected = SequencePrefix {
        last_term: Some(integer(-3)),
        sum: integer(0),
    };
    let wrong_source = ExactSequence::Geometric {
        first: integer(3),
        ratio: integer(1),
    };
    assert_eq!(
        wrong_source.verify_prefix(&ctx, 4, &expected),
        Err(SequenceError::InvalidEvidence)
    );
    assert_eq!(
        sequence.verify_prefix(&ctx, 3, &expected),
        Err(SequenceError::InvalidEvidence)
    );
    for forged in [
        SequencePrefix {
            last_term: None,
            sum: integer(0),
        },
        SequencePrefix {
            last_term: Some(integer(3)),
            sum: integer(0),
        },
        SequencePrefix {
            last_term: Some(integer(-3)),
            sum: integer(1),
        },
    ] {
        assert_eq!(
            sequence.verify_prefix(&ctx, 4, &forged),
            Err(SequenceError::InvalidEvidence)
        );
    }
}

#[test]
fn empty_prefix_and_limits_are_explicit() {
    let ctx = EvaluationContext::default();
    let sequence = ExactSequence::Geometric {
        first: integer(1),
        ratio: integer(1),
    };
    let empty = SequencePrefix {
        last_term: None,
        sum: integer(0),
    };
    assert_eq!(sequence.prefix(&ctx, 0).unwrap(), empty);
    assert_eq!(sequence.verify_prefix(&ctx, 0, &empty), Ok(()));
    assert_eq!(
        sequence.prefix(&ctx, MAX_SEQUENCE_TERMS).unwrap().sum,
        Rational::from(Integer::from(MAX_SEQUENCE_TERMS))
    );
    assert_eq!(
        sequence.prefix(&ctx, usize::MAX),
        Err(SequenceError::TermLimit)
    );
    assert_eq!(
        sequence.verify_prefix(&ctx, MAX_SEQUENCE_TERMS + 1, &empty),
        Err(SequenceError::TermLimit)
    );

    let limited = EvaluationContext::new(ResourceLimits {
        max_work_units: 0,
        ..ResourceLimits::default()
    });
    assert_eq!(
        sequence.prefix(&limited, 1),
        Err(SequenceError::Evaluation(EvaluationError::Limit(
            ResourceLimitKind::WorkUnits
        )))
    );

    let limited = EvaluationContext::new(ResourceLimits {
        max_scalar_bits: 2,
        ..ResourceLimits::default()
    });
    let large_input = ExactSequence::Geometric {
        first: integer(1),
        ratio: integer(4),
    };
    assert_eq!(
        large_input.prefix(&limited, 0),
        Err(SequenceError::Evaluation(EvaluationError::Limit(
            ResourceLimitKind::ScalarBits
        )))
    );
    assert_eq!(
        sequence.prefix(&limited, 4),
        Err(SequenceError::Evaluation(EvaluationError::Limit(
            ResourceLimitKind::ScalarBits
        )))
    );
}

#[test]
fn inverse_parameters_distinguish_unique_free_and_inconsistent_cases() {
    let ctx = EvaluationContext::default();
    // 3 + (10 - 1) * 2 = 21.
    assert_eq!(
        ExactSequence::recover_difference(&ctx, &integer(3), 10, &integer(21)),
        Ok(SequenceParameter::Unique(integer(2)))
    );
    assert_eq!(
        ExactSequence::recover_difference(&ctx, &integer(3), 1, &integer(3)),
        Ok(SequenceParameter::AnyRational)
    );
    assert_eq!(
        ExactSequence::recover_difference(&ctx, &integer(3), 1, &integer(4)),
        Ok(SequenceParameter::NoSolution)
    );
    assert_eq!(
        ExactSequence::recover_difference(&ctx, &integer(3), 0, &integer(3)),
        Err(SequenceError::ZeroIndex)
    );
    assert_eq!(
        ExactSequence::recover_difference(&ctx, &integer(3), 129, &integer(3)),
        Err(SequenceError::TermLimit)
    );
    assert_eq!(
        ExactSequence::recover_ratio(&ctx, &integer(8), &integer(-4)),
        Ok(SequenceParameter::Unique(fraction(-1, 2)))
    );
    assert_eq!(
        ExactSequence::recover_ratio(&ctx, &integer(0), &integer(0)),
        Ok(SequenceParameter::AnyRational)
    );
    assert_eq!(
        ExactSequence::recover_ratio(&ctx, &integer(0), &integer(1)),
        Ok(SequenceParameter::NoSolution)
    );
}
