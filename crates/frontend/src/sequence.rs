//! Shared CLI and Python adapter for checked rational sequences.

use mathematishia_kernel::{
    EvaluationContext, ExactSequence, MAX_SEQUENCE_TERMS, ProblemError, SequenceError,
    SequenceParameter,
};

use crate::problem::{RequestError, scalar};

fn sequence_error(error: SequenceError) -> RequestError {
    match error {
        SequenceError::TermLimit => RequestError::Unsupported("sequence term limit is 128"),
        SequenceError::ZeroIndex => RequestError::Invalid("sequence term indices start at one"),
        SequenceError::Evaluation(error) => RequestError::Evaluation(error),
        SequenceError::InvalidEvidence => RequestError::Problem(ProblemError::InvalidEvidence),
    }
}

fn term_count(input: &str) -> Result<usize, RequestError> {
    let input = input.trim();
    let digits = input.strip_prefix('+').unwrap_or(input);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(RequestError::Invalid(
            "expected a nonnegative integer term count",
        ));
    }
    digits
        .trim_start_matches('0')
        .bytes()
        .try_fold(0usize, |count, digit| {
            let count = count * 10 + usize::from(digit - b'0');
            if count > MAX_SEQUENCE_TERMS {
                Err(sequence_error(SequenceError::TermLimit))
            } else {
                Ok(count)
            }
        })
}

/// Evaluates sequence commands with exact rational inputs and versioned output.
pub fn evaluate_json(context: &EvaluationContext, args: &[&str]) -> Result<String, RequestError> {
    match args {
        [kind @ ("arithmetic" | "geometric"), first, parameter, terms] => {
            let terms = term_count(terms)?;
            let first = scalar(context, first)?;
            let parameter = scalar(context, parameter)?;
            let sequence = if *kind == "arithmetic" {
                ExactSequence::Arithmetic {
                    first,
                    difference: parameter,
                }
            } else {
                ExactSequence::Geometric {
                    first,
                    ratio: parameter,
                }
            };
            let result = sequence.prefix(context, terms).map_err(sequence_error)?;
            let last = result
                .last_term
                .map_or_else(|| "null".to_owned(), |value| format!("\"{value}\""));
            Ok(format!(
                "{{\"schema_version\":1,\"kind\":\"{kind}\",\"terms\":{terms},\"last_term\":{last},\"sum\":\"{}\"}}",
                result.sum
            ))
        }
        ["difference", first, index, observed] => {
            let result = ExactSequence::recover_difference(
                context,
                &scalar(context, first)?,
                term_count(index)?,
                &scalar(context, observed)?,
            )
            .map_err(sequence_error)?;
            Ok(parameter_json("difference", &result))
        }
        ["ratio", first, second] => {
            let result = ExactSequence::recover_ratio(
                context,
                &scalar(context, first)?,
                &scalar(context, second)?,
            )
            .map_err(sequence_error)?;
            Ok(parameter_json("ratio", &result))
        }
        _ => Err(RequestError::Invalid(
            "expected sequence arithmetic|geometric FIRST PARAMETER TERMS, difference FIRST INDEX TERM, or ratio FIRST SECOND",
        )),
    }
}

// Kind is selected from constants and rational Display emits only digits,
// a slash and an optional minus sign.
fn parameter_json(kind: &str, result: &SequenceParameter) -> String {
    let (status, value) = match result {
        SequenceParameter::Unique(value) => ("unique", format!("\"{value}\"")),
        SequenceParameter::AnyRational => ("any_rational", "null".to_owned()),
        SequenceParameter::NoSolution => ("no_solution", "null".to_owned()),
    };
    format!(
        "{{\"schema_version\":1,\"kind\":\"{kind}\",\"status\":\"{status}\",\"value\":{value}}}"
    )
}
