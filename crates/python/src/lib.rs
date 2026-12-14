//! Thin, typed Python bindings to the verified Rust mathematical kernel.
//!
//! Python performs representation and presentation only. All algebraic work
//! is delegated to the checked core, never reimplemented using Python floats.

mod advanced_operations;
mod checked_results;
mod legacy_parity;
mod real_analysis;

use mathema::{
    Condition, DomainExpression, Equation, Expr, ExprView, Rational, ScalarDomain, Symbol,
};
use mathema_frontend::{
    DomainParseError, DomainStatement, ParseError, ParseErrorKind, Statement,
    parse_domain_expression, parse_domain_expression_in_domain, parse_domain_statement,
    parse_expression, parse_statement,
};
use mathematishia_kernel::{
    AlgebraicExtensionError, AlgebraicRootEvidence, AlgebraicRootSet, AnalyticConstantError,
    AnalyticConstantLimits, AnalyticConstantOutcome, Assumptions, CertifiedAlgebraicField,
    DefinednessError, DomainOperationError, DomainRewriteOutcome, ElementaryIntegrationError,
    EvaluationContext, EvaluationError, ExactMatrix, ExactQuadraticRoot, IntegrationDispatchError,
    IntegrationError, IntegrationTermEvidence, LinearSolution, LinearSystemSolution, MatrixError,
    MultivariateLimits, PartialPolynomialRootError, PolynomialExpansionOutcome, PolynomialResidue,
    PolynomialZeroSet, ProofNodeKind, QuadraticBranch, QuadraticElement, QuadraticField,
    QuadraticFieldError, QuadraticRoots, RationalExpressionError, RationalFunction,
    RationalFunctionError, RationalPolynomial, RationalQuadraticRoots, ResidueError,
    ResourceLimitKind, SturmCountError, SturmSign, SturmVerificationError, VerifiedCondition,
    expand_polynomial, rewrite_domain_once, substitute_domain, verify_analytic_constant_rewrite,
    verify_partial_polynomial_roots, verify_polynomial_expansion, verify_sturm_count,
};
use pyo3::create_exception;
use pyo3::exceptions::{PyRuntimeError, PyValueError};
use pyo3::prelude::*;

create_exception!(_native, MathSyntaxError, PyValueError);
create_exception!(_native, UnsupportedMathematicsError, PyValueError);
create_exception!(_native, ResourceLimitError, PyRuntimeError);
create_exception!(_native, VerificationFailure, PyRuntimeError);
create_exception!(_native, UndefinedAtPointError, PyValueError);

fn map_evaluation_error(error: EvaluationError) -> PyErr {
    match error {
        EvaluationError::Limit(kind) => {
            ResourceLimitError::new_err(format!("{kind:?} limit exceeded"))
        }
        EvaluationError::Verification(reason) => VerificationFailure::new_err(reason.to_string()),
        EvaluationError::SquareFreeVerification(reason) => {
            VerificationFailure::new_err(reason.to_string())
        }
        EvaluationError::DerivativeVerification(reason) => {
            VerificationFailure::new_err(reason.to_string())
        }
        EvaluationError::QuadraticVerification(reason) => {
            VerificationFailure::new_err(reason.to_string())
        }
        EvaluationError::AlgebraicVerification(reason) => {
            VerificationFailure::new_err(reason.to_string())
        }
        EvaluationError::ExtendedGcdVerification(reason) => {
            VerificationFailure::new_err(reason.to_string())
        }
        EvaluationError::RationalEquationVerification(reason) => {
            VerificationFailure::new_err(reason.to_string())
        }
        EvaluationError::RationalFunction(RationalFunctionError::UndefinedAtPoint) => {
            UndefinedAtPointError::new_err(error.to_string())
        }
        EvaluationError::Polynomial(_)
        | EvaluationError::Linear(_)
        | EvaluationError::SquareFree(_)
        | EvaluationError::SymbolicDifferentiation(_)
        | EvaluationError::RationalFunction(_)
        | EvaluationError::Quadratic(_)
        | EvaluationError::RationalEquation(_)
        | EvaluationError::DivisionByZero => {
            UnsupportedMathematicsError::new_err(error.to_string())
        }
    }
}

fn map_syntax_error(error: ParseError) -> PyErr {
    match error.kind() {
        ParseErrorKind::InputLimitExceeded
        | ParseErrorKind::TokenLimitExceeded
        | ParseErrorKind::NestingLimitExceeded => ResourceLimitError::new_err(error.to_string()),
        _ => MathSyntaxError::new_err(error.to_string()),
    }
}

fn checked_expression(source: &str) -> PyResult<Expr> {
    let expr = parse_expression(source).map_err(map_syntax_error)?;
    EvaluationContext::default()
        .check_expression(&expr)
        .map_err(map_evaluation_error)?;
    Ok(expr)
}

fn selected_variable(name: &str) -> PyResult<Symbol> {
    let parsed = checked_expression(name)?;
    if let ExprView::Symbol(symbol) = parsed.view() {
        Ok(symbol.clone())
    } else {
        Err(MathSyntaxError::new_err("variable must be one identifier"))
    }
}

fn explicit_variable(name: &str) -> PyResult<Symbol> {
    let symbol = selected_variable(name)?;
    if symbol.name() != name.trim() {
        return Err(MathSyntaxError::new_err("variable must be one identifier"));
    }
    Ok(symbol)
}

fn unrestricted_scalar(source: &str) -> PyResult<Rational> {
    let value = checked_domain(source)?;
    if !value.conditions().is_empty() {
        return Err(UnsupportedMathematicsError::new_err(
            "rational endpoints cannot discard source-domain restrictions",
        ));
    }
    match value.expression().view() {
        ExprView::Integer(value) => Ok(Rational::from(value.clone())),
        ExprView::Rational(value) => Ok(value.clone()),
        _ => Err(UnsupportedMathematicsError::new_err(
            "expected an exact rational constant",
        )),
    }
}

fn selected_equation(source: &str) -> PyResult<Equation> {
    match parse_statement(source).map_err(map_syntax_error)? {
        Statement::Equation(eq) => Ok(eq),
        Statement::Expression(_) => Err(MathSyntaxError::new_err(
            "expected an equation containing '='",
        )),
    }
}

fn selected_scalar(source: &str) -> PyResult<Rational> {
    let parsed = checked_expression(source)?;
    match parsed.view() {
        ExprView::Integer(value) => Ok(Rational::from(value.clone())),
        ExprView::Rational(value) => Ok(value.clone()),
        _ => Err(UnsupportedMathematicsError::new_err(
            "expected an exact rational literal or constant",
        )),
    }
}

fn selected_polynomial(source: &str, symbol: &Symbol) -> PyResult<RationalPolynomial> {
    EvaluationContext::default()
        .polynomial(&checked_expression(source)?, symbol)
        .map_err(map_evaluation_error)
}

fn poly_data(poly: &RationalPolynomial, symbol: &Symbol) -> (String, Vec<String>) {
    (
        poly.to_expr(symbol).to_string(),
        poly.coefficients()
            .iter()
            .map(ToString::to_string)
            .collect(),
    )
}

fn show_equation(eq: &Equation) -> String {
    format!("{} = {}", eq.left(), eq.right())
}

fn map_domain_parse(error: DomainParseError) -> PyErr {
    match error {
        DomainParseError::Syntax(error) => map_syntax_error(error),
        DomainParseError::Domain(DefinednessError::ZeroDenominator) => {
            UndefinedAtPointError::new_err(error.to_string())
        }
        DomainParseError::Domain(
            DefinednessError::UnsupportedExponent | DefinednessError::UnsupportedFunction,
        ) => UnsupportedMathematicsError::new_err(error.to_string()),
        DomainParseError::Domain(_) => ResourceLimitError::new_err(error.to_string()),
    }
}

fn map_domain_operation(error: DomainOperationError) -> PyErr {
    match error {
        DomainOperationError::Definedness(DefinednessError::UnsupportedExponent) => {
            UnsupportedMathematicsError::new_err(error.to_string())
        }
        DomainOperationError::Definedness(_) | DomainOperationError::ProofConstruction(_) => {
            ResourceLimitError::new_err(error.to_string())
        }
        DomainOperationError::ProofVerification(_) => {
            VerificationFailure::new_err(error.to_string())
        }
    }
}

fn checked_domain(source: &str) -> PyResult<DomainExpression> {
    let value = parse_domain_expression(source).map_err(map_domain_parse)?;
    let ctx = EvaluationContext::default();
    ctx.check_expression(value.expression())
        .map_err(map_evaluation_error)?;
    for condition in value.conditions() {
        ctx.check_expression(condition.expression())
            .map_err(map_evaluation_error)?;
    }
    Ok(value)
}

fn condition_text(condition: &Condition) -> String {
    match condition {
        Condition::NonZero(expr) => format!("{expr} != 0"),
        Condition::Positive(expr) => format!("{expr} > 0"),
        Condition::Real(expr) => format!("{expr} in R"),
        Condition::Integer(expr) => format!("{expr} in Z"),
        Condition::InDomain { expression, domain } => format!("{expression} in {domain:?}"),
    }
}

fn domain_conditions(value: &DomainExpression) -> Vec<String> {
    value.conditions().iter().map(condition_text).collect()
}

type PyDomainValue = (String, Vec<String>);
type PyDomainEquation = (PyDomainValue, PyDomainValue);
type PyDomainProofNode = (usize, String, String, Vec<usize>, Option<String>);
type PyDomainRewrite = (
    String,
    String,
    Vec<String>,
    Vec<String>,
    Option<String>,
    Vec<PyDomainProofNode>,
);

#[pyfunction(name = "domain_expression")]
fn py_domain_expression(source: &str) -> PyResult<(String, Vec<String>)> {
    let value = checked_domain(source)?;
    Ok((value.expression().to_string(), domain_conditions(&value)))
}

#[pyfunction(name = "domain_equation")]
fn py_domain_equation(source: &str) -> PyResult<PyDomainEquation> {
    let statement = parse_domain_statement(source).map_err(map_domain_parse)?;
    let DomainStatement::Equation { left, right } = statement else {
        return Err(MathSyntaxError::new_err(
            "expected an equation containing '='",
        ));
    };
    let ctx = EvaluationContext::default();
    for side in [&left, &right] {
        ctx.check_expression(side.expression())
            .map_err(map_evaluation_error)?;
        for condition in side.conditions() {
            ctx.check_expression(condition.expression())
                .map_err(map_evaluation_error)?;
        }
    }
    Ok((
        (left.expression().to_string(), domain_conditions(&left)),
        (right.expression().to_string(), domain_conditions(&right)),
    ))
}

#[pyfunction(name = "substitute_domain")]
fn py_substitute_domain(
    source: &str,
    variable: &str,
    replacement: &str,
) -> PyResult<(String, Vec<String>)> {
    let source = checked_domain(source)?;
    let symbol = selected_variable(variable)?;
    let replacement = checked_domain(replacement)?;
    let value =
        substitute_domain(&source, &symbol, &replacement, 2_048, 256).map_err(
            |error| match error {
                DefinednessError::UnsupportedExponent => {
                    UnsupportedMathematicsError::new_err(error.to_string())
                }
                _ => ResourceLimitError::new_err(error.to_string()),
            },
        )?;
    Ok((value.expression().to_string(), domain_conditions(&value)))
}

#[pyfunction(name = "rewrite_domain", signature = (source, nonzero=None))]
fn py_rewrite_domain(source: &str, nonzero: Option<Vec<String>>) -> PyResult<PyDomainRewrite> {
    let source = checked_domain(source)?;
    let mut assumptions = Assumptions::new();
    let premises = nonzero.unwrap_or_default();
    if premises.len() > 32 {
        return Err(ResourceLimitError::new_err(
            "at most 32 nonzero premises are supported",
        ));
    }
    for premise in premises {
        let value = checked_domain(&premise)?;
        if !value.conditions().is_empty() {
            return Err(UnsupportedMathematicsError::new_err(
                "premise expressions must not contain unresolved domain restrictions",
            ));
        }
        assumptions
            .add(Condition::NonZero(value.expression().clone()))
            .map_err(|error| UnsupportedMathematicsError::new_err(error.to_string()))?;
    }

    let outcome = rewrite_domain_once(&source, &assumptions).map_err(map_domain_operation)?;
    match outcome {
        DomainRewriteOutcome::Applied(rewrite) => {
            let mut nodes = Vec::new();
            for node in rewrite.proof().nodes() {
                let (kind, value) = match node.kind() {
                    ProofNodeKind::Input(expr) => ("input", expr.to_string()),
                    ProofNodeKind::Condition { condition, status } => (
                        "condition",
                        format!("{} [{status:?}]", condition_text(condition)),
                    ),
                    ProofNodeKind::Distribution { step, .. } => {
                        ("distribution", step.after().to_string())
                    }
                    ProofNodeKind::GuardedCancellation { step, .. } => {
                        ("guarded_cancellation", step.after().to_string())
                    }
                    ProofNodeKind::CompositeCancellation { step, .. } => {
                        ("composite_cancellation", step.after().to_string())
                    }
                };
                nodes.push((
                    node.id().index(),
                    kind.to_owned(),
                    value,
                    node.kind()
                        .dependencies()
                        .iter()
                        .map(|id| id.index())
                        .collect(),
                    node.kind().rule_id().map(str::to_owned),
                ));
            }
            Ok((
                "applied".to_owned(),
                rewrite.result().expression().to_string(),
                domain_conditions(rewrite.result()),
                Vec::new(),
                rewrite.rule_id().map(str::to_owned),
                nodes,
            ))
        }
        DomainRewriteOutcome::Blocked(required) => Ok((
            "blocked".to_owned(),
            source.expression().to_string(),
            domain_conditions(&source),
            required.iter().map(condition_text).collect(),
            None,
            Vec::new(),
        )),
        DomainRewriteOutcome::Refuted(condition) => Ok((
            "refuted".to_owned(),
            source.expression().to_string(),
            domain_conditions(&source),
            vec![condition_text(&condition)],
            None,
            Vec::new(),
        )),
        DomainRewriteOutcome::NotApplicable => Ok((
            "unchanged".to_owned(),
            source.expression().to_string(),
            domain_conditions(&source),
            Vec::new(),
            None,
            Vec::new(),
        )),
    }
}

#[pyfunction(name = "expression")]
fn py_expression(source: &str) -> PyResult<String> {
    Ok(checked_expression(source)?.to_string())
}

#[pyfunction(name = "expand", signature = (source, max_steps=8))]
fn py_expand(source: &str, max_steps: usize) -> PyResult<PyExpansion> {
    let default = EvaluationContext::default();
    if max_steps > default.limits().max_distribution_steps {
        return Err(map_evaluation_error(EvaluationError::Limit(
            ResourceLimitKind::DistributionSteps,
        )));
    }
    let expr = checked_expression(source)?;
    let result = default
        .with_distribution_steps(max_steps)
        .expand(&expr)
        .map_err(map_evaluation_error)?;
    let steps = result
        .steps()
        .iter()
        .map(|step| {
            (
                step.before().to_string(),
                step.after().to_string(),
                step.rule().stable_id().to_owned(),
            )
        })
        .collect();
    Ok((result.result().to_string(), result.is_complete(), steps))
}

type PyExpansionStep = (String, String, String);
type PyExpansion = (String, bool, Vec<PyExpansionStep>);
type PyPolynomialData = (String, Vec<String>);
type PyDivision = (PyPolynomialData, PyPolynomialData);

type PyEquationStep = (String, String, String, Option<String>);

#[pyfunction(name = "solve")]
fn py_solve(
    source: &str,
    variable: &str,
) -> PyResult<(String, Option<String>, Vec<PyEquationStep>)> {
    let eq = selected_equation(source)?;
    let symbol = selected_variable(variable)?;
    let result = EvaluationContext::default()
        .solve_linear(&eq, &symbol)
        .map_err(map_evaluation_error)?;
    let (status, value) = match result.solution() {
        LinearSolution::Unique(root) => ("unique".to_owned(), Some(root.to_string())),
        LinearSolution::NoSolution => ("none".to_owned(), None),
        LinearSolution::AllRationals => ("all".to_owned(), None),
    };
    let steps = result
        .steps()
        .iter()
        .map(|step| {
            let condition = step.verified_condition().map(|condition| match condition {
                VerifiedCondition::Nonzero(value) => format!("{value} != 0"),
            });
            (
                show_equation(step.before()),
                show_equation(step.after()),
                step.rule().stable_id().to_owned(),
                condition,
            )
        })
        .collect();
    Ok((status, value, steps))
}

#[pyfunction(name = "polynomial")]
fn py_polynomial(source: &str, variable: &str) -> PyResult<(String, Vec<String>)> {
    let symbol = selected_variable(variable)?;
    let poly = selected_polynomial(source, &symbol)?;
    Ok(poly_data(&poly, &symbol))
}

#[pyfunction(name = "evaluate")]
fn py_evaluate(source: &str, variable: &str, at: &str) -> PyResult<String> {
    let symbol = selected_variable(variable)?;
    let poly = selected_polynomial(source, &symbol)?;
    let input = selected_scalar(at)?;
    let result = EvaluationContext::default()
        .evaluate_polynomial(&poly, &input)
        .map_err(map_evaluation_error)?;
    Ok(result.to_string())
}

#[pyfunction(name = "divide")]
fn py_divide(dividend: &str, divisor: &str, variable: &str) -> PyResult<PyDivision> {
    let symbol = selected_variable(variable)?;
    let first = selected_polynomial(dividend, &symbol)?;
    let second = selected_polynomial(divisor, &symbol)?;
    let (quotient, remainder) = EvaluationContext::default()
        .divide(&first, &second)
        .map_err(map_evaluation_error)?;
    Ok((
        poly_data(&quotient, &symbol),
        poly_data(&remainder, &symbol),
    ))
}

type PyEuclideanStep = (
    PyPolynomialData,
    PyPolynomialData,
    PyPolynomialData,
    PyPolynomialData,
);
type PyExtendedGcd = (
    PyPolynomialData,
    PyPolynomialData,
    PyPolynomialData,
    Vec<PyEuclideanStep>,
);

#[pyfunction(name = "extended_gcd")]
fn py_extended_gcd(left: &str, right: &str, variable: &str) -> PyResult<PyExtendedGcd> {
    let symbol = selected_variable(variable)?;
    let first = selected_polynomial(left, &symbol)?;
    let second = selected_polynomial(right, &symbol)?;
    let result = EvaluationContext::default()
        .extended_gcd(&first, &second)
        .map_err(map_evaluation_error)?;
    let steps = result
        .divisions()
        .iter()
        .map(|step| {
            (
                poly_data(step.dividend(), &symbol),
                poly_data(step.divisor(), &symbol),
                poly_data(step.quotient(), &symbol),
                poly_data(step.remainder(), &symbol),
            )
        })
        .collect();
    Ok((
        poly_data(result.gcd(), &symbol),
        poly_data(result.left_coefficient(), &symbol),
        poly_data(result.right_coefficient(), &symbol),
        steps,
    ))
}

#[pyfunction(name = "modular_inverse")]
fn py_modular_inverse(
    value: &str,
    modulus: &str,
    variable: &str,
) -> PyResult<Option<PyPolynomialData>> {
    let symbol = selected_variable(variable)?;
    let left = selected_polynomial(value, &symbol)?;
    let modulus = selected_polynomial(modulus, &symbol)?;
    EvaluationContext::default()
        .inverse_mod_polynomial(&left, &modulus)
        .map(|value| value.map(|polynomial| poly_data(&polynomial, &symbol)))
        .map_err(map_evaluation_error)
}

fn map_factorization_error(error: mathematishia_kernel::RationalFactorizationError) -> PyErr {
    match error {
        mathematishia_kernel::RationalFactorizationError::Evaluation(error) => {
            map_evaluation_error(error)
        }
        mathematishia_kernel::RationalFactorizationError::InvalidCertificate(error) => {
            VerificationFailure::new_err(error.to_string())
        }
        _ => UnsupportedMathematicsError::new_err(error.to_string()),
    }
}

fn map_extension_error(error: AlgebraicExtensionError) -> PyErr {
    match error {
        AlgebraicExtensionError::Evaluation(error) => map_evaluation_error(error),
        AlgebraicExtensionError::Factorization(error) => map_factorization_error(error),
        AlgebraicExtensionError::Residue(ResidueError::Evaluation(error)) => {
            map_evaluation_error(error)
        }
        _ => UnsupportedMathematicsError::new_err(error.to_string()),
    }
}

type PyFactorData = (PyPolynomialData, usize);
type PyFactorizationData = (String, Vec<PyFactorData>, Vec<PyFactorData>);

#[pyfunction(name = "factor_polynomial")]
fn py_factor_polynomial(source: &str, variable: &str) -> PyResult<PyFactorizationData> {
    let symbol = selected_variable(variable)?;
    let poly = selected_polynomial(source, &symbol)?;
    let result = EvaluationContext::default()
        .factor_rational_polynomial(&poly)
        .map_err(map_factorization_error)?;
    Ok((
        result.unit().to_string(),
        result
            .factors()
            .iter()
            .map(|factor| {
                (
                    poly_data(factor.polynomial(), &symbol),
                    factor.multiplicity(),
                )
            })
            .collect(),
        result
            .unresolved()
            .iter()
            .map(|factor| {
                (
                    poly_data(factor.polynomial(), &symbol),
                    factor.multiplicity(),
                )
            })
            .collect(),
    ))
}

fn selected_extension(polynomial: &str, variable: &Symbol) -> PyResult<CertifiedAlgebraicField> {
    let defining = selected_polynomial(polynomial, variable)?;
    CertifiedAlgebraicField::new(&EvaluationContext::default(), defining)
        .map_err(map_extension_error)
}

type PyExtensionValue = (PyPolynomialData, PyPolynomialData);

fn extension_data(
    element: &mathematishia_kernel::AlgebraicExtensionElement,
    variable: &Symbol,
) -> PyExtensionValue {
    (
        poly_data(element.field().modulus(), variable),
        poly_data(element.coefficients(), variable),
    )
}

#[pyfunction(name = "extension_value")]
fn py_extension_value(modulus: &str, value: &str, variable: &str) -> PyResult<PyExtensionValue> {
    let symbol = selected_variable(variable)?;
    let ctx = EvaluationContext::default();
    let field = selected_extension(modulus, &symbol)?;
    let element = field
        .element(&ctx, selected_polynomial(value, &symbol)?)
        .map_err(map_extension_error)?;
    Ok(extension_data(&element, &symbol))
}

#[pyfunction(name = "extension_operation")]
fn py_extension_operation(
    operation: &str,
    modulus: &str,
    left: &str,
    right: &str,
    variable: &str,
) -> PyResult<PyExtensionValue> {
    let symbol = selected_variable(variable)?;
    let ctx = EvaluationContext::default();
    let field = selected_extension(modulus, &symbol)?;
    let a = field
        .element(&ctx, selected_polynomial(left, &symbol)?)
        .map_err(map_extension_error)?;
    let b = field
        .element(&ctx, selected_polynomial(right, &symbol)?)
        .map_err(map_extension_error)?;
    let result = match operation {
        "add" => a.add(&b, &ctx),
        "sub" => a.subtract(&b, &ctx),
        "mul" => a.multiply(&b, &ctx),
        "div" => a.divide(&b, &ctx),
        _ => {
            return Err(UnsupportedMathematicsError::new_err(
                "expected add, sub, mul or div",
            ));
        }
    }
    .map_err(map_extension_error)?;
    Ok(extension_data(&result, &symbol))
}

#[pyfunction(name = "extension_power")]
fn py_extension_power(
    modulus: &str,
    value: &str,
    variable: &str,
    exponent: i64,
) -> PyResult<PyExtensionValue> {
    let symbol = selected_variable(variable)?;
    let ctx = EvaluationContext::default();
    let field = selected_extension(modulus, &symbol)?;
    let element = field
        .element(&ctx, selected_polynomial(value, &symbol)?)
        .map_err(map_extension_error)?;
    let result = element
        .pow_signed(exponent, &ctx)
        .map_err(map_extension_error)?;
    Ok(extension_data(&result, &symbol))
}

#[pyfunction(name = "extension_minimal_polynomial")]
fn py_extension_minimal_polynomial(
    modulus: &str,
    value: &str,
    variable: &str,
) -> PyResult<PyPolynomialData> {
    let symbol = selected_variable(variable)?;
    let ctx = EvaluationContext::default();
    let field = selected_extension(modulus, &symbol)?;
    let element = field
        .element(&ctx, selected_polynomial(value, &symbol)?)
        .map_err(map_extension_error)?;
    let minimal = element
        .minimal_polynomial(&ctx)
        .map_err(map_extension_error)?;
    Ok(poly_data(&minimal, &symbol))
}

fn matrix_error(error: MatrixError) -> PyErr {
    match error {
        MatrixError::Evaluation(reason) => map_evaluation_error(reason),
        _ => UnsupportedMathematicsError::new_err(error.to_string()),
    }
}

fn selected_matrix(rows: Vec<Vec<String>>) -> PyResult<ExactMatrix> {
    let parsed = rows
        .iter()
        .map(|row| {
            row.iter()
                .map(|source| selected_scalar(source))
                .collect::<PyResult<Vec<_>>>()
        })
        .collect::<PyResult<Vec<_>>>()?;
    ExactMatrix::new(&EvaluationContext::default(), parsed).map_err(matrix_error)
}

fn matrix_strings(matrix: &ExactMatrix) -> Vec<Vec<String>> {
    matrix
        .rows()
        .iter()
        .map(|row| row.iter().map(ToString::to_string).collect())
        .collect()
}

#[pyfunction(name = "matrix_determinant")]
fn py_matrix_determinant(rows: Vec<Vec<String>>) -> PyResult<String> {
    selected_matrix(rows)?
        .determinant(&EvaluationContext::default())
        .map(|value| value.to_string())
        .map_err(matrix_error)
}

#[pyfunction(name = "matrix_inverse")]
fn py_matrix_inverse(rows: Vec<Vec<String>>) -> PyResult<Option<Vec<Vec<String>>>> {
    selected_matrix(rows)?
        .inverse(&EvaluationContext::default())
        .map(|value| value.as_ref().map(matrix_strings))
        .map_err(matrix_error)
}

#[pyfunction(name = "matrix_rref")]
fn py_matrix_rref(rows: Vec<Vec<String>>) -> PyResult<(Vec<Vec<String>>, Vec<usize>)> {
    let reduced = selected_matrix(rows)?
        .rref(&EvaluationContext::default())
        .map_err(matrix_error)?;
    Ok((
        matrix_strings(reduced.matrix()),
        reduced.pivot_columns().to_vec(),
    ))
}

#[pyfunction(name = "matrix_multiply")]
fn py_matrix_multiply(
    left: Vec<Vec<String>>,
    right: Vec<Vec<String>>,
) -> PyResult<Vec<Vec<String>>> {
    let ctx = EvaluationContext::default();
    let result = selected_matrix(left)?
        .multiply(&selected_matrix(right)?, &ctx)
        .map_err(matrix_error)?;
    Ok(matrix_strings(&result))
}

type PyMatrixSolution = (String, Vec<String>, Vec<Vec<String>>);

#[pyfunction(name = "matrix_solve")]
fn py_matrix_solve(rows: Vec<Vec<String>>, rhs: Vec<String>) -> PyResult<PyMatrixSolution> {
    let rhs = rhs
        .iter()
        .map(|value| selected_scalar(value))
        .collect::<PyResult<Vec<_>>>()?;
    let solution = selected_matrix(rows)?
        .solve(&EvaluationContext::default(), &rhs)
        .map_err(matrix_error)?;
    let result = match solution {
        LinearSystemSolution::Inconsistent => ("inconsistent".to_owned(), Vec::new(), Vec::new()),
        LinearSystemSolution::Unique(values) => (
            "unique".to_owned(),
            values.iter().map(ToString::to_string).collect(),
            Vec::new(),
        ),
        LinearSystemSolution::Infinite {
            particular,
            nullspace_basis,
        } => (
            "infinite".to_owned(),
            particular.iter().map(ToString::to_string).collect(),
            nullspace_basis
                .iter()
                .map(|basis| basis.iter().map(ToString::to_string).collect())
                .collect(),
        ),
    };
    Ok(result)
}

#[pyfunction(name = "gcd")]
fn py_gcd(left: &str, right: &str, variable: &str) -> PyResult<(String, Vec<String>)> {
    let symbol = selected_variable(variable)?;
    let first = selected_polynomial(left, &symbol)?;
    let second = selected_polynomial(right, &symbol)?;
    let result = EvaluationContext::default()
        .gcd(&first, &second)
        .map_err(map_evaluation_error)?;
    Ok(poly_data(&result, &symbol))
}

#[pyfunction(name = "differentiate")]
fn py_differentiate(source: &str, variable: &str) -> PyResult<PyPolynomialData> {
    let symbol = selected_variable(variable)?;
    let polynomial = selected_polynomial(source, &symbol)?;
    let derivative = EvaluationContext::default()
        .differentiate(&polynomial)
        .map_err(map_evaluation_error)?;
    Ok(poly_data(&derivative, &symbol))
}

type PySquareFreeFactor = (PyPolynomialData, usize);
type PySquareFreeResult = (String, Vec<PySquareFreeFactor>);

#[pyfunction(name = "square_free")]
fn py_square_free(source: &str, variable: &str) -> PyResult<PySquareFreeResult> {
    let symbol = selected_variable(variable)?;
    let polynomial = selected_polynomial(source, &symbol)?;
    let result = EvaluationContext::default()
        .square_free_decomposition(&polynomial)
        .map_err(map_evaluation_error)?;
    let factors = result
        .factors()
        .iter()
        .map(|entry| (poly_data(entry.polynomial(), &symbol), entry.multiplicity()))
        .collect();
    Ok((result.unit().to_string(), factors))
}

type PySymbolicStep = (String, String, String, String);
type PySymbolicDerivative = (String, Vec<PySymbolicStep>);

type PyConditionalDerivative = (String, Vec<PySymbolicStep>, Vec<String>);

#[pyfunction(name = "differentiate_expression_real")]
fn py_differentiate_expression_real(
    source: &str,
    variable: &str,
) -> PyResult<PyConditionalDerivative> {
    let symbol = selected_variable(variable)?;
    let expression =
        parse_domain_expression_in_domain(source, ScalarDomain::Real).map_err(map_domain_parse)?;
    let result = EvaluationContext::default()
        .differentiate_domain_expression(&expression, &symbol, ScalarDomain::Real)
        .map_err(map_evaluation_error)?;
    let steps = result
        .steps()
        .iter()
        .map(|step| {
            (
                step.before().to_string(),
                step.derivative().to_string(),
                step.rule().stable_id().to_owned(),
                "derivative_of".to_owned(),
            )
        })
        .collect();
    Ok((
        result.derivative().to_string(),
        steps,
        result.conditions().iter().map(condition_text).collect(),
    ))
}

#[pyfunction(name = "differentiate_expression")]
fn py_differentiate_expression(source: &str, variable: &str) -> PyResult<PySymbolicDerivative> {
    let selected = selected_variable(variable)?;
    let original = checked_expression(source)?;
    let result = EvaluationContext::default()
        .differentiate_expression(&original, &selected)
        .map_err(map_evaluation_error)?;
    let steps = result
        .steps()
        .iter()
        .map(|step| {
            (
                step.before().to_string(),
                step.derivative().to_string(),
                step.rule().stable_id().to_owned(),
                "derivative_of".to_owned(),
            )
        })
        .collect();
    Ok((result.derivative().to_string(), steps))
}

type PyRationalFunctionData = (PyPolynomialData, PyPolynomialData, Vec<PyPolynomialData>);

fn rational_data(value: &RationalFunction, variable: &Symbol) -> PyRationalFunctionData {
    (
        poly_data(value.numerator(), variable),
        poly_data(value.denominator(), variable),
        value
            .excluded_zero_sets()
            .iter()
            .map(|condition| poly_data(condition, variable))
            .collect(),
    )
}

fn selected_rational(
    numerator: &str,
    denominator: &str,
    variable: &Symbol,
) -> PyResult<RationalFunction> {
    let n = selected_polynomial(numerator, variable)?;
    let d = selected_polynomial(denominator, variable)?;
    EvaluationContext::default()
        .rational_function(&n, &d)
        .map_err(map_evaluation_error)
}

fn map_rational_expression(error: RationalExpressionError) -> PyErr {
    match error {
        RationalExpressionError::Evaluation(reason) => map_evaluation_error(reason),
        RationalExpressionError::RationalFunction(_)
        | RationalExpressionError::OtherSymbol
        | RationalExpressionError::UnsupportedExponent
        | RationalExpressionError::UnsupportedFunction
        | RationalExpressionError::ExponentLimitExceeded
        | RationalExpressionError::UnsupportedCondition => {
            UnsupportedMathematicsError::new_err(error.to_string())
        }
    }
}

fn selected_rational_expression(source: &str, variable: &Symbol) -> PyResult<RationalFunction> {
    let parsed = checked_domain(source)?;
    EvaluationContext::default()
        .rational_expression(&parsed, variable)
        .map_err(map_rational_expression)
}

#[pyfunction(name = "rational_simplify")]
fn py_rational_simplify(source: &str, variable: &str) -> PyResult<PyRationalFunctionData> {
    let symbol = selected_variable(variable)?;
    let value = selected_rational_expression(source, &symbol)?;
    Ok(rational_data(&value, &symbol))
}

#[pyfunction(name = "rational_derivative")]
fn py_rational_derivative(source: &str, variable: &str) -> PyResult<PyRationalFunctionData> {
    let symbol = selected_variable(variable)?;
    let value = selected_rational_expression(source, &symbol)?;
    let result = EvaluationContext::default()
        .differentiate_rational_function(&value)
        .map_err(map_evaluation_error)?;
    Ok(rational_data(&result, &symbol))
}

#[pyfunction(name = "rational_value")]
fn py_rational_value(source: &str, variable: &str, at: &str) -> PyResult<String> {
    let symbol = selected_variable(variable)?;
    let value = selected_rational_expression(source, &symbol)?;
    let point = selected_scalar(at)?;
    EvaluationContext::default()
        .evaluate_rational_function(&value, &point)
        .map(|result| result.to_string())
        .map_err(map_evaluation_error)
}

type PyRationalRoots = (String, Vec<String>, Vec<PyPolynomialData>);

#[pyfunction(name = "rational_solve")]
fn py_rational_solve(source: &str, variable: &str) -> PyResult<PyRationalRoots> {
    let symbol = selected_variable(variable)?;
    let parsed = parse_domain_statement(source).map_err(map_domain_parse)?;
    let DomainStatement::Equation { left, right } = parsed else {
        return Err(MathSyntaxError::new_err(
            "expected an equation containing '='",
        ));
    };
    let ctx = EvaluationContext::default();
    let lhs = ctx
        .rational_expression(&left, &symbol)
        .map_err(map_rational_expression)?;
    let rhs = ctx
        .rational_expression(&right, &symbol)
        .map_err(map_rational_expression)?;
    let result = ctx
        .solve_rational_quadratic_equation(&lhs, &rhs)
        .map_err(map_evaluation_error)?;
    let (status, roots) = match result.roots() {
        RationalQuadraticRoots::AllAdmissibleRationals => ("all_admissible".to_owned(), Vec::new()),
        RationalQuadraticRoots::Finite(values) => (
            "finite".to_owned(),
            values.iter().map(ToString::to_string).collect(),
        ),
    };
    let exclusions = result
        .domain_conditions()
        .iter()
        .map(|polynomial| poly_data(polynomial, &symbol))
        .collect();
    Ok((status, roots, exclusions))
}

#[pyfunction(name = "rational_function")]
fn py_rational_function(
    numerator: &str,
    denominator: &str,
    variable: &str,
) -> PyResult<PyRationalFunctionData> {
    let symbol = selected_variable(variable)?;
    Ok(rational_data(
        &selected_rational(numerator, denominator, &symbol)?,
        &symbol,
    ))
}

#[pyfunction(name = "rational_evaluate")]
fn py_rational_evaluate(
    numerator: &str,
    denominator: &str,
    variable: &str,
    at: &str,
) -> PyResult<String> {
    let symbol = selected_variable(variable)?;
    let function = selected_rational(numerator, denominator, &symbol)?;
    let point = selected_scalar(at)?;
    EvaluationContext::default()
        .evaluate_rational_function(&function, &point)
        .map(|value| value.to_string())
        .map_err(map_evaluation_error)
}

#[pyfunction(name = "rational_differentiate")]
fn py_rational_differentiate(
    numerator: &str,
    denominator: &str,
    variable: &str,
) -> PyResult<PyRationalFunctionData> {
    let symbol = selected_variable(variable)?;
    let function = selected_rational(numerator, denominator, &symbol)?;
    let derivative = EvaluationContext::default()
        .differentiate_rational_function(&function)
        .map_err(map_evaluation_error)?;
    Ok(rational_data(&derivative, &symbol))
}

#[pyfunction(name = "rational_operation")]
fn py_rational_operation(
    operation: &str,
    left_numerator: &str,
    left_denominator: &str,
    right_numerator: &str,
    right_denominator: &str,
    variable: &str,
) -> PyResult<PyRationalFunctionData> {
    let symbol = selected_variable(variable)?;
    let left = selected_rational(left_numerator, left_denominator, &symbol)?;
    let right = selected_rational(right_numerator, right_denominator, &symbol)?;
    let context = EvaluationContext::default();
    let result = match operation {
        "add" => context.add_rational_functions(&left, &right),
        "sub" => context.subtract_rational_functions(&left, &right),
        "mul" => context.multiply_rational_functions(&left, &right),
        "div" => context.divide_rational_functions(&left, &right),
        _ => {
            return Err(UnsupportedMathematicsError::new_err(
                "expected add, sub, mul or div",
            ));
        }
    }
    .map_err(map_evaluation_error)?;
    Ok(rational_data(&result, &symbol))
}

#[pyfunction(name = "solve_quadratic")]
fn py_solve_quadratic(source: &str, variable: &str) -> PyResult<(String, Vec<String>)> {
    let symbol = selected_variable(variable)?;
    let polynomial = selected_polynomial(source, &symbol)?;
    let result = EvaluationContext::default()
        .solve_quadratic(&polynomial)
        .map_err(map_evaluation_error)?;
    let (kind, roots) = match result.roots() {
        QuadraticRoots::AllRationals => ("all_rationals".to_owned(), Vec::new()),
        QuadraticRoots::Finite(roots) => (
            "finite".to_owned(),
            roots.iter().map(ToString::to_string).collect(),
        ),
    };
    Ok((kind, roots))
}

#[pyfunction(name = "rational_solve_quadratic")]
fn py_rational_solve_quadratic(
    left_numerator: &str,
    left_denominator: &str,
    right_numerator: &str,
    right_denominator: &str,
    variable: &str,
) -> PyResult<(String, Vec<String>, Vec<PyPolynomialData>)> {
    let symbol = selected_variable(variable)?;
    let lhs = selected_rational(left_numerator, left_denominator, &symbol)?;
    let rhs = selected_rational(right_numerator, right_denominator, &symbol)?;
    let result = EvaluationContext::default()
        .solve_rational_quadratic_equation(&lhs, &rhs)
        .map_err(map_evaluation_error)?;
    let (kind, roots) = match result.roots() {
        RationalQuadraticRoots::AllAdmissibleRationals => ("all_admissible".to_owned(), Vec::new()),
        RationalQuadraticRoots::Finite(roots) => (
            "finite".to_owned(),
            roots.iter().map(ToString::to_string).collect(),
        ),
    };
    let excluded = result
        .domain_conditions()
        .iter()
        .map(|polynomial| poly_data(polynomial, &symbol))
        .collect();
    Ok((kind, roots, excluded))
}

type PyAlgebraicValue = (
    String,
    Option<String>,
    Option<PyPolynomialData>,
    Option<String>,
);
type PyAlgebraicStep = (String, Option<PyPolynomialData>, Option<String>);
type PyAlgebraicResult = (String, Vec<PyAlgebraicValue>, Vec<PyAlgebraicStep>);

fn map_quadratic_field_error(error: QuadraticFieldError) -> PyErr {
    match error {
        QuadraticFieldError::Evaluation(reason) => map_evaluation_error(reason),
        _ => UnsupportedMathematicsError::new_err(error.to_string()),
    }
}

fn selected_quadratic_branch(branch: &str) -> PyResult<QuadraticBranch> {
    match branch {
        "lower_real" => Ok(QuadraticBranch::LowerReal),
        "upper_real" => Ok(QuadraticBranch::UpperReal),
        "negative_imaginary" => Ok(QuadraticBranch::NegativeImaginary),
        "positive_imaginary" => Ok(QuadraticBranch::PositiveImaginary),
        _ => Err(UnsupportedMathematicsError::new_err(
            "invalid quadratic root branch",
        )),
    }
}

fn selected_quadratic_element(
    polynomial: &str,
    variable: &str,
    branch: &str,
    constant: &str,
    coefficient: &str,
) -> PyResult<(QuadraticElement, Symbol)> {
    let ctx = EvaluationContext::default();
    let symbol = selected_variable(variable)?;
    let minimal = selected_polynomial(polynomial, &symbol)?;
    let field = QuadraticField::new(&ctx, minimal, selected_quadratic_branch(branch)?)
        .map_err(map_quadratic_field_error)?;
    let value = QuadraticElement::new(
        &ctx,
        field,
        selected_scalar(constant)?,
        selected_scalar(coefficient)?,
    )
    .map_err(map_quadratic_field_error)?;
    Ok((value, symbol))
}

type PyQuadraticValue = (
    PyPolynomialData,
    String,
    (String, String),
    PyPolynomialData,
    Option<String>,
    (String, String),
);

fn quadratic_value_data(value: &QuadraticElement, symbol: &Symbol) -> PyResult<PyQuadraticValue> {
    let ctx = EvaluationContext::default();
    let minimal = value
        .minimal_polynomial(&ctx)
        .map_err(map_quadratic_field_error)?;
    let selected = value
        .as_exact_root(&ctx)
        .map_err(map_quadratic_field_error)?;
    let trace = value.trace(&ctx).map_err(map_quadratic_field_error)?;
    let norm = value.norm(&ctx).map_err(map_quadratic_field_error)?;
    Ok((
        poly_data(value.field().polynomial(), symbol),
        value.field().branch().stable_id().to_owned(),
        (
            value.constant().to_string(),
            value.coefficient().to_string(),
        ),
        poly_data(&minimal, symbol),
        selected
            .branch()
            .map(|branch| branch.stable_id().to_owned()),
        (trace.to_string(), norm.to_string()),
    ))
}

fn map_residue_error(error: ResidueError) -> PyErr {
    match error {
        ResidueError::Evaluation(reason) => map_evaluation_error(reason),
        _ => UnsupportedMathematicsError::new_err(error.to_string()),
    }
}

type PyResidueData = (PyPolynomialData, PyPolynomialData);

fn residue_data(value: &PolynomialResidue, variable: &Symbol) -> PyResidueData {
    (
        poly_data(value.representative(), variable),
        poly_data(value.modulus(), variable),
    )
}

fn selected_residue(source: &str, modulus: &str, variable: &Symbol) -> PyResult<PolynomialResidue> {
    let ctx = EvaluationContext::default();
    let value = selected_polynomial(source, variable)?;
    let modulus = selected_polynomial(modulus, variable)?;
    PolynomialResidue::new(&ctx, value, modulus).map_err(map_residue_error)
}

#[pyfunction(name = "modular_reduce")]
fn py_modular_reduce(source: &str, modulus: &str, variable: &str) -> PyResult<PyResidueData> {
    let symbol = selected_variable(variable)?;
    let value = selected_residue(source, modulus, &symbol)?;
    Ok(residue_data(&value, &symbol))
}

#[pyfunction(name = "modular_operation")]
fn py_modular_operation(
    operation: &str,
    left: &str,
    right: &str,
    modulus: &str,
    variable: &str,
) -> PyResult<PyResidueData> {
    let symbol = selected_variable(variable)?;
    let a = selected_residue(left, modulus, &symbol)?;
    let b = selected_residue(right, modulus, &symbol)?;
    let ctx = EvaluationContext::default();
    let result = match operation {
        "add" => a.add(&b, &ctx),
        "sub" => a.subtract(&b, &ctx),
        "mul" => a.multiply(&b, &ctx),
        _ => {
            return Err(UnsupportedMathematicsError::new_err(
                "expected add, sub or mul",
            ));
        }
    }
    .map_err(map_residue_error)?;
    Ok(residue_data(&result, &symbol))
}

#[pyfunction(name = "modular_power")]
fn py_modular_power(
    source: &str,
    modulus: &str,
    variable: &str,
    exponent: i64,
) -> PyResult<Option<PyResidueData>> {
    let symbol = selected_variable(variable)?;
    let value = selected_residue(source, modulus, &symbol)?;
    let ctx = EvaluationContext::default();
    let result = value
        .pow_signed(exponent, &ctx)
        .map_err(map_residue_error)?;
    Ok(result.map(|value| residue_data(&value, &symbol)))
}

#[pyfunction(name = "quadratic_value")]
fn py_quadratic_value(
    polynomial: &str,
    variable: &str,
    branch: &str,
    constant: &str,
    coefficient: &str,
) -> PyResult<PyQuadraticValue> {
    let (value, symbol) =
        selected_quadratic_element(polynomial, variable, branch, constant, coefficient)?;
    quadratic_value_data(&value, &symbol)
}

#[pyfunction(name = "quadratic_operation")]
fn py_quadratic_operation(
    operation: &str,
    polynomial: &str,
    variable: &str,
    branch: &str,
    left_coefficients: (&str, &str),
    right_coefficients: (&str, &str),
) -> PyResult<PyQuadraticValue> {
    let (a, b) = left_coefficients;
    let (c, d) = right_coefficients;
    let (left, symbol) = selected_quadratic_element(polynomial, variable, branch, a, b)?;
    let (right, _) = selected_quadratic_element(polynomial, variable, branch, c, d)?;
    let ctx = EvaluationContext::default();
    let result = match operation {
        "add" => left.add(&right, &ctx),
        "sub" => left.subtract(&right, &ctx),
        "mul" => left.multiply(&right, &ctx),
        "div" => left.divide(&right, &ctx),
        _ => {
            return Err(UnsupportedMathematicsError::new_err(
                "expected add, sub, mul or div",
            ));
        }
    }
    .map_err(map_quadratic_field_error)?;
    quadratic_value_data(&result, &symbol)
}

#[pyfunction(name = "quadratic_inverse")]
fn py_quadratic_inverse(
    polynomial: &str,
    variable: &str,
    branch: &str,
    constant: &str,
    coefficient: &str,
) -> PyResult<PyQuadraticValue> {
    let (value, symbol) =
        selected_quadratic_element(polynomial, variable, branch, constant, coefficient)?;
    let inverse = value
        .inverse(&EvaluationContext::default())
        .map_err(map_quadratic_field_error)?;
    quadratic_value_data(&inverse, &symbol)
}

#[pyfunction(name = "algebraic_roots")]
fn py_algebraic_roots(source: &str, variable: &str) -> PyResult<PyAlgebraicResult> {
    let selected = selected_variable(variable)?;
    let polynomial = selected_polynomial(source, &selected)?;
    let result = EvaluationContext::default()
        .algebraic_roots(&polynomial)
        .map_err(map_evaluation_error)?;
    let (kind, roots) = match result.roots() {
        AlgebraicRootSet::AllComplexNumbers => ("all_complex".to_owned(), Vec::new()),
        AlgebraicRootSet::Finite(values) => (
            "finite".to_owned(),
            values
                .iter()
                .map(|value| match value {
                    ExactQuadraticRoot::Rational(rational) => (
                        "rational".to_owned(),
                        Some(rational.to_string()),
                        None,
                        None,
                    ),
                    ExactQuadraticRoot::Algebraic {
                        minimal_polynomial,
                        branch,
                    } => (
                        if matches!(
                            branch,
                            QuadraticBranch::LowerReal | QuadraticBranch::UpperReal
                        ) {
                            "real_quadratic"
                        } else {
                            "complex_quadratic"
                        }
                        .to_owned(),
                        None,
                        Some(poly_data(minimal_polynomial, &selected)),
                        Some(branch.stable_id().to_owned()),
                    ),
                })
                .collect(),
        ),
    };
    let evidence = result
        .evidence()
        .iter()
        .map(|item| match item {
            AlgebraicRootEvidence::MonicNormalization(monic) => (
                item.rule().stable_id().to_owned(),
                Some(poly_data(monic, &selected)),
                None,
            ),
            AlgebraicRootEvidence::Discriminant(value) => (
                item.rule().stable_id().to_owned(),
                None,
                Some(value.to_string()),
            ),
            AlgebraicRootEvidence::Classification(_) => {
                (item.rule().stable_id().to_owned(), None, None)
            }
        })
        .collect();
    Ok((kind, roots, evidence))
}

fn selected_unrestricted_polynomial(
    source: &str,
    variable: &Symbol,
) -> PyResult<RationalPolynomial> {
    let value = checked_domain(source)?;
    if !value.conditions().is_empty() {
        return Err(UnsupportedMathematicsError::new_err(
            "polynomial operations cannot discard source-domain restrictions",
        ));
    }
    EvaluationContext::default()
        .polynomial(value.expression(), variable)
        .map_err(map_evaluation_error)
}

fn selected_polynomial_equation(source: &str, variable: &Symbol) -> PyResult<RationalPolynomial> {
    let statement = parse_domain_statement(source).map_err(map_domain_parse)?;
    let DomainStatement::Equation { left, right } = statement else {
        return Err(MathSyntaxError::new_err(
            "expected an equation containing '='",
        ));
    };
    if !left.conditions().is_empty() || !right.conditions().is_empty() {
        return Err(UnsupportedMathematicsError::new_err(
            "polynomial equation solving cannot discard source-domain restrictions",
        ));
    }
    let ctx = EvaluationContext::default();
    ctx.check_expression(left.expression())
        .map_err(map_evaluation_error)?;
    ctx.check_expression(right.expression())
        .map_err(map_evaluation_error)?;
    let difference = Expr::add([
        left.expression().clone(),
        Expr::mul([Expr::from(-1), right.expression().clone()]),
    ]);
    ctx.polynomial(&difference, variable)
        .map_err(map_evaluation_error)
}

fn map_partial_root_error(error: PartialPolynomialRootError) -> PyErr {
    match error {
        PartialPolynomialRootError::Evaluation(error) => map_evaluation_error(error),
        PartialPolynomialRootError::Factorization(error) => map_factorization_error(error),
        PartialPolynomialRootError::InvalidFactorization(_)
        | PartialPolynomialRootError::IncorrectCertificate => {
            VerificationFailure::new_err(error.to_string())
        }
    }
}

type PyCertifiedRoot = (
    String,
    Option<String>,
    Option<PyPolynomialData>,
    Option<String>,
    usize,
);
type PyPartialRoots = (
    PyPolynomialData,
    String,
    Vec<PyCertifiedRoot>,
    Option<PyPolynomialData>,
    bool,
);

fn checked_partial_roots(
    polynomial: RationalPolynomial,
    variable: &Symbol,
) -> PyResult<PyPartialRoots> {
    let ctx = EvaluationContext::default();
    let result = ctx
        .partial_polynomial_roots(&polynomial)
        .map_err(map_partial_root_error)?;
    if !verify_partial_polynomial_roots(&ctx, &polynomial, &result)
        .map_err(map_partial_root_error)?
    {
        return Err(VerificationFailure::new_err(
            "polynomial root-set certificate failed independent verification",
        ));
    }
    let (kind, roots, unresolved, complete) = match result.zero_set() {
        PolynomialZeroSet::AllComplexNumbers => ("all_complex", Vec::new(), None, true),
        PolynomialZeroSet::Finite {
            roots,
            unresolved_cofactor,
            complete,
        } => {
            let roots = roots
                .iter()
                .map(|entry| {
                    let (kind, rational, minimal, branch) = match entry.root() {
                        ExactQuadraticRoot::Rational(value) => {
                            ("rational", Some(value.to_string()), None, None)
                        }
                        ExactQuadraticRoot::Algebraic {
                            minimal_polynomial,
                            branch,
                        } => (
                            if matches!(
                                branch,
                                QuadraticBranch::LowerReal | QuadraticBranch::UpperReal
                            ) {
                                "real_quadratic"
                            } else {
                                "complex_quadratic"
                            },
                            None,
                            Some(poly_data(minimal_polynomial, variable)),
                            Some(branch.stable_id().to_owned()),
                        ),
                    };
                    (
                        kind.to_owned(),
                        rational,
                        minimal,
                        branch,
                        entry.multiplicity(),
                    )
                })
                .collect();
            (
                "finite",
                roots,
                unresolved_cofactor
                    .as_ref()
                    .map(|cofactor| poly_data(cofactor, variable)),
                *complete,
            )
        }
    };
    Ok((
        poly_data(&polynomial, variable),
        kind.to_owned(),
        roots,
        unresolved,
        complete,
    ))
}

#[pyfunction(name = "polynomial_roots")]
fn py_polynomial_roots(source: &str, variable: &str) -> PyResult<PyPartialRoots> {
    let symbol = selected_variable(variable)?;
    checked_partial_roots(selected_unrestricted_polynomial(source, &symbol)?, &symbol)
}

#[pyfunction(name = "solve_polynomial_equation")]
fn py_solve_polynomial_equation(source: &str, variable: &str) -> PyResult<PyPartialRoots> {
    let symbol = selected_variable(variable)?;
    checked_partial_roots(selected_polynomial_equation(source, &symbol)?, &symbol)
}

fn map_sturm_error(error: SturmCountError) -> PyErr {
    match error {
        SturmCountError::Evaluation(error) => map_evaluation_error(error),
        SturmCountError::Verification(SturmVerificationError::Evaluation(error)) => {
            map_evaluation_error(error)
        }
        SturmCountError::Verification(_) => VerificationFailure::new_err(error.to_string()),
        SturmCountError::RootAtEndpoint => UndefinedAtPointError::new_err(error.to_string()),
        SturmCountError::ZeroPolynomial
        | SturmCountError::NonSquareFree
        | SturmCountError::InvalidInterval => {
            UnsupportedMathematicsError::new_err(error.to_string())
        }
    }
}

fn sturm_sign(sign: &SturmSign) -> &'static str {
    match sign {
        SturmSign::Negative => "negative",
        SturmSign::Zero => "zero",
        SturmSign::Positive => "positive",
    }
}

type PySturmCount = (
    PyPolynomialData,
    (String, String),
    (usize, usize, usize),
    Vec<PyPolynomialData>,
    (Vec<String>, Vec<String>),
);

#[pyfunction(name = "sturm_root_count")]
fn py_sturm_root_count(
    source: &str,
    variable: &str,
    lower: &str,
    upper: &str,
) -> PyResult<PySturmCount> {
    let symbol = explicit_variable(variable)?;
    let poly = selected_unrestricted_polynomial(source, &symbol)?;
    let a = unrestricted_scalar(lower)?;
    let b = unrestricted_scalar(upper)?;
    let ctx = EvaluationContext::default();
    let certificate = ctx
        .count_real_roots_sturm(&poly, &a, &b)
        .map_err(map_sturm_error)?;
    verify_sturm_count(&ctx, &poly, &a, &b, &certificate).map_err(|error| match error {
        SturmVerificationError::Evaluation(error) => map_evaluation_error(error),
        other => VerificationFailure::new_err(other.to_string()),
    })?;
    Ok((
        poly_data(&poly, &symbol),
        (a.to_string(), b.to_string()),
        (
            certificate.root_count(),
            certificate.lower_variations(),
            certificate.upper_variations(),
        ),
        certificate
            .sequence()
            .iter()
            .map(|term| poly_data(term, &symbol))
            .collect(),
        (
            certificate
                .lower_signs()
                .iter()
                .map(|sign| sturm_sign(sign).to_owned())
                .collect(),
            certificate
                .upper_signs()
                .iter()
                .map(|sign| sturm_sign(sign).to_owned())
                .collect(),
        ),
    ))
}

fn map_integration_error(error: IntegrationError) -> PyErr {
    match error {
        IntegrationError::Evaluation(reason) => map_evaluation_error(reason),
        IntegrationError::UnsupportedIntegrand(_) | IntegrationError::RestrictedDomain => {
            UnsupportedMathematicsError::new_err(error.to_string())
        }
        IntegrationError::NoncanonicalConstant
        | IntegrationError::IncorrectDerivative
        | IntegrationError::IncorrectFundamentalTheorem
        | IntegrationError::IncorrectTermwiseValue => {
            VerificationFailure::new_err(error.to_string())
        }
    }
}

#[pyfunction(name = "integrate_polynomial")]
fn py_integrate_polynomial(
    source: &str,
    variable: &str,
) -> PyResult<(PyPolynomialData, PyPolynomialData)> {
    let symbol = selected_variable(variable)?;
    let integrand = checked_domain(source)?;
    let ctx = EvaluationContext::default();
    let result = ctx
        .integrate_domain_expression(&integrand, &symbol)
        .map_err(map_integration_error)?;
    ctx.verify_polynomial_primitive(&result)
        .map_err(map_integration_error)?;
    Ok((
        poly_data(result.integrand(), &symbol),
        poly_data(result.primitive(), &symbol),
    ))
}

type PyDefiniteIntegral = (PyPolynomialData, PyPolynomialData, String, String, String);

#[pyfunction(name = "integrate_polynomial_between")]
fn py_integrate_polynomial_between(
    source: &str,
    variable: &str,
    lower: &str,
    upper: &str,
) -> PyResult<PyDefiniteIntegral> {
    let symbol = selected_variable(variable)?;
    let integrand = checked_domain(source)?;
    let a = selected_scalar(lower)?;
    let b = selected_scalar(upper)?;
    let ctx = EvaluationContext::default();
    let result = ctx
        .integrate_domain_expression_between(&integrand, &symbol, &a, &b)
        .map_err(map_integration_error)?;
    ctx.verify_definite_polynomial_integral(&result)
        .map_err(map_integration_error)?;
    Ok((
        poly_data(result.primitive().integrand(), &symbol),
        poly_data(result.primitive().primitive(), &symbol),
        a.to_string(),
        b.to_string(),
        result.value().to_string(),
    ))
}

fn selected_analytic_domain(domain: &str) -> PyResult<ScalarDomain> {
    match domain {
        "real" => Ok(ScalarDomain::Real),
        "complex" => Ok(ScalarDomain::Complex),
        _ => Err(UnsupportedMathematicsError::new_err(
            "domain must be 'real' or 'complex'",
        )),
    }
}

fn map_analytic_error(error: AnalyticConstantError) -> PyErr {
    match error {
        AnalyticConstantError::Limit(_) => ResourceLimitError::new_err(error.to_string()),
        AnalyticConstantError::Unsupported(_) => {
            UnsupportedMathematicsError::new_err(error.to_string())
        }
        AnalyticConstantError::ContradictedCondition(_)
        | AnalyticConstantError::Definedness(DefinednessError::ZeroDenominator) => {
            UndefinedAtPointError::new_err(error.to_string())
        }
        AnalyticConstantError::Definedness(_) => {
            UnsupportedMathematicsError::new_err(error.to_string())
        }
        AnalyticConstantError::InvalidRulePath => VerificationFailure::new_err(error.to_string()),
    }
}

type PyAnalyticConstant = (String, String, Vec<String>, Option<String>, Vec<usize>);

#[pyfunction(name = "analytic_constant", signature = (source, domain="real"))]
fn py_analytic_constant(source: &str, domain: &str) -> PyResult<PyAnalyticConstant> {
    let domain = selected_analytic_domain(domain)?;
    let parsed = parse_domain_expression_in_domain(source, domain).map_err(map_domain_parse)?;
    let ctx = EvaluationContext::default();
    ctx.check_expression(parsed.expression())
        .map_err(map_evaluation_error)?;
    for condition in parsed.conditions() {
        ctx.check_expression(condition.expression())
            .map_err(map_evaluation_error)?;
    }
    let limits = AnalyticConstantLimits::default();
    match mathematishia_kernel::rewrite_analytic_constant_once(&parsed, domain, limits)
        .map_err(map_analytic_error)?
    {
        AnalyticConstantOutcome::NoRule {
            retained_conditions,
        } => Ok((
            "unchanged".to_owned(),
            parsed.expression().to_string(),
            retained_conditions.iter().map(condition_text).collect(),
            None,
            Vec::new(),
        )),
        AnalyticConstantOutcome::Exact(certificate) => {
            if !verify_analytic_constant_rewrite(&parsed, domain, &certificate, limits)
                .map_err(map_analytic_error)?
            {
                return Err(VerificationFailure::new_err(
                    "analytic rewrite certificate failed independent verification",
                ));
            }
            Ok((
                "exact".to_owned(),
                certificate.result.expression().to_string(),
                domain_conditions(&certificate.result),
                Some(certificate.rule.stable_id().to_owned()),
                certificate.path,
            ))
        }
        AnalyticConstantOutcome::Unsupported(reason) => {
            Err(UnsupportedMathematicsError::new_err(format!("{reason:?}")))
        }
    }
}

fn map_elementary_integration_error(error: ElementaryIntegrationError) -> PyErr {
    match error {
        ElementaryIntegrationError::Evaluation(reason) => map_evaluation_error(reason),
        ElementaryIntegrationError::DerivativeVerification(_)
        | ElementaryIntegrationError::MissingDomainCondition
        | ElementaryIntegrationError::SourceMismatch
        | ElementaryIntegrationError::IncorrectRule
        | ElementaryIntegrationError::IncorrectAffineEvidence
        | ElementaryIntegrationError::IncorrectPrimitive
        | ElementaryIntegrationError::IncorrectConditions
        | ElementaryIntegrationError::IncorrectDerivative
        | ElementaryIntegrationError::IncorrectDerivativeEvidence => {
            VerificationFailure::new_err(error.to_string())
        }
        ElementaryIntegrationError::Definedness(DefinednessError::ZeroDenominator) => {
            UndefinedAtPointError::new_err(error.to_string())
        }
        _ => UnsupportedMathematicsError::new_err(error.to_string()),
    }
}

type PyElementaryIntegral = (String, String, Vec<String>, String, String, String, String);

#[pyfunction(name = "integrate_elementary", signature = (source, variable, domain="real"))]
fn py_integrate_elementary(
    source: &str,
    variable: &str,
    domain: &str,
) -> PyResult<PyElementaryIntegral> {
    let symbol = selected_variable(variable)?;
    let domain = selected_analytic_domain(domain)?;
    let input = parse_domain_expression_in_domain(source, domain).map_err(map_domain_parse)?;
    let ctx = EvaluationContext::default();
    let result = ctx
        .integrate_elementary_affine(&input, &symbol, domain)
        .map_err(map_elementary_integration_error)?;
    ctx.verify_elementary_antiderivative(&input, &symbol, domain, &result)
        .map_err(map_elementary_integration_error)?;
    Ok((
        input.expression().to_string(),
        result.primitive().expression().to_string(),
        result.conditions().iter().map(condition_text).collect(),
        result.rule().stable_id().to_owned(),
        result.input_scale().to_string(),
        result.slope().to_string(),
        result.intercept().to_string(),
    ))
}

fn selected_ambient_variables(names: Vec<String>) -> PyResult<Vec<Symbol>> {
    if names.len() > MultivariateLimits::HARD_LIMITS.max_variables {
        return Err(ResourceLimitError::new_err(
            "ambient ring exceeds the variable limit",
        ));
    }
    names.iter().map(|name| selected_variable(name)).collect()
}

type PyExpansionTerm = (Vec<u32>, String);
type PyExactPolynomialExpansion = (
    String,
    String,
    String,
    Vec<String>,
    Vec<String>,
    Vec<String>,
    Vec<PyExpansionTerm>,
    bool,
    bool,
);

#[pyfunction(name = "expand_polynomial")]
fn py_expand_polynomial(
    source: &str,
    variables: Vec<String>,
) -> PyResult<PyExactPolynomialExpansion> {
    let ring = selected_ambient_variables(variables)?;
    let input = checked_domain(source)?;
    let limits = MultivariateLimits::default();
    let expansion = match expand_polynomial(&input, &ring, limits) {
        PolynomialExpansionOutcome::Exact(expansion) => expansion,
        PolynomialExpansionOutcome::Unsupported(reason) => {
            return Err(UnsupportedMathematicsError::new_err(reason.to_string()));
        }
        PolynomialExpansionOutcome::ResourceLimited(reason) => {
            return Err(ResourceLimitError::new_err(reason.to_string()));
        }
    };
    match verify_polynomial_expansion(&input, &expansion, &ring, limits) {
        Ok(true) => {}
        Ok(false) => {
            return Err(VerificationFailure::new_err(
                "polynomial expansion failed independent verification",
            ));
        }
        Err(error) => return Err(VerificationFailure::new_err(error.to_string())),
    }

    Ok((
        if expansion.expanded().conditions().is_empty() {
            "exact"
        } else {
            "conditional"
        }
        .to_owned(),
        input.expression().to_string(),
        expansion.expanded().expression().to_string(),
        domain_conditions(&input),
        domain_conditions(expansion.expanded()),
        expansion
            .variables()
            .iter()
            .map(ToString::to_string)
            .collect(),
        expansion
            .polynomial()
            .terms()
            .iter()
            .map(|(powers, coefficient)| (powers.clone(), coefficient.to_string()))
            .collect(),
        expansion.complete(),
        expansion.syntactically_unchanged(),
    ))
}

fn map_dispatch_integration_error(error: IntegrationDispatchError) -> PyErr {
    match error {
        IntegrationDispatchError::Evaluation(reason) => map_evaluation_error(reason),
        IntegrationDispatchError::Polynomial(reason) => map_integration_error(reason),
        IntegrationDispatchError::Elementary(reason) => map_elementary_integration_error(reason),
        IntegrationDispatchError::Definedness(DefinednessError::ZeroDenominator) => {
            UndefinedAtPointError::new_err(error.to_string())
        }
        IntegrationDispatchError::Definedness(
            DefinednessError::UnsupportedExponent | DefinednessError::UnsupportedFunction,
        )
        | IntegrationDispatchError::UnsupportedScalarDomain
        | IntegrationDispatchError::UnsupportedAnalyticDefiniteIntegral
        | IntegrationDispatchError::RestrictedDefiniteDomain => {
            UnsupportedMathematicsError::new_err(error.to_string())
        }
        IntegrationDispatchError::Definedness(_) | IntegrationDispatchError::TooManyTerms => {
            ResourceLimitError::new_err(error.to_string())
        }
        IntegrationDispatchError::MissingDomainCondition
        | IntegrationDispatchError::SourceMismatch
        | IntegrationDispatchError::IncorrectEvidence
        | IntegrationDispatchError::IncorrectPrimitive
        | IntegrationDispatchError::IncorrectConditions => {
            VerificationFailure::new_err(error.to_string())
        }
    }
}

fn selected_dispatch_domain(domain: &str) -> PyResult<ScalarDomain> {
    match domain {
        "rational" => Ok(ScalarDomain::Rational),
        "real" => Ok(ScalarDomain::Real),
        "complex" => Ok(ScalarDomain::Complex),
        _ => Err(UnsupportedMathematicsError::new_err(
            "domain must be 'rational', 'real' or 'complex'",
        )),
    }
}

type PyIntegrationTerm = (
    String,
    String,
    String,
    Option<String>,
    Option<(PyPolynomialData, PyPolynomialData)>,
    Option<(String, String, String)>,
    Vec<String>,
    Option<(PyPolynomialData, PyPolynomialData, String, String)>,
);

type PyIntegrationDispatch = (
    String,
    String,
    String,
    String,
    Vec<String>,
    Vec<String>,
    Vec<PyIntegrationTerm>,
);

#[pyfunction(name = "integrate_expression_dispatch", signature = (source, variable, domain="real"))]
fn py_integrate_expression_dispatch(
    source: &str,
    variable: &str,
    domain: &str,
) -> PyResult<PyIntegrationDispatch> {
    let symbol = selected_variable(variable)?;
    let scalar_domain = selected_dispatch_domain(domain)?;
    let parsed =
        parse_domain_expression_in_domain(source, scalar_domain).map_err(map_domain_parse)?;
    let ctx = EvaluationContext::default();
    ctx.check_expression(parsed.expression())
        .map_err(map_evaluation_error)?;
    for condition in parsed.conditions() {
        ctx.check_expression(condition.expression())
            .map_err(map_evaluation_error)?;
    }
    let result = ctx
        .integrate_expression_dispatch(&parsed, &symbol, scalar_domain)
        .map_err(map_dispatch_integration_error)?;
    ctx.verify_dispatched_antiderivative(&parsed, &symbol, scalar_domain, &result)
        .map_err(map_dispatch_integration_error)?;

    let terms = result
        .terms()
        .iter()
        .map(|term| match term {
            IntegrationTermEvidence::Polynomial {
                integrand,
                certificate,
            } => (
                "polynomial".to_owned(),
                integrand.to_string(),
                certificate.primitive().to_expr(&symbol).to_string(),
                None,
                Some((
                    poly_data(certificate.integrand(), &symbol),
                    poly_data(certificate.primitive(), &symbol),
                )),
                None,
                Vec::new(),
                None,
            ),
            IntegrationTermEvidence::Elementary(certificate) => (
                "elementary".to_owned(),
                certificate.source().expression().to_string(),
                certificate.primitive().expression().to_string(),
                Some(certificate.rule().stable_id().to_owned()),
                None,
                Some((
                    certificate.input_scale().to_string(),
                    certificate.slope().to_string(),
                    certificate.intercept().to_string(),
                )),
                certificate
                    .derivative_evidence()
                    .steps()
                    .iter()
                    .map(|step| step.rule().stable_id().to_owned())
                    .collect(),
                None,
            ),
            IntegrationTermEvidence::PolynomialExponential(certificate) => (
                "polynomial_exponential".to_owned(),
                certificate.source().expression().to_string(),
                certificate.primitive().expression().to_string(),
                Some("calculus.integrate_polynomial_exponential".to_owned()),
                None,
                None,
                Vec::new(),
                Some((
                    poly_data(certificate.input_polynomial(), &symbol),
                    poly_data(certificate.primitive_polynomial(), &symbol),
                    certificate.slope().to_string(),
                    certificate.intercept().to_string(),
                )),
            ),
        })
        .collect();

    Ok((
        if result.conditions().is_empty() {
            "exact"
        } else {
            "conditional"
        }
        .to_owned(),
        parsed.expression().to_string(),
        result.primitive().expression().to_string(),
        domain.to_owned(),
        domain_conditions(&parsed),
        result.conditions().iter().map(condition_text).collect(),
        terms,
    ))
}

#[pyfunction]
fn operation_json(request_json: &str) -> String {
    mathema_frontend::operation::parse_and_dispatch(request_json, &EvaluationContext::default())
}

#[pymodule]
fn _native(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(py_expression, m)?)?;
    m.add_function(wrap_pyfunction!(py_domain_expression, m)?)?;
    m.add_function(wrap_pyfunction!(py_domain_equation, m)?)?;
    m.add_function(wrap_pyfunction!(py_substitute_domain, m)?)?;
    m.add_function(wrap_pyfunction!(py_rewrite_domain, m)?)?;
    m.add_function(wrap_pyfunction!(py_expand, m)?)?;
    m.add_function(wrap_pyfunction!(py_solve, m)?)?;
    m.add_function(wrap_pyfunction!(py_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(py_evaluate, m)?)?;
    m.add_function(wrap_pyfunction!(py_divide, m)?)?;
    m.add_function(wrap_pyfunction!(py_gcd, m)?)?;
    m.add_function(wrap_pyfunction!(py_matrix_determinant, m)?)?;
    m.add_function(wrap_pyfunction!(py_matrix_inverse, m)?)?;
    m.add_function(wrap_pyfunction!(py_matrix_rref, m)?)?;
    m.add_function(wrap_pyfunction!(py_matrix_multiply, m)?)?;
    m.add_function(wrap_pyfunction!(py_matrix_solve, m)?)?;
    m.add_function(wrap_pyfunction!(py_factor_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(py_extension_value, m)?)?;
    m.add_function(wrap_pyfunction!(py_extension_operation, m)?)?;
    m.add_function(wrap_pyfunction!(py_extension_power, m)?)?;
    m.add_function(wrap_pyfunction!(py_extension_minimal_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(py_extended_gcd, m)?)?;
    m.add_function(wrap_pyfunction!(py_modular_inverse, m)?)?;
    m.add_function(wrap_pyfunction!(py_differentiate, m)?)?;
    m.add_function(wrap_pyfunction!(py_square_free, m)?)?;
    m.add_function(wrap_pyfunction!(py_differentiate_expression, m)?)?;
    m.add_function(wrap_pyfunction!(py_differentiate_expression_real, m)?)?;
    m.add_function(wrap_pyfunction!(py_rational_function, m)?)?;
    m.add_function(wrap_pyfunction!(py_rational_simplify, m)?)?;
    m.add_function(wrap_pyfunction!(py_rational_derivative, m)?)?;
    m.add_function(wrap_pyfunction!(py_rational_value, m)?)?;
    m.add_function(wrap_pyfunction!(py_rational_solve, m)?)?;
    m.add_function(wrap_pyfunction!(py_rational_evaluate, m)?)?;
    m.add_function(wrap_pyfunction!(py_rational_differentiate, m)?)?;
    m.add_function(wrap_pyfunction!(py_rational_operation, m)?)?;
    m.add_function(wrap_pyfunction!(py_solve_quadratic, m)?)?;
    m.add_function(wrap_pyfunction!(py_algebraic_roots, m)?)?;
    m.add_function(wrap_pyfunction!(py_quadratic_value, m)?)?;
    m.add_function(wrap_pyfunction!(py_modular_reduce, m)?)?;
    m.add_function(wrap_pyfunction!(py_modular_operation, m)?)?;
    m.add_function(wrap_pyfunction!(py_modular_power, m)?)?;
    m.add_function(wrap_pyfunction!(py_quadratic_operation, m)?)?;
    m.add_function(wrap_pyfunction!(py_quadratic_inverse, m)?)?;
    m.add_function(wrap_pyfunction!(py_rational_solve_quadratic, m)?)?;
    m.add_function(wrap_pyfunction!(py_polynomial_roots, m)?)?;
    m.add_function(wrap_pyfunction!(py_solve_polynomial_equation, m)?)?;
    m.add_function(wrap_pyfunction!(py_sturm_root_count, m)?)?;
    m.add_function(wrap_pyfunction!(py_integrate_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(py_integrate_polynomial_between, m)?)?;
    m.add_function(wrap_pyfunction!(py_analytic_constant, m)?)?;
    m.add_function(wrap_pyfunction!(py_integrate_elementary, m)?)?;
    m.add_function(wrap_pyfunction!(py_expand_polynomial, m)?)?;
    m.add_function(wrap_pyfunction!(py_integrate_expression_dispatch, m)?)?;
    m.add_function(wrap_pyfunction!(operation_json, m)?)?;
    advanced_operations::register(m)?;
    checked_results::register(m)?;
    legacy_parity::register(m)?;
    real_analysis::register(m)?;
    m.add("MathSyntaxError", m.py().get_type::<MathSyntaxError>())?;
    m.add(
        "UndefinedAtPointError",
        m.py().get_type::<UndefinedAtPointError>(),
    )?;
    m.add(
        "UnsupportedMathematicsError",
        m.py().get_type::<UnsupportedMathematicsError>(),
    )?;
    m.add(
        "ResourceLimitError",
        m.py().get_type::<ResourceLimitError>(),
    )?;
    m.add(
        "VerificationFailure",
        m.py().get_type::<VerificationFailure>(),
    )?;
    Ok(())
}
