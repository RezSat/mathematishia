use mathema::{Integer, Rational};

use crate::EvaluationContext;
use crate::budget::WorkBudget;

/// An exact univariate polynomial over the rational numbers.
///
/// Coefficients are stored in ascending degree order: index i is the
/// coefficient of x^i. Trailing zeros are removed, and the zero polynomial
/// is represented by an empty vector. The indeterminate is implicit; this
/// type does not own a symbolic variable or parse expressions.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct RationalPolynomial {
    coefficients: Vec<Rational>,
}

impl RationalPolynomial {
    /// Constructs a polynomial, removing all trailing zero coefficients.
    pub fn new(mut coefficients: Vec<Rational>) -> Self {
        while coefficients
            .last()
            .is_some_and(|coefficient| coefficient.numerator().is_zero())
        {
            coefficients.pop();
        }
        Self { coefficients }
    }

    /// Returns the canonical zero polynomial.
    pub fn zero() -> Self {
        Self {
            coefficients: Vec::new(),
        }
    }

    /// Returns whether every coefficient is zero.
    pub fn is_zero(&self) -> bool {
        self.coefficients.is_empty()
    }

    /// Returns the polynomial's degree, or None for the zero polynomial.
    pub fn degree(&self) -> Option<usize> {
        self.coefficients.len().checked_sub(1)
    }

    /// Returns canonical coefficients in ascending degree order.
    pub fn coefficients(&self) -> &[Rational] {
        &self.coefficients
    }

    /// Adds two polynomials exactly.
    pub fn add(&self, other: &Self) -> Self {
        let zero = Rational::from(Integer::zero());
        let coefficients = (0..self.coefficients.len().max(other.coefficients.len()))
            .map(|index| {
                let left = self.coefficients.get(index).unwrap_or(&zero);
                let right = other.coefficients.get(index).unwrap_or(&zero);
                left + right
            })
            .collect();
        Self::new(coefficients)
    }

    /// Subtracts two polynomials exactly.
    pub fn subtract(&self, other: &Self) -> Self {
        let zero = Rational::from(Integer::zero());
        let coefficients = (0..self.coefficients.len().max(other.coefficients.len()))
            .map(|index| {
                let left = self.coefficients.get(index).unwrap_or(&zero);
                let right = other.coefficients.get(index).unwrap_or(&zero);
                left - right
            })
            .collect();
        Self::new(coefficients)
    }

    /// Multiplies polynomials by exact coefficient convolution.
    ///
    /// This straightforward quadratic algorithm is the baseline; it is not
    /// a claim of asymptotically optimal multiplication.
    pub fn multiply(&self, other: &Self) -> Self {
        if self.is_zero() || other.is_zero() {
            return Self::zero();
        }

        let mut coefficients = vec![
            Rational::from(Integer::zero());
            self.coefficients.len() + other.coefficients.len() - 1
        ];

        for (i, left) in self.coefficients.iter().enumerate() {
            for (j, right) in other.coefficients.iter().enumerate() {
                let product = left * right;
                coefficients[i + j] = &coefficients[i + j] + &product;
            }
        }
        Self::new(coefficients)
    }

    /// Returns the exact formal derivative with respect to the implicit variable.
    ///
    /// For p(x) = sum(a_i * x^i), the coefficient of x^(i-1) is i*a_i.
    /// Constants and the zero polynomial differentiate to canonical zero.
    /// No floating-point approximation or symbolic rewrite engine is used.
    pub fn differentiate(&self) -> Self {
        Self::new(
            self.coefficients
                .iter()
                .enumerate()
                .skip(1)
                .map(|(power, coefficient)| coefficient * &Rational::from(Integer::from(power)))
                .collect(),
        )
    }

    /// Evaluates exactly with Horner's method.
    pub fn evaluate(&self, at: &Rational) -> Rational {
        self.coefficients
            .iter()
            .rev()
            .fold(Rational::from(Integer::zero()), |value, coefficient| {
                &(&value * at) + coefficient
            })
    }
}

/// Maximum number of terms in an exact sequence prefix.
pub const MAX_SEQUENCE_TERMS: usize = 128;

/// An arithmetic or geometric sequence over the rationals, indexed from one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ExactSequence {
    Arithmetic {
        first: Rational,
        difference: Rational,
    },
    Geometric {
        first: Rational,
        ratio: Rational,
    },
}

/// Exact claims about a finite prefix. The empty prefix has no last term and
/// has sum zero. Use [`ExactSequence::verify_prefix`] to validate external claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SequencePrefix {
    pub last_term: Option<Rational>,
    pub sum: Rational,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SequenceError {
    TermLimit,
    ZeroIndex,
    Evaluation(crate::EvaluationError),
    InvalidEvidence,
}

impl std::fmt::Display for SequenceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TermLimit => write!(f, "sequence prefix exceeds {MAX_SEQUENCE_TERMS} terms"),
            Self::ZeroIndex => f.write_str("sequence term indices start at one"),
            Self::Evaluation(error) => write!(f, "{error}"),
            Self::InvalidEvidence => f.write_str("sequence prefix claims do not match the input"),
        }
    }
}
impl std::error::Error for SequenceError {}
impl From<crate::EvaluationError> for SequenceError {
    fn from(error: crate::EvaluationError) -> Self {
        Self::Evaluation(error)
    }
}

/// Complete rational solution set for one missing sequence parameter.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SequenceParameter {
    Unique(Rational),
    AnyRational,
    NoSolution,
}

impl ExactSequence {
    /// Infers the arithmetic difference from the first and nth terms.
    pub fn recover_difference(
        ctx: &EvaluationContext,
        first: &Rational,
        index: usize,
        observed: &Rational,
    ) -> Result<SequenceParameter, SequenceError> {
        if index > MAX_SEQUENCE_TERMS {
            return Err(SequenceError::TermLimit);
        }
        let offset = index.checked_sub(1).ok_or(SequenceError::ZeroIndex)?;
        ctx.check_rational(first)?;
        ctx.check_rational(observed)?;
        let mut work = WorkBudget::new(ctx.limits());
        let delta = work.subtract_scalar(observed, first)?;
        let coefficient = Rational::from(Integer::from(offset));
        solve_parameter(ctx, &mut work, &coefficient, &delta)
    }

    /// Infers the geometric ratio from its first two terms.
    pub fn recover_ratio(
        ctx: &EvaluationContext,
        first: &Rational,
        second: &Rational,
    ) -> Result<SequenceParameter, SequenceError> {
        ctx.check_rational(first)?;
        ctx.check_rational(second)?;
        solve_parameter(ctx, &mut WorkBudget::new(ctx.limits()), first, second)
    }

    fn check_input(&self, ctx: &EvaluationContext, terms: usize) -> Result<(), SequenceError> {
        if terms > MAX_SEQUENCE_TERMS {
            return Err(SequenceError::TermLimit);
        }
        let (first, parameter) = match self {
            Self::Arithmetic { first, difference } => (first, difference),
            Self::Geometric { first, ratio } => (first, ratio),
        };
        ctx.check_rational(first)?;
        ctx.check_rational(parameter)?;
        Ok(())
    }

    /// Computes the one-based nth term and the sum of the first n terms.
    /// Advances the defining recurrence, then checks the result using exact
    /// closed-form identities within the same per-call arithmetic budget.
    pub fn prefix(
        &self,
        ctx: &EvaluationContext,
        terms: usize,
    ) -> Result<SequencePrefix, SequenceError> {
        self.check_input(ctx, terms)?;
        let mut work = WorkBudget::new(ctx.limits());
        let first = match self {
            Self::Arithmetic { first, .. } | Self::Geometric { first, .. } => first,
        };
        let mut prefix = SequencePrefix {
            last_term: None,
            sum: Rational::from(Integer::zero()),
        };
        for _ in 0..terms {
            let next = match (&prefix.last_term, self) {
                (None, _) => first.clone(),
                (Some(last), Self::Arithmetic { difference, .. }) => {
                    work.add_scalar(last, difference)?
                }
                (Some(last), Self::Geometric { ratio, .. }) => work.multiply_scalar(last, ratio)?,
            };
            prefix.sum = work.add_scalar(&prefix.sum, &next)?;
            prefix.last_term = Some(next);
        }
        self.check_claim(ctx, &mut work, terms, &prefix)?;
        Ok(prefix)
    }

    /// Independently checks both claims against the supplied sequence and
    /// prefix length. A correct last term alone cannot validate a forged sum.
    pub fn verify_prefix(
        &self,
        ctx: &EvaluationContext,
        terms: usize,
        claimed: &SequencePrefix,
    ) -> Result<(), SequenceError> {
        self.check_input(ctx, terms)?;
        self.check_claim(ctx, &mut WorkBudget::new(ctx.limits()), terms, claimed)
    }

    fn check_claim(
        &self,
        ctx: &EvaluationContext,
        work: &mut WorkBudget,
        terms: usize,
        claimed: &SequencePrefix,
    ) -> Result<(), SequenceError> {
        ctx.check_rational(&claimed.sum)?;
        if terms == 0 {
            return if claimed.last_term.is_none() && claimed.sum.numerator().is_zero() {
                Ok(())
            } else {
                Err(SequenceError::InvalidEvidence)
            };
        }

        let last = claimed
            .last_term
            .as_ref()
            .ok_or(SequenceError::InvalidEvidence)?;
        ctx.check_rational(last)?;
        let count = Rational::from(Integer::from(terms));
        let (expected_last, sum_matches) = match self {
            Self::Arithmetic { first, difference } => {
                let offset = Rational::from(Integer::from(terms - 1));
                let change = work.multiply_scalar(difference, &offset)?;
                let expected_last = work.add_scalar(first, &change)?;
                // Pair forward and reverse prefixes to get 2S = n(a₁ + aₙ).
                let endpoints = work.add_scalar(first, &expected_last)?;
                let paired_total = work.multiply_scalar(&count, &endpoints)?;
                let twice_sum = work.add_scalar(&claimed.sum, &claimed.sum)?;
                (expected_last, twice_sum == paired_total)
            }
            Self::Geometric { first, ratio } => {
                let one = Rational::from(Integer::one());
                let power = sequence_power(work, ratio, terms - 1)?;
                let expected_last = work.multiply_scalar(first, &power)?;
                let sum_matches = if ratio == &one {
                    claimed.sum == work.multiply_scalar(first, &count)?
                } else {
                    // Subtract the shifted prefix: (1-r)S = a₁ - r*aₙ.
                    let factor = work.subtract_scalar(&one, ratio)?;
                    let scaled_sum = work.multiply_scalar(&factor, &claimed.sum)?;
                    let next = work.multiply_scalar(ratio, &expected_last)?;
                    scaled_sum == work.subtract_scalar(first, &next)?
                };
                (expected_last, sum_matches)
            }
        };
        if last == &expected_last && sum_matches {
            Ok(())
        } else {
            Err(SequenceError::InvalidEvidence)
        }
    }
}

// A nonzero rational coefficient gives a unique parameter. Check the
// candidate by multiplication, independently of its construction by division.
fn solve_parameter(
    ctx: &EvaluationContext,
    work: &mut WorkBudget,
    coefficient: &Rational,
    target: &Rational,
) -> Result<SequenceParameter, SequenceError> {
    if coefficient.numerator().is_zero() {
        return Ok(if target.numerator().is_zero() {
            SequenceParameter::AnyRational
        } else {
            SequenceParameter::NoSolution
        });
    }
    let parameter = work.quotient(target, coefficient)?;
    ctx.check_rational(&parameter)?;
    if work.multiply_scalar(coefficient, &parameter)? != *target {
        return Err(SequenceError::InvalidEvidence);
    }
    Ok(SequenceParameter::Unique(parameter))
}

fn sequence_power(
    work: &mut WorkBudget,
    base: &Rational,
    mut exponent: usize,
) -> Result<Rational, crate::EvaluationError> {
    let mut result = Rational::from(Integer::one());
    let mut factor = base.clone();
    while exponent > 0 {
        if exponent & 1 != 0 {
            result = work.multiply_scalar(&result, &factor)?;
        }
        exponent >>= 1;
        if exponent > 0 {
            factor = work.multiply_scalar(&factor, &factor)?;
        }
    }
    Ok(result)
}
