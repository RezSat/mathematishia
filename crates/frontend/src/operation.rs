//! Additive operation/1 envelope. Strict normalized data only; no raw
//! source expression is accepted as a polynomial or an exact scalar.
mod json;

use json::Value;
use mathema::{Integer, Rational, Symbol};
use mathematishia_kernel::operation_registry::{
    self as kernel, CheckedOperationResult, Operation, Payload, Request, Sign, Status,
};
use mathematishia_kernel::{EvaluationContext, ExactMatrix, LinearSystemSolution, RationalPolynomial, ResourceLimits};
use std::collections::BTreeMap;

pub const MAX_INPUT_BYTES: usize = json::INPUT_BYTES;
const SCHEMA: &str = "mathematishia.operation/1";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Error {
    Invalid,
    Resource,
    Unsupported,
    Undefined,
    Verification,
}

impl From<kernel::Error> for Error {
    fn from(e: kernel::Error) -> Self {
        match e {
            kernel::Error::Invalid => Self::Invalid,
            kernel::Error::Resource => Self::Resource,
            kernel::Error::Unsupported => Self::Unsupported,
            kernel::Error::Undefined => Self::Undefined,
            kernel::Error::Verification => Self::Verification,
        }
    }
}

impl Error {
    fn status(self) -> &'static str {
        match self {
            Self::Invalid => "invalid",
            Self::Resource => "resource",
            Self::Unsupported => "unsupported",
            Self::Undefined => "undefined",
            Self::Verification => "verification_failure",
        }
    }

    fn message(self) -> &'static str {
        match self {
            Self::Invalid => "invalid operation envelope or mathematical input",
            Self::Resource => "operation resource bound exceeded",
            Self::Unsupported => "operation or domain is not admitted",
            Self::Undefined => "mathematical result is undefined",
            Self::Verification => "kernel verification failed",
        }
    }
}

type Fields = BTreeMap<String, Value>;

fn take(fields: &mut Fields, key: &str) -> Result<Value, Error> {
    fields.remove(key).ok_or(Error::Invalid)
}

fn exhausted(fields: &Fields) -> Result<(), Error> {
    if fields.is_empty() {
        Ok(())
    } else {
        Err(Error::Invalid)
    }
}

fn strv(s: impl Into<String>) -> Value {
    Value::String(s.into())
}

fn obj<const N: usize>(fields: [(&str, Value); N]) -> Value {
    Value::Object(fields.into_iter().map(|(k, v)| (k.to_owned(), v)).collect())
}

fn array(values: impl IntoIterator<Item = Value>) -> Value {
    Value::Array(values.into_iter().collect())
}

fn z(ctx: &EvaluationContext, value: Value) -> Result<Integer, Error> {
    let text = value.string()?;
    let digits = text.strip_prefix('-').unwrap_or(&text);
    if digits.is_empty()
        || !digits.bytes().all(|b| b.is_ascii_digit())
        || (digits.len() > 1 && digits.starts_with('0'))
        || text == "-0"
    {
        return Err(Error::Invalid);
    }
    // log2(10)>3; reject impossible lengths before bigint construction.
    // The active input bit cap also applies after exact parsing.
    let bits = ctx.limits().max_scalar_bits.min(16_384);
    if digits.len() as u64 > bits / 3 + 1 {
        return Err(Error::Resource);
    }
    let n: Integer = text.parse().map_err(|_| Error::Invalid)?;
    if n.bit_len() > bits {
        return Err(Error::Resource);
    }
    Ok(n)
}

fn q(ctx: &EvaluationContext, value: Value) -> Result<Rational, Error> {
    let mut o = value.object()?;
    let n = z(ctx, take(&mut o, "numerator")?)?;
    let d = z(ctx, take(&mut o, "denominator")?)?;
    exhausted(&o)?;
    if d <= Integer::zero() {
        return Err(Error::Invalid);
    }
    let result = Rational::new(n.clone(), d.clone()).map_err(|_| Error::Invalid)?;
    if result.numerator() != &n || result.denominator() != &d {
        return Err(Error::Invalid);
    }
    Ok(result)
}

fn count32(value: Value) -> Result<u32, Error> {
    value.count()?.try_into().map_err(|_| Error::Resource)
}

fn positive_z(ctx: &EvaluationContext, value: Value) -> Result<u64, Error> {
    let n = z(ctx, value)?;
    if n < Integer::zero() {
        return Err(Error::Invalid);
    }
    n.try_i64().map(|i| i as u64).ok_or(Error::Resource)
}

fn vector(ctx: &EvaluationContext, value: Value, cap: usize) -> Result<Vec<Rational>, Error> {
    let a = value.array()?;
    if a.len() > cap {
        return Err(Error::Resource);
    }
    a.into_iter().map(|v| q(ctx, v)).collect()
}

fn coefficients(ctx: &EvaluationContext, value: Value) -> Result<Vec<i16>, Error> {
    let a = value.array()?;
    if a.len() > 32 {
        return Err(Error::Resource);
    }
    a.into_iter()
        .map(|v| {
            z(ctx, v)?
                .try_i64()
                .and_then(|n| i16::try_from(n).ok())
                .ok_or(Error::Resource)
        })
        .collect()
}

fn lower<T: TryFrom<u64> + Ord + Copy>(slot: &mut T, n: u64) -> Result<(), Error> {
    let v = T::try_from(n).map_err(|_| Error::Resource)?;
    if v > *slot {
        return Err(Error::Invalid);
    }
    *slot = v;
    Ok(())
}

fn limits(ctx: &EvaluationContext, o: Option<Value>) -> Result<EvaluationContext, Error> {
    let mut l: ResourceLimits = ctx.limits();
    if let Some(o) = o {
        for (k, v) in o.object()? {
            let n = v.count()?;
            match k.as_str() {
                "max_expression_nodes" => lower(&mut l.max_expression_nodes, n)?,
                "max_expression_depth" => lower(&mut l.max_expression_depth, n)?,
                "max_scalar_bits" => lower(&mut l.max_scalar_bits, n)?,
                "max_polynomial_degree" => lower(&mut l.max_polynomial_degree, n)?,
                "max_distribution_steps" => lower(&mut l.max_distribution_steps, n)?,
                "max_work_units" => lower(&mut l.max_work_units, n)?,
                "max_intermediate_scalar_bits" => lower(&mut l.max_intermediate_scalar_bits, n)?,
                "max_symbolic_power" => lower(&mut l.max_symbolic_power, n)?,
                "max_rational_conditions" => lower(&mut l.max_rational_conditions, n)?,
                _ => return Err(Error::Invalid),
            }
        }
    }
    Ok(EvaluationContext::new(l))
}

fn symbol(ctx: &EvaluationContext, value: Value) -> Result<Symbol, Error> {
    let name = value.string()?;
    if name.len() > 128 {
        return Err(Error::Resource);
    }
    let variable = crate::problem::variable(ctx, &name).map_err(|e| match e {
        crate::problem::RequestError::Evaluation(mathematishia_kernel::EvaluationError::Limit(_)) => Error::Resource,
        _ => Error::Invalid,
    })?;
    if variable.name() != name {
        return Err(Error::Invalid);
    }
    Ok(variable)
}

fn rational_poly(ctx: &EvaluationContext, value: Value) -> Result<(Symbol, RationalPolynomial), Error> {
    let mut p = value.object()?;
    let variable = symbol(ctx, take(&mut p, "variable")?)?;
    let values = vector(ctx, take(&mut p, "coefficients")?, ctx.limits().max_polynomial_degree.min(32) + 1)?;
    exhausted(&p)?;
    if values.is_empty() || (values.len() > 1 && values.last().is_some_and(|v| v.numerator().is_zero())) {
        return Err(Error::Invalid);
    }
    Ok((variable, RationalPolynomial::new(values)))
}

fn integer_poly(ctx: &EvaluationContext, value: Value) -> Result<(Symbol, Vec<Integer>), Error> {
    let mut p = value.object()?;
    let variable = symbol(ctx, take(&mut p, "variable")?)?;
    let values = take(&mut p, "coefficients")?.array()?;
    exhausted(&p)?;
    if values.len() > ctx.limits().max_polynomial_degree.min(32) + 1 {
        return Err(Error::Resource);
    }
    let values = values.into_iter().map(|v| z(ctx, v)).collect::<Result<Vec<_>, _>>()?;
    if values.is_empty() || (values.len() > 1 && values.last().is_some_and(Integer::is_zero)) {
        return Err(Error::Invalid);
    }
    Ok((variable, values))
}

fn exact_matrix(ctx: &EvaluationContext, value: Value) -> Result<ExactMatrix, Error> {
    let mut m = value.object()?;
    let shape = take(&mut m, "shape")?.array()?;
    if shape.len() != 2 {
        return Err(Error::Invalid);
    }
    let mut dims = shape.into_iter().map(Value::count);
    let rows = dims.next().ok_or(Error::Invalid)??;
    let cols = dims.next().ok_or(Error::Invalid)??;
    if rows > 16 || cols > 16 {
        return Err(Error::Resource);
    }
    if rows == 0 || cols == 0 {
        return Err(Error::Invalid);
    }
    let entries = take(&mut m, "rows")?.array()?;
    exhausted(&m)?;
    if entries.len() != rows as usize {
        return Err(Error::Invalid);
    }
    let entries = entries.into_iter().map(|r| vector(ctx, r, cols as usize)).collect::<Result<Vec<_>, _>>()?;
    if entries.iter().any(|r| r.len() != cols as usize) {
        return Err(Error::Invalid);
    }
    Ok(ExactMatrix::new(ctx, entries).map_err(kernel::Error::from)?)
}

fn typed(
    ctx: &EvaluationContext,
    operation: Operation,
    mut args: Fields,
) -> Result<Request, Error> {
    let request = match operation {
        Operation::Evaluate => {
            let (variable, polynomial) = rational_poly(ctx, take(&mut args, "polynomial")?)?;
            let at = q(ctx, take(&mut args, "at")?)?;
            Request::Evaluate { variable, polynomial, at }
        }
        Operation::Reconstruct => Request::Reconstruct {
            modulus: positive_z(ctx, take(&mut args, "modulus")?)?,
            residue: positive_z(ctx, take(&mut args, "residue")?)?,
            numerator_bound: positive_z(ctx, take(&mut args, "numerator_bound")?)?,
            denominator_bound: positive_z(ctx, take(&mut args, "denominator_bound")?)?
                .try_into()
                .map_err(|_| Error::Resource)?,
        },
        Operation::Convolve => Request::Convolve {
            left: coefficients(ctx, take(&mut args, "left")?)?,
            right: coefficients(ctx, take(&mut args, "right")?)?,
        },
        Operation::ModularSolve => {
            let mut matrix = take(&mut args, "matrix")?.object()?;
            let shape = take(&mut matrix, "shape")?.array()?;
            if shape.len() != 2 {
                return Err(Error::Invalid);
            }
            let mut dims = shape.into_iter().map(Value::count);
            let rows = dims.next().ok_or(Error::Invalid)??;
            let cols = dims.next().ok_or(Error::Invalid)??;
            if rows > 8 || cols > 8 {
                return Err(Error::Resource);
            }
            if rows == 0 || rows != cols {
                return Err(Error::Invalid);
            }
            let rows = rows as usize;
            let values = take(&mut matrix, "rows")?.array()?;
            exhausted(&matrix)?;
            if values.len() != rows {
                return Err(Error::Invalid);
            }
            let matrix = values
                .into_iter()
                .map(|v| vector(ctx, v, rows))
                .collect::<Result<Vec<_>, _>>()?;
            let rhs = vector(ctx, take(&mut args, "rhs")?, rows)?;
            Request::ModularSolve { matrix, rhs }
        }
        Operation::Pell => {
            let radicand = positive_z(ctx, take(&mut args, "D")?)?
                .try_into()
                .map_err(|_| Error::Resource)?;
            let sign = match take(&mut args, "sign")?.string()?.as_str() {
                "plus" => Sign::Plus,
                "minus" => Sign::Minus,
                _ => return Err(Error::Invalid),
            };
            Request::Pell { radicand, sign }
        }
        Operation::PrimeSieve => Request::PrimeSieve {
            limit: count32(take(&mut args, "limit")?)?,
        },
        Operation::SolveCertified => Request::SolveCertified {
            matrix: exact_matrix(ctx, take(&mut args, "A")?)?,
            rhs: vector(ctx, take(&mut args, "b")?, 16)?,
        },
        Operation::RationalCanonical => Request::RationalCanonical {
            matrix: exact_matrix(ctx, take(&mut args, "matrix")?)?,
        },
        Operation::PseudoDivrem => {
            let (variable, left) = integer_poly(ctx, take(&mut args, "left")?)?;
            let (other, right) = integer_poly(ctx, take(&mut args, "right")?)?;
            if variable != other {
                return Err(Error::Invalid);
            }
            Request::PseudoDivrem { variable, left, right }
        }
        Operation::ModularGcd => {
            let (variable, left) = rational_poly(ctx, take(&mut args, "left")?)?;
            let (other, right) = rational_poly(ctx, take(&mut args, "right")?)?;
            if variable != other {
                return Err(Error::Invalid);
            }
            Request::ModularGcd { variable, left, right }
        }
        Operation::Multipoint => {
            let nodes = vector(ctx, take(&mut args, "nodes")?, 64)?;
            match take(&mut args, "mode")?.string()?.as_str() {
                "evaluate" => {
                    let (variable, polynomial) = rational_poly(ctx, take(&mut args, "polynomial")?)?;
                    Request::MultipointEvaluate { variable, polynomial, nodes }
                }
                "interpolate" => Request::MultipointInterpolate {
                    nodes,
                    values: vector(ctx, take(&mut args, "values")?, 64)?,
                },
                _ => return Err(Error::Invalid),
            }
        }
    };
    exhausted(&args)?;
    Ok(request)
}

fn zv(n: impl ToString) -> Value {
    strv(n.to_string())
}

fn qv(q: &Rational) -> Value {
    obj([
        ("numerator", zv(q.numerator())),
        ("denominator", zv(q.denominator())),
    ])
}

fn nullable<T>(value: Option<T>, f: impl FnOnce(T) -> Value) -> Value {
    value.map_or(Value::Null, f)
}

fn vecv(v: &[Rational]) -> Value {
    array(v.iter().map(qv))
}

fn matrixv(m: &[Vec<Rational>]) -> Value {
    array(m.iter().map(|row| vecv(row)))
}

fn indexv(v: &[usize]) -> Value {
    array(v.iter().map(|&n| Value::Count(n as u64)))
}

fn polyv(p: &RationalPolynomial, variable: &str) -> Value {
    let coefficients = if p.coefficients().is_empty() {
        array([qv(&Rational::from(Integer::zero()))])
    } else {
        vecv(p.coefficients())
    };
    obj([("variable", strv(variable)), ("coefficients", coefficients)])
}

fn intpolyv(p: &[Integer], variable: &str) -> Value {
    let coefficients = if p.is_empty() {
        array([zv(0)])
    } else {
        array(p.iter().map(zv))
    };
    obj([("variable", strv(variable)), ("coefficients", coefficients)])
}

fn payload(result: &CheckedOperationResult) -> (Value, &'static str, Value) {
    match result.payload() {
        Payload::Evaluation(value) => (
            obj([("value", qv(value))]),
            "checked_power_sum",
            obj([("normalized_polynomial", Value::Bool(true))]),
        ),
        Payload::Reconstruction {
            value,
            modulus,
            residue,
            numerator_bound,
            denominator_bound,
        } => (
            obj([("value", nullable(value.as_ref(), qv))]),
            "bounded_exhaustive_denominator_search",
            obj([
                ("modulus", zv(modulus)),
                ("residue", zv(residue)),
                ("numerator_bound", zv(numerator_bound)),
                ("denominator_bound", zv(denominator_bound)),
            ]),
        ),
        Payload::Convolution(product) => (
            obj([
                ("coefficients", array(product.coefficients.iter().map(zv))),
                ("lifting_modulus", nullable(product.lifting_modulus, zv)),
            ]),
            if product.lifting_modulus.is_some() {
                "checked_modular_convolution"
            } else {
                "checked_reference_convolution"
            },
            obj([("lifting_modulus", nullable(product.lifting_modulus, zv))]),
        ),
        Payload::ModularSolution(solution) => match solution {
            Some(s) => (
                obj([("solution", array(s.values.iter().map(qv)))]),
                "checked_modular_rank_and_residual",
                obj([
                    ("primes", array(s.primes.iter().map(zv))),
                    ("residues", array(s.residues.iter().map(zv))),
                    ("modulus", zv(s.modulus)),
                ]),
            ),
            None => (obj([("solution", Value::Null)]), "unresolved", Value::Null),
        },
        Payload::Pell {
            radicand,
            sign,
            floor,
            period,
            solution,
        } => (
            obj([
                (
                    "solution",
                    nullable(solution.as_ref(), |s| {
                        obj([("x", zv(&s.x)), ("y", zv(&s.y))])
                    }),
                ),
                (
                    "period",
                    array(period.iter().map(|v| Value::Count(u64::from(*v)))),
                ),
            ]),
            "checked_first_period_and_norm",
            obj([
                ("D", zv(radicand)),
                ("floor", Value::Count(u64::from(*floor))),
                (
                    "sign",
                    strv(if *sign == Sign::Plus { "plus" } else { "minus" }),
                ),
            ]),
        ),
        Payload::PrimeSieve { limit, primes } => (
            obj([("primes", array(primes.iter().map(zv)))]),
            "checked_sieve_replay",
            obj([("limit", Value::Count(u64::from(*limit)))]),
        ),
        Payload::CertifiedSystem(s) => {
            let solution = match &s.solution {
                LinearSystemSolution::Inconsistent => obj([("kind", strv("empty"))]),
                LinearSystemSolution::Unique(x) => obj([("kind", strv("unique")), ("value", vecv(x))]),
                LinearSystemSolution::Infinite { particular, nullspace_basis } => obj([
                    ("kind", strv("affine")),
                    ("particular", vecv(particular)),
                    ("basis", matrixv(nullspace_basis)),
                ]),
            };
            (
                obj([("solution", solution), ("rank", Value::Count(s.rank.rows.len() as u64))]),
                "checked_rank_and_solution",
                obj([
                    ("rows", indexv(&s.rank.rows)),
                    ("columns", indexv(&s.rank.columns)),
                    ("kernel", matrixv(&s.rank.kernel)),
                    ("obstruction", nullable(s.obstruction.as_deref(), vecv)),
                    ("minor", nullable(s.rank.minor.as_ref(), |lu| obj([
                        ("permutation", indexv(&lu.permutation)),
                        ("lower", matrixv(&lu.lower)),
                        ("upper", matrixv(&lu.upper)),
                    ]))),
                ]),
            )
        }
        Payload::RationalCanonical(c) => (
            obj([
                ("invariant_factors", array(c.invariant_factors.iter().map(|p| polyv(p, "t")))),
                ("companion_blocks", matrixv(&c.companion)),
            ]),
            "checked_polynomial_smith",
            obj([
                ("diagonal", array(c.diagonal.iter().map(|p| polyv(p, "t")))),
                ("operations", Value::Count(c.operations.len() as u64)),
            ]),
        ),
        Payload::PseudoDivision { variable, proof } => (
            obj([
                ("scale", zv(&proof.scale)),
                ("quotient", intpolyv(&proof.quotient, variable.name())),
                ("remainder", intpolyv(&proof.remainder, variable.name())),
            ]),
            "checked_scaled_division",
            obj([("identity_and_degree", Value::Bool(true))]),
        ),
        Payload::ModularGcd { variable, proof } => (
            obj([("gcd", polyv(&proof.monic, variable.name()))]),
            if proof.degree_witnesses.is_empty() { "checked_euclidean_gcd" } else { "checked_modular_degree_gcd" },
            obj([("degree_witnesses", array(proof.degree_witnesses.iter().map(|&p| Value::Count(u64::from(p)))))]),
        ),
        Payload::MultipointValues(v) => (
            obj([("values", vecv(v))]),
            "checked_subproduct_evaluation",
            obj([("point_count", Value::Count(v.len() as u64))]),
        ),
        Payload::MultipointPolynomial(p) => (
            obj([("polynomial", polyv(p, "x"))]),
            "checked_subproduct_interpolation",
            obj([("degree_and_values", Value::Bool(true))]),
        ),
    }
}

fn envelope(operation: &str, domain: &str, result: Result<CheckedOperationResult, Error>) -> Value {
    let (status, value, kind, complete, certificate, diagnostics) = match result {
        Ok(checked) => {
            let (value, kind, certificate) = payload(&checked);
            let status = match checked.status() {
                Status::Exact => "exact",
                Status::Empty => "empty",
                Status::Partial => "partial",
            };
            let complete = checked.status() != Status::Partial;
            (status, value, kind, complete, certificate, Vec::new())
        }
        Err(e) => (
            e.status(),
            Value::Null,
            "none",
            false,
            Value::Null,
            vec![obj([
                ("code", strv(e.status())),
                ("message", strv(e.message())),
            ])],
        ),
    };
    obj([
        ("schema", strv(SCHEMA)),
        ("operation", strv(operation)),
        ("domain", strv(domain)),
        ("status", strv(status)),
        ("payload", value),
        ("conditions", Value::Array(Vec::new())),
        (
            "verification",
            obj([
                ("kind", strv(kind)),
                ("complete", Value::Bool(complete)),
                ("certificate", certificate),
            ]),
        ),
        ("diagnostics", Value::Array(diagnostics)),
        ("accuracy", Value::Null),
    ])
}

fn handle(ctx: &EvaluationContext, mut fields: Fields) -> Result<CheckedOperationResult, Error> {
    if take(&mut fields, "schema")?.string()? != SCHEMA {
        return Err(Error::Invalid);
    }
    let id = take(&mut fields, "operation")?.string()?;
    let domain = take(&mut fields, "domain")?.string()?;
    if id.len() > 128 || domain.len() > 16 {
        return Err(Error::Resource);
    }
    let op = Operation::from_id(&id).ok_or(Error::Unsupported)?;
    if op.descriptor().domain != domain {
        return Err(Error::Unsupported);
    }
    let arguments = take(&mut fields, "arguments")?.object()?;
    let ctx = limits(ctx, fields.remove("limits"))?;
    exhausted(&fields)?;
    let request = typed(&ctx, op, arguments)?;
    Ok(kernel::dispatch(&ctx, request)?)
}

fn small_string(fields: &Fields, key: &str, cap: usize) -> String {
    match fields.get(key) {
        Some(Value::String(s)) if s.len() <= cap => s.clone(),
        _ => String::new(),
    }
}

fn rendered(
    operation: &str,
    domain: &str,
    result: Result<CheckedOperationResult, Error>,
) -> String {
    match json::encode(&envelope(operation, domain, result)) {
        Ok(s) => s,
        Err(_) => json::encode(&envelope(operation, domain, Err(Error::Resource)))
            .expect("bounded static resource envelope"),
    }
}

/// Mathematical and admission errors are structured responses. For an
/// unrecognized or malformed request, operation/domain may be empty.
pub fn parse_and_dispatch(input: &str, ctx: &EvaluationContext) -> String {
    let fields = match json::parse(input).and_then(Value::object) {
        Ok(fields) => fields,
        Err(e) => return rendered("", "", Err(e)),
    };
    let operation = small_string(&fields, "operation", 128);
    let domain = small_string(&fields, "domain", 16);
    rendered(&operation, &domain, handle(ctx, fields))
}

pub fn parse_and_dispatch_bytes(input: &[u8], ctx: &EvaluationContext) -> String {
    if input.len() > MAX_INPUT_BYTES {
        return rendered("", "", Err(Error::Resource));
    }
    match std::str::from_utf8(input) {
        Ok(s) => parse_and_dispatch(s, ctx),
        Err(_) => rendered("", "", Err(Error::Invalid)),
    }
}

#[test]
fn operation_wire_rejects_source_and_unknown_fields() {
    let c = EvaluationContext::default();
    let bad = r#"{"schema":"mathematishia.operation/1","operation":"polynomial.evaluate_exact","domain":"Q","arguments":{"polynomial":{"variable":"x","source":"0/x","coefficients":[{"numerator":"0","denominator":"1"}]},"at":{"numerator":"0","denominator":"1"}}}"#;
    assert!(parse_and_dispatch(bad, &c).contains("\"status\":\"invalid\""));
    assert!(parse_and_dispatch_bytes(&[255], &c).contains("\"status\":\"invalid\""));
}
