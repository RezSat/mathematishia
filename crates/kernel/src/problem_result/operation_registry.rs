//! Additive typed operation registry. Requests are normalized mathematical
//! values, not evidence of an earlier raw expression or its definedness.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError, RationalPolynomial, bareiss, pell};
use mathema::{Integer, Rational, Symbol};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(usize)]
pub enum Operation {
    Evaluate,
    Reconstruct,
    Convolve,
    ModularSolve,
    Pell,
    PrimeSieve,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Descriptor {
    pub operation: Operation,
    pub id: &'static str,
    pub domain: &'static str,
    pub arguments: &'static str,
    pub result: &'static str,
    pub capability_status: &'static str,
}

pub const REGISTRY: &[Descriptor] = &[
    Descriptor {
        operation: Operation::Evaluate,
        id: "polynomial.evaluate_exact",
        domain: "Q",
        arguments: "polynomial:Poly,at:Q",
        result: "value:Q",
        capability_status: "bounded_candidate",
    },
    Descriptor {
        operation: Operation::Reconstruct,
        id: "integer.rational_reconstruct",
        domain: "Z",
        arguments: "modulus:Z,residue:Z,numerator_bound:Z,denominator_bound:Z",
        result: "value:Q-or-empty",
        capability_status: "bounded_candidate",
    },
    Descriptor {
        operation: Operation::Convolve,
        id: "polynomial.ntt_convolve",
        domain: "Z",
        arguments: "left:[Z],right:[Z]",
        result: "coefficients:[Z],lifting_modulus:Z-or-null",
        capability_status: "bounded_candidate",
    },
    Descriptor {
        operation: Operation::ModularSolve,
        id: "matrix.modular_solve",
        domain: "Q",
        arguments: "matrix:Mat,rhs:Vec",
        result: "solution:Vec-or-unresolved,modular_rank_summary",
        capability_status: "bounded_candidate",
    },
    Descriptor {
        operation: Operation::Pell,
        id: "number_theory.pell",
        domain: "Z",
        arguments: "D:Z,sign:plus|minus",
        result: "fundamental_solution_or_empty,period",
        capability_status: "bounded_candidate",
    },
    Descriptor {
        operation: Operation::PrimeSieve,
        id: "number_theory.prime_sieve",
        domain: "Z",
        arguments: "limit:N",
        result: "primes:[Z],sieve_summary",
        capability_status: "bounded_candidate",
    },
];

impl Operation {
    pub fn from_id(id: &str) -> Option<Self> {
        REGISTRY.iter().find(|r| r.id == id).map(|r| r.operation)
    }

    pub fn descriptor(self) -> &'static Descriptor {
        &REGISTRY[self as usize]
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Plus,
    Minus,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Request {
    Evaluate {
        variable: Symbol,
        polynomial: RationalPolynomial,
        at: Rational,
    },
    Reconstruct {
        modulus: u64,
        residue: u64,
        numerator_bound: u64,
        denominator_bound: u32,
    },
    Convolve {
        left: Vec<i16>,
        right: Vec<i16>,
    },
    ModularSolve {
        matrix: Vec<Vec<Rational>>,
        rhs: Vec<Rational>,
    },
    Pell {
        radicand: u32,
        sign: Sign,
    },
    PrimeSieve {
        limit: u32,
    },
}

impl Request {
    pub fn operation(&self) -> Operation {
        match self {
            Self::Evaluate { .. } => Operation::Evaluate,
            Self::Reconstruct { .. } => Operation::Reconstruct,
            Self::Convolve { .. } => Operation::Convolve,
            Self::ModularSolve { .. } => Operation::ModularSolve,
            Self::Pell { .. } => Operation::Pell,
            Self::PrimeSieve { .. } => Operation::PrimeSieve,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Exact,
    Empty,
    Partial,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    Invalid,
    Resource,
    Undefined,
    Unsupported,
    Verification,
}

impl From<EvaluationError> for Error {
    fn from(e: EvaluationError) -> Self {
        match e {
            EvaluationError::Limit(_) => Self::Resource,
            EvaluationError::DivisionByZero => Self::Undefined,
            _ => Self::Verification,
        }
    }
}

impl From<bareiss::Error> for Error {
    fn from(e: bareiss::Error) -> Self {
        match e {
            bareiss::Error::InvalidInput => Self::Invalid,
            bareiss::Error::UnsupportedSize => Self::Resource,
            bareiss::Error::InvalidCertificate => Self::Verification,
            bareiss::Error::Evaluation(e) => e.into(),
        }
    }
}

impl From<pell::Error> for Error {
    fn from(e: pell::Error) -> Self {
        match e {
            pell::Error::InvalidRadicand => Self::Invalid,
            pell::Error::UnsupportedSize => Self::Resource,
            pell::Error::InvalidCertificate => Self::Verification,
            pell::Error::Evaluation(e) => e.into(),
        }
    }
}

impl From<crate::ArithmeticFunctionError> for Error {
    fn from(e: crate::ArithmeticFunctionError) -> Self {
        match e {
            crate::ArithmeticFunctionError::InvalidInput => Self::Invalid,
            crate::ArithmeticFunctionError::Evaluation(e) => e.into(),
            crate::ArithmeticFunctionError::IncompleteFactorization => Self::Unsupported,
            _ => Self::Verification,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Payload {
    Evaluation(Rational),
    Reconstruction {
        value: Option<Rational>,
        modulus: u64,
        residue: u64,
        numerator_bound: u64,
        denominator_bound: u32,
    },
    Convolution(bareiss::modular::convolution::Product),
    ModularSolution(Option<bareiss::modular::Solution>),
    Pell {
        radicand: u32,
        sign: Sign,
        floor: u32,
        period: Vec<u32>,
        solution: Option<pell::Unit>,
    },
    PrimeSieve {
        limit: u32,
        primes: Vec<u32>,
    },
}

/// Only dispatch can construct a checked result. Certificate summaries are
/// not a mechanism to import caller-provided verified claims.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckedOperationResult {
    operation: Operation,
    payload: Payload,
}

impl CheckedOperationResult {
    pub fn operation(&self) -> Operation {
        self.operation
    }

    pub fn payload(&self) -> &Payload {
        &self.payload
    }

    pub fn status(&self) -> Status {
        match &self.payload {
            Payload::Reconstruction { value: None, .. } | Payload::Pell { solution: None, .. } => {
                Status::Empty
            }
            Payload::ModularSolution(None) => Status::Partial,
            _ => Status::Exact,
        }
    }
}

fn z(ctx: &EvaluationContext, x: impl Into<Integer>) -> Result<(), Error> {
    ctx.check_rational(&Rational::from(x.into()))?;
    Ok(())
}

fn valid_variable(name: &str) -> bool {
    if name.len() > 128 {
        return false;
    }
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_alphabetic() || c == '_')
        && chars.all(|c| c.is_alphanumeric() || c == '_')
}

fn evaluate(
    ctx: &EvaluationContext,
    polynomial: &RationalPolynomial,
    at: &Rational,
) -> Result<Rational, Error> {
    ctx.check_polynomial(polynomial)?;
    ctx.check_rational(at)?;
    let mut work = WorkBudget::new(ctx.limits());
    let answer = work.evaluate(polynomial, at)?;
    // Independent power-sum check, in the same cumulative budget.
    let mut power = Rational::from(Integer::one());
    let mut sum = Rational::from(Integer::zero());
    let coefficients = polynomial.coefficients();
    for (i, coefficient) in coefficients.iter().enumerate() {
        let term = work.multiply_scalar(coefficient, &power)?;
        sum = work.add_scalar(&sum, &term)?;
        if i + 1 < coefficients.len() {
            power = work.multiply_scalar(&power, at)?;
        }
    }
    if sum != answer {
        return Err(Error::Verification);
    }
    ctx.check_rational(&answer)?;
    Ok(answer)
}

pub fn dispatch(
    ctx: &EvaluationContext,
    request: Request,
) -> Result<CheckedOperationResult, Error> {
    let operation = request.operation();
    let payload = match request {
        Request::Evaluate {
            variable,
            polynomial,
            at,
        } => {
            if !valid_variable(variable.name()) {
                return Err(Error::Invalid);
            }
            Payload::Evaluation(evaluate(ctx, &polynomial, &at)?)
        }
        Request::Reconstruct {
            modulus,
            residue,
            numerator_bound,
            denominator_bound,
        } => {
            for x in [
                modulus,
                residue,
                numerator_bound,
                u64::from(denominator_bound),
            ] {
                z(ctx, x)?;
            }
            let value = bareiss::modular::reconstruct(
                ctx,
                modulus,
                residue,
                numerator_bound,
                denominator_bound,
            )?;
            Payload::Reconstruction {
                value,
                modulus,
                residue,
                numerator_bound,
                denominator_bound,
            }
        }
        Request::Convolve { left, right } => {
            if left.is_empty() || right.is_empty() {
                return Err(Error::Invalid);
            }
            if left.len().max(right.len()) > 32
                || left.len() + right.len() - 2 > ctx.limits().max_polynomial_degree
            {
                return Err(Error::Resource);
            }
            for x in left.iter().chain(&right) {
                z(ctx, *x)?;
            }
            let value = bareiss::modular::convolution::multiply(ctx, &left, &right)?;
            for x in &value.coefficients {
                z(ctx, *x)?;
            }
            Payload::Convolution(value)
        }
        Request::ModularSolve { mut matrix, rhs } => {
            let n = matrix.len();
            if n > 8 {
                return Err(Error::Resource);
            }
            if n == 0 || rhs.len() != n || matrix.iter().any(|r| r.len() != n) {
                return Err(Error::Invalid);
            }
            for (row, value) in matrix.iter_mut().zip(rhs) {
                for x in row.iter().chain(std::iter::once(&value)) {
                    ctx.check_rational(x)?;
                }
                row.push(value);
            }
            Payload::ModularSolution(bareiss::modular::solve(ctx, &matrix)?)
        }
        Request::Pell { radicand, sign } => {
            let result = pell::solve(ctx, radicand)?;
            let solution = match sign {
                Sign::Plus => Some(result.positive),
                Sign::Minus => result.negative,
            };
            if let Some(unit) = &solution {
                z(ctx, unit.x.clone())?;
                z(ctx, unit.y.clone())?;
            }
            Payload::Pell {
                radicand,
                sign,
                floor: result.floor,
                period: result.period,
                solution,
            }
        }
        Request::PrimeSieve { limit } => {
            if limit > 1_000_000 {
                return Err(Error::Resource);
            }
            let primes = crate::arithmetic_functions::checked_sieve(ctx, limit)?;
            Payload::PrimeSieve { limit, primes }
        }
    };
    Ok(CheckedOperationResult { operation, payload })
}

#[test]
fn registry_is_unique_and_typed_evaluation_checked() {
    let ctx = EvaluationContext::default();
    for (i, d) in REGISTRY.iter().enumerate() {
        assert_eq!(d.operation.descriptor(), d);
        assert_eq!(Operation::from_id(d.id), Some(d.operation));
        assert!(REGISTRY[..i].iter().all(|x| x.id != d.id));
    }
    let f = |n: i32, d: i32| Rational::new(n.into(), d.into()).unwrap();
    let request = Request::Evaluate {
        variable: Symbol::new("x").unwrap(),
        polynomial: RationalPolynomial::new(vec![f(1, 2), f(0, 1), f(1, 1)]),
        at: f(1, 2),
    };
    let result = dispatch(&ctx, request.clone()).unwrap();
    assert_eq!(result.status(), Status::Exact);
    assert_eq!(result.payload(), &Payload::Evaluation(f(3, 4)));
    let limited = EvaluationContext::new(crate::ResourceLimits {
        max_work_units: 0,
        ..ctx.limits()
    });
    assert_eq!(dispatch(&limited, request), Err(Error::Resource));
}
