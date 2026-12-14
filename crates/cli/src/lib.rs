//! Command-line entry points for the existing exact Mathematishia kernel.
//!
//! The CLI owns input/output formatting only; mathematical behavior lives in
//! mathema-frontend and mathematishia-kernel.

mod advanced_operations;
mod checked_results;
mod legacy_operations;
mod real_analysis;
mod user_solve;

use std::fmt;
use std::fmt::Write as _;

use mathema::{
    Condition, DomainExpression, Equation, Expr, ExprView, Rational, ScalarDomain, Symbol,
};
use mathema_frontend::{
    DomainStatement, Statement, parse_domain_expression, parse_domain_expression_in_domain,
    parse_domain_statement, parse_expression, parse_statement,
};
use mathematishia_kernel::{
    AlgebraicRootEvidence, AlgebraicRootSet, Assumptions, CertifiedAlgebraicField,
    DomainRewriteOutcome, EvaluationContext, ExactMatrix, ExactQuadraticRoot, LinearSolution,
    LinearSystemSolution, PolynomialResidue, QuadraticBranch, QuadraticElement, QuadraticField,
    QuadraticRoots, RationalFunction, RationalPolynomial, RationalQuadraticRoots,
    VerifiedCondition, rewrite_domain_once, substitute_domain,
};

pub const HELP: &str = "Mathematishia (early exact-math CLI)
Usage:
  mathematishia --version
  mathematishia operation --json  (bounded JSON request from stdin)
  mathematishia expr <EXPRESSION>
  mathematishia domain <EXPRESSION_OR_EQUATION>
  mathematishia subdomain <EXPRESSION> <SYMBOL> <REPLACEMENT>
  mathematishia rewrite <EXPRESSION> [NONZERO_PREMISE ...]
  mathematishia expand <EXPRESSION> [MAX_STEPS]  (distributive rules only)
  mathematishia expandall <EXPRESSION> [VARIABLE ...]  (infer variables if omitted)
  mathematishia isolate <POLYNOMIAL> <VARIABLE> <WIDTH>
  mathematishia rootsfield <POLYNOMIAL> <VARIABLE> <Q|R|C> [--json]
  mathematishia solvefield <EQUATION> <VARIABLE> <Q|R|C> [--json]
  mathematishia natural <EXPRESSION_OR_EQUATION> [VARIABLE] [--json]
  mathematishia naturalv2 <EXPRESSION_OR_EQUATION> [VARIABLE] [--json]
  mathematishia school <OPERATION> ... [--json]
  mathematishia sequence <arithmetic|geometric> <FIRST> <PARAMETER> <TERMS>
  mathematishia sequence difference <FIRST> <INDEX> <TERM>
  mathematishia sequence ratio <FIRST> <SECOND>
  mathematishia solution [--alternatives] <OPERATION> ... [--json]
  mathematishia naturalv3 <INPUT> [VARIABLE] [--json]
  mathematishia groebner <VARIABLES_CSV> <GENERATOR> ...
  mathematishia idealmember <VARIABLES_CSV> <TARGET> <GENERATOR> ...
  mathematishia trig <sin|cos|tan> <PI_COEFFICIENT>
  mathematishia trigzeros <sin|cos>
  mathematishia abssolve <EQUATION> [VARIABLE]
  mathematishia checkcalculus <identity|derivative> <SOURCE> <CANDIDATE> <VARIABLE>
  mathematishia steps <linear|derivative|expand> <SOURCE> <VARIABLE> [--json]
  mathematishia divisiontrace <VARIABLES_CSV> <DIVIDEND> <DIVISORS...> [--json]
  mathematishia solve <EQUATION> <VARIABLE>
  mathematishia solveauto <EQUATION> [VARIABLE]  (defaults to x)
  mathematishia roots <POLYNOMIAL> [VARIABLE]
  mathematishia sturm <POLYNOMIAL> <VARIABLE> <LOWER> <UPPER>
  mathematishia rootbracket <POLYNOMIAL> <VARIABLE> <LOWER> <UPPER> <WIDTH> <MAX_BISECTIONS>
  mathematishia linsystem <VARIABLES_CSV> <EQUATION> ...
  mathematishia mvdivide <VARIABLES_CSV> <DIVIDEND> <DIVISOR> ...
  mathematishia limit <EXPRESSION> <VARIABLE> <POINT> [left|right|two-sided]
  mathematishia inequality <COMPARISON> [VARIABLE]
  mathematishia integrate <EXPRESSION> [VARIABLE]
  mathematishia integrate <POLYNOMIAL> <VARIABLE> <LOWER> <UPPER>
  mathematishia evalexact <EXPRESSION>
  mathematishia solveq <POLYNOMIAL> <VARIABLE>
  mathematishia roots2 <POLYNOMIAL> <VARIABLE>
  mathematishia qvalue <MINPOLY> <BRANCH> <A> <B> <VARIABLE>
  mathematishia qop <add|sub|mul|div> <MINPOLY> <BRANCH> <A> <B> <C> <D> <VARIABLE>
  mathematishia qinv <MINPOLY> <BRANCH> <A> <B> <VARIABLE>
  mathematishia poly <EXPRESSION> <VARIABLE>
  mathematishia eval <POLYNOMIAL> <VARIABLE> <RATIONAL>
  mathematishia divide <DIVIDEND> <DIVISOR> <VARIABLE>
  mathematishia gcd <LEFT> <RIGHT> <VARIABLE>
  mathematishia egcd <LEFT> <RIGHT> <VARIABLE>
  mathematishia modinv <VALUE> <MODULUS> <VARIABLE>
  mathematishia modreduce <VALUE> <MODULUS> <VARIABLE>
  mathematishia modop <add|sub|mul> <A> <B> <MODULUS> <VARIABLE>
  mathematishia modpow <VALUE> <MODULUS> <EXPONENT> <VARIABLE>
  mathematishia diff <POLYNOMIAL> <VARIABLE>
  mathematishia sqfree <POLYNOMIAL> <VARIABLE>
  mathematishia factor <POLYNOMIAL> <VARIABLE>
  mathematishia fieldmin <MINPOLY> <VALUE> <VARIABLE>
  mathematishia fieldpow <MINPOLY> <VALUE> <EXPONENT> <VARIABLE>
  mathematishia fieldop <add|sub|mul|div> <MINPOLY> <LEFT> <RIGHT> <VARIABLE>
  mathematishia matdet <ROWS>
  mathematishia matinv <ROWS>
  mathematishia matrref <ROWS>
  mathematishia matmul <LEFT_ROWS> <RIGHT_ROWS>
  mathematishia matsolve <ROWS> <VECTOR>
  mathematishia diffexpr <EXPRESSION> <VARIABLE>
  mathematishia diffreal <EXPRESSION> <VARIABLE>
  mathematishia rsimplify <EXPRESSION> <VARIABLE>
  mathematishia rdiff <EXPRESSION> <VARIABLE>
  mathematishia reval <EXPRESSION> <VARIABLE> <RATIONAL>
  mathematishia rsolve <EQUATION> <VARIABLE>
  mathematishia rat <NUMERATOR> <DENOMINATOR> <VARIABLE>
  mathematishia rateval <NUMERATOR> <DENOMINATOR> <VARIABLE> <VALUE>
  mathematishia ratdiff <NUMERATOR> <DENOMINATOR> <VARIABLE>
  mathematishia ratsolveq <N1> <D1> <N2> <D2> <VARIABLE>
  mathematishia ratop <add|sub|mul|div> <N1> <D1> <N2> <D2> <VARIABLE>
  mathematishia --help

Examples:
  mathematishia expr '(x+1)^2'
  mathematishia domain '0*x^-1'
  mathematishia domain '0*x^-1=0*y^-1'
  mathematishia subdomain '0*x^-1' x 0
  mathematishia rewrite '(x+1)*(x+1)^-1' 'x+1'
  mathematishia expand '2*(x+3)' 4
  mathematishia expandall '(x+1)^2'
  mathematishia expandall '(x-y)^3' x y
  mathematishia solve '2*x+4=10' x
  mathematishia solveauto 'x^2-2=0'
  mathematishia solveauto '(x^2-1)/(x-1)=3'
  mathematishia roots 'x^3-2'
  mathematishia sturm 'x^2-2' x -2 2
  mathematishia rootbracket 'x^2-2' x 1 2 '1/16' 8
  mathematishia linsystem x,y 'x+y=3' 'x-y=1'
  mathematishia mvdivide x,y 'x*y+1' x y
  mathematishia integrate 'x^2' x 0 2
  mathematishia integrate 'x^2+sin(2*x)' x
  mathematishia evalexact 'sin(0)'
  mathematishia limit '(x^2-1)/(x-1)' x 1
  mathematishia inequality 'x^2-4>0' x
  mathematishia solveq 'x^2-5*x+6' x
  mathematishia roots2 'x^2-2' x
  mathematishia qvalue 'x^2-2' upper_real 1 2 x
  mathematishia qop mul 'x^2+1' positive_imaginary 0 1 0 1 x
  mathematishia poly '(x+1)^2' x
  mathematishia eval 'x^2+1/2' x '1/2'
  mathematishia divide 'x^2-1' 'x-1' x
  mathematishia gcd 'x^2-1' 'x-1' x
  mathematishia egcd 'x^3-1' 'x^2-1' x
  mathematishia modinv x 'x^2+1' x
  mathematishia modop mul x x 'x^2+1' x
  mathematishia diff 'x^3+1/2*x' x
  mathematishia sqfree '2*(x-1)^2*(x+2)^3' x
  mathematishia factor '(x-1)*(x^2+1)' x
  mathematishia fieldmin 'x^3-2' 'x^2' x
  mathematishia fieldpow 'x^3-2' x -1 x
  mathematishia matdet '2,1;5,3'
  mathematishia matsolve '2,1;5,3' '5,13'
  mathematishia diffexpr 'x*y+(x+1)^3' x
  mathematishia diffreal 'tan(log(x))' x
  mathematishia rsimplify '(x^2-1)/(x-1)' x
  mathematishia rsolve '(x^2-1)/(x-1)=3' x
  mathematishia rat 'x^2-1' 'x-1' x
  mathematishia rateval 'x^2-1' 'x-1' x 2
  mathematishia ratdiff '1' 'x-1' x
  mathematishia ratsolveq 'x^2-5*x+6' 'x-2' '0' '1' x

Syntax: integers, exact scalar or symbolic division, identifiers, + - * / ^ ( ) =.
Exact decimals and supported implicit multiplication are accepted.
Rational-expression operations accept one formula. Real comparisons accept <, <=, >, >=, ≤ and ≥.
Limits accept finite rational points and explicit one-sided directions.
Canceled denominator zeros remain excluded. New operations display partial and unsupported
status explicitly; polynomial roots are complex, rational-function roots Q-only.
Expansion uses Q[variables] and preserves inherited domain conditions.
Integration sums use independently checked term certificates and a zero constant.
Append --json to solveauto, roots, expandall, integrate (indefinite), limit, inequality,
evalexact, diffreal, diffexpr, abssolve, trig, trigzeros, groebner or idealmember\nfor the shared versioned result.";

const MAX_DISTRIBUTION_STEPS: usize = 12;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CliErrorKind {
    InvalidInput,
    Unsupported,
    Domain,
    Resource,
    Verification,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CliError {
    kind: CliErrorKind,
    message: String,
}

impl CliError {
    pub const fn kind(&self) -> CliErrorKind {
        self.kind
    }
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for CliError {}

fn problem_error(kind: CliErrorKind, message: impl Into<String>) -> CliError {
    CliError {
        kind,
        message: message.into(),
    }
}

fn invalid(message: impl Into<String>) -> CliError {
    problem_error(CliErrorKind::InvalidInput, message)
}

fn expression(input: &str) -> Result<Expr, CliError> {
    let parsed = parse_expression(input).map_err(|error| invalid(error.to_string()))?;
    EvaluationContext::default()
        .check_expression(&parsed)
        .map_err(|error| invalid(error.to_string()))?;
    Ok(parsed)
}

fn exact_vector(source: &str) -> Result<Vec<Rational>, CliError> {
    if source.trim().is_empty() {
        return Err(invalid("vector cannot be empty"));
    }
    source
        .split(',')
        .map(|entry| scalar(entry.trim()))
        .collect()
}

fn exact_matrix(source: &str) -> Result<ExactMatrix, CliError> {
    if source.trim().is_empty() {
        return Err(invalid("matrix cannot be empty"));
    }
    let rows = source
        .split(';')
        .map(exact_vector)
        .collect::<Result<Vec<_>, _>>()?;
    ExactMatrix::new(&EvaluationContext::default(), rows)
        .map_err(|error| invalid(error.to_string()))
}

fn format_vector(values: &[Rational]) -> String {
    values
        .iter()
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(",")
}

fn format_matrix(matrix: &ExactMatrix) -> String {
    matrix
        .rows()
        .iter()
        .map(|row| format_vector(row))
        .collect::<Vec<_>>()
        .join(";")
}

fn quadratic_branch(input: &str) -> Result<QuadraticBranch, CliError> {
    match input {
        "lower_real" => Ok(QuadraticBranch::LowerReal),
        "upper_real" => Ok(QuadraticBranch::UpperReal),
        "negative_imaginary" => Ok(QuadraticBranch::NegativeImaginary),
        "positive_imaginary" => Ok(QuadraticBranch::PositiveImaginary),
        _ => Err(invalid(
            "expected lower_real, upper_real, negative_imaginary or positive_imaginary",
        )),
    }
}

fn quadratic_element(
    minimal: &str,
    branch: &str,
    a: &str,
    b: &str,
    name: &str,
) -> Result<QuadraticElement, CliError> {
    let ctx = EvaluationContext::default();
    let symbol = variable(name)?;
    let polynomial = polynomial(minimal, &symbol)?;
    let field = QuadraticField::new(&ctx, polynomial, quadratic_branch(branch)?)
        .map_err(|error| invalid(error.to_string()))?;
    QuadraticElement::new(&ctx, field, scalar(a)?, scalar(b)?)
        .map_err(|error| invalid(error.to_string()))
}

fn show_quadratic(value: &QuadraticElement, variable: &Symbol) -> Result<String, CliError> {
    let ctx = EvaluationContext::default();
    let minimal = value
        .minimal_polynomial(&ctx)
        .map_err(|error| invalid(error.to_string()))?;
    let norm = value
        .norm(&ctx)
        .map_err(|error| invalid(error.to_string()))?;
    let trace = value
        .trace(&ctx)
        .map_err(|error| invalid(error.to_string()))?;
    let root = value
        .as_exact_root(&ctx)
        .map_err(|error| invalid(error.to_string()))?;
    Ok(format!(
        "value: {} + ({})*alpha\nfield: {}\nembedding: {}\nminimal_polynomial: {}\nroot_branch: {}\ntrace: {}\nnorm: {}",
        value.constant(),
        value.coefficient(),
        value.field().polynomial().to_expr(variable),
        value.field().branch().stable_id(),
        minimal.to_expr(variable),
        root.branch().map_or("rational", QuadraticBranch::stable_id),
        trace,
        norm,
    ))
}

fn domain_expression(input: &str) -> Result<DomainExpression, CliError> {
    let parsed = parse_domain_expression(input).map_err(|error| invalid(error.to_string()))?;
    check_domain(&parsed)?;
    Ok(parsed)
}

fn condition_text(condition: &Condition) -> String {
    match condition {
        Condition::NonZero(expression) => format!("{expression} != 0"),
        Condition::Positive(expression) => format!("{expression} > 0"),
        Condition::Real(expression) => format!("{expression} in R"),
        Condition::Integer(expression) => format!("{expression} in Z"),
        Condition::InDomain { expression, domain } => {
            format!("{expression} in {domain:?}")
        }
    }
}

fn append_conditions(output: &mut String, conditions: &[Condition]) {
    if conditions.is_empty() {
        output.push_str("\nconditions: none");
    } else {
        for condition in conditions {
            write!(output, "\ncondition: {}", condition_text(condition))
                .expect("writing to a String is infallible");
        }
    }
}

fn check_domain(value: &DomainExpression) -> Result<(), CliError> {
    let context = EvaluationContext::default();
    context
        .check_expression(value.expression())
        .map_err(|error| invalid(error.to_string()))?;
    for condition in value.conditions() {
        context
            .check_expression(condition.expression())
            .map_err(|error| invalid(error.to_string()))?;
    }
    Ok(())
}

fn variable(input: &str) -> Result<Symbol, CliError> {
    let parsed = expression(input)?;
    match parsed.view() {
        ExprView::Symbol(symbol) => Ok(symbol.clone()),
        _ => Err(invalid("expected a single variable name")),
    }
}

fn equation(input: &str) -> Result<Equation, CliError> {
    match parse_statement(input).map_err(|error| invalid(error.to_string()))? {
        Statement::Equation(equation) => Ok(equation),
        Statement::Expression(_) => Err(invalid("expected an equation containing '='")),
    }
}

fn polynomial(input: &str, name: &Symbol) -> Result<RationalPolynomial, CliError> {
    let parsed = expression(input)?;
    EvaluationContext::default()
        .polynomial(&parsed, name)
        .map_err(|error| invalid(error.to_string()))
}

fn rational_function(
    numerator: &str,
    denominator: &str,
    variable: &Symbol,
) -> Result<RationalFunction, CliError> {
    let n = polynomial(numerator, variable)?;
    let d = polynomial(denominator, variable)?;
    EvaluationContext::default()
        .rational_function(&n, &d)
        .map_err(|error| invalid(error.to_string()))
}

fn show_rational(function: &RationalFunction, variable: &Symbol) -> String {
    let mut out = format!(
        "numerator: {}\ndenominator: {}",
        function.numerator().to_expr(variable),
        function.denominator().to_expr(variable)
    );
    if function.excluded_zero_sets().is_empty() {
        out.push_str("\nconditions: none");
    } else {
        for condition in function.excluded_zero_sets() {
            write!(
                &mut out,
                "\ncondition: {} != 0",
                condition.to_expr(variable)
            )
            .expect("writing to a String is infallible");
        }
    }
    out
}

fn scalar(input: &str) -> Result<Rational, CliError> {
    let parsed = expression(input)?;
    match parsed.view() {
        ExprView::Integer(value) => Ok(Rational::from(value.clone())),
        ExprView::Rational(value) => Ok(value.clone()),
        _ => Err(invalid("expected an exact rational number")),
    }
}

fn show_equation(equation: &Equation) -> String {
    format!("{} = {}", equation.left(), equation.right())
}

/// Executes one CLI command without performing I/O.
///
/// This function is deterministic for fixed inputs and is suitable for tests.
/// One additive typed JSON request, using the shared native frontend.
pub fn operation_json(input: &[u8]) -> String {
    mathema_frontend::operation::parse_and_dispatch_bytes(input, &EvaluationContext::default())
}

pub fn run(args: &[&str]) -> Result<String, CliError> {
    match args {
        ["operation", "--json"] => Err(invalid(
            "operation --json reads stdin through the CLI binary",
        )),
        [] | ["--help" | "-h" | "help"] => Ok(HELP.to_owned()),
        ["--version" | "-V"] => Ok(format!("mathematishia {}", env!("CARGO_PKG_VERSION"))),
        [commands @ .., "--json"] => checked_results::json(commands),
        [..] if args.contains(&"--json") => Err(invalid("--json must be the final argument")),
        ["isolate", input, name, width] => checked_results::isolate(input, name, width),
        ["rootsfield" | "solvefield", _, _, _] => checked_results::json(args),
        ["natural" | "naturalv2", _] | ["natural" | "naturalv2", _, _] => {
            checked_results::json(args)
        }
        ["school" | "solution" | "naturalv3" | "sequence", ..] => checked_results::json(args),
        ["divisiontrace", _, _, ..] => checked_results::json(args),
        ["groebner", names, generators @ ..] => advanced_operations::basis(names, generators),
        ["idealmember", names, target, generators @ ..] => {
            advanced_operations::membership(names, generators, target)
        }
        ["trig", function, coefficient] => advanced_operations::trig(function, coefficient),
        ["trigzeros", function] => advanced_operations::trig_zeros(function),
        ["abssolve", source] => advanced_operations::absolute(source, "x"),
        ["abssolve", source, name] => advanced_operations::absolute(source, name),
        ["checkcalculus", relation, source, candidate, name] => {
            advanced_operations::calculus(source, candidate, name, relation)
        }
        ["steps", kind, source, name] => advanced_operations::steps(kind, source, name),
        ["expr", input] => Ok(format!("expression: {}", expression(input)?)),
        ["expandall", input, variables @ ..] => user_solve::expand_all(input, variables),
        ["solveauto" | "inequality", input] if real_analysis::is_comparison(input) => {
            real_analysis::inequality(input, "x")
        }
        ["solve" | "solveauto" | "inequality", input, name]
            if real_analysis::is_comparison(input) =>
        {
            real_analysis::inequality(input, name)
        }
        ["inequality", input] => real_analysis::inequality(input, "x"),
        ["inequality", input, name] => real_analysis::inequality(input, name),
        ["sturm", input, name, lower, upper] => real_analysis::sturm(input, name, lower, upper),
        ["rootbracket", input, name, lower, upper, width, max] => {
            legacy_operations::root_bracket(input, name, lower, upper, width, max)
        }
        ["linsystem", names, equations @ ..] => legacy_operations::linear_system(names, equations),
        ["mvdivide", names, dividend, divisors @ ..] => {
            legacy_operations::multivariate_division(names, dividend, divisors)
        }

        ["limit", input, name, at] => real_analysis::limit(input, name, at, "two-sided"),
        ["limit", input, name, at, direction] => real_analysis::limit(input, name, at, direction),
        ["solveauto", input] => user_solve::solve_auto(input, "x"),
        ["solveauto", input, name] if *name != "--json" => user_solve::solve_auto(input, name),
        ["roots", input] => user_solve::roots(input, "x"),
        ["roots", input, name] if *name != "--json" => user_solve::roots(input, name),
        ["integrate", input] => user_solve::integrate(input, "x", None),
        ["integrate", input, name] if *name != "--json" => user_solve::integrate(input, name, None),
        ["integrate", input, name, lower, upper] => {
            user_solve::integrate(input, name, Some((lower, upper)))
        }
        ["evalexact", input] => user_solve::eval_exact(input),
        ["domain", input] => {
            let parsed =
                parse_domain_statement(input).map_err(|error| invalid(error.to_string()))?;
            match parsed {
                DomainStatement::Expression(value) => {
                    check_domain(&value)?;
                    let mut output = format!("expression: {}", value.expression());
                    append_conditions(&mut output, value.conditions());
                    Ok(output)
                }
                DomainStatement::Equation { left, right } => {
                    check_domain(&left)?;
                    check_domain(&right)?;
                    let mut output =
                        format!("equation: {} = {}", left.expression(), right.expression());
                    for condition in left.conditions() {
                        write!(
                            &mut output,
                            "\nleft condition: {}",
                            condition_text(condition)
                        )
                        .expect("writing to a String is infallible");
                    }
                    for condition in right.conditions() {
                        write!(
                            &mut output,
                            "\nright condition: {}",
                            condition_text(condition)
                        )
                        .expect("writing to a String is infallible");
                    }
                    if left.conditions().is_empty() && right.conditions().is_empty() {
                        output.push_str("\nconditions: none");
                    }
                    Ok(output)
                }
            }
        }
        ["subdomain", input, name, replacement] => {
            let source = domain_expression(input)?;
            let symbol = variable(name)?;
            let replacement = domain_expression(replacement)?;
            let updated = substitute_domain(&source, &symbol, &replacement, 2_048, 256)
                .map_err(|error| invalid(error.to_string()))?;
            let mut output = format!("expression: {}", updated.expression());
            append_conditions(&mut output, updated.conditions());
            Ok(output)
        }
        ["rewrite", input, premises @ ..] => {
            if premises.len() > 32 {
                return Err(invalid("at most 32 nonzero premises are supported"));
            }
            let original = domain_expression(input)?;
            let mut assumptions = Assumptions::new();
            for premise in premises {
                let value = domain_expression(premise)?;
                if !value.conditions().is_empty() {
                    return Err(invalid(
                        "premise expressions must not contain unresolved domain restrictions",
                    ));
                }
                assumptions
                    .add(Condition::NonZero(value.expression().clone()))
                    .map_err(|error| invalid(error.to_string()))?;
            }
            let outcome = rewrite_domain_once(&original, &assumptions)
                .map_err(|error| invalid(error.to_string()))?;
            let mut output = String::new();
            match outcome {
                DomainRewriteOutcome::Applied(rewrite) => {
                    write!(
                        &mut output,
                        "status: applied\nexpression: {}\nrule: {}\nproof_nodes: {}",
                        rewrite.result().expression(),
                        rewrite.rule_id().unwrap_or("unknown"),
                        rewrite.proof().nodes().len(),
                    )
                    .expect("writing to a String is infallible");
                    append_conditions(&mut output, rewrite.result().conditions());
                }
                DomainRewriteOutcome::Blocked(required) => {
                    write!(
                        &mut output,
                        "status: blocked\nexpression: {}",
                        original.expression()
                    )
                    .expect("writing to a String is infallible");
                    append_conditions(&mut output, original.conditions());
                    for condition in required {
                        write!(&mut output, "\nrequired: {}", condition_text(&condition))
                            .expect("writing to a String is infallible");
                    }
                }
                DomainRewriteOutcome::Refuted(condition) => {
                    write!(
                        &mut output,
                        "status: refuted\nexpression: {}\nrefuted: {}",
                        original.expression(),
                        condition_text(&condition),
                    )
                    .expect("writing to a String is infallible");
                    append_conditions(&mut output, original.conditions());
                }
                DomainRewriteOutcome::NotApplicable => {
                    write!(
                        &mut output,
                        "status: unchanged\nexpression: {}",
                        original.expression(),
                    )
                    .expect("writing to a String is infallible");
                    append_conditions(&mut output, original.conditions());
                }
            }
            Ok(output)
        }

        ["expand", input] | ["expand", input, _] => {
            let budget = match args {
                ["expand", _, value] => value
                    .parse::<usize>()
                    .map_err(|_| invalid("MAX_STEPS must be a nonnegative integer"))?,
                _ => 8,
            };
            if budget > MAX_DISTRIBUTION_STEPS {
                return Err(invalid(format!(
                    "MAX_STEPS must not exceed {MAX_DISTRIBUTION_STEPS}"
                )));
            }
            let parsed = expression(input)?;
            let result = EvaluationContext::default()
                .with_distribution_steps(budget)
                .expand(&parsed)
                .map_err(|error| invalid(error.to_string()))?;
            let mut out = format!(
                "result: {}\nsteps: {}\ndistribution_complete: {}\npolynomial_expansion: not certified",
                result.result(),
                result.steps().len(),
                result.is_complete()
            );
            for (index, step) in result.steps().iter().enumerate() {
                write!(
                    &mut out,
                    "\n{}. {} -> {} [{}]",
                    index + 1,
                    step.before(),
                    step.after(),
                    step.rule().stable_id()
                )
                .expect("writing to a String is infallible");
            }
            Ok(out)
        }
        ["roots2", input, name] => {
            let symbol = variable(name)?;
            let poly = polynomial(input, &symbol)?;
            let result = EvaluationContext::default()
                .algebraic_roots(&poly)
                .map_err(|error| invalid(error.to_string()))?;
            let mut out = match result.roots() {
                AlgebraicRootSet::AllComplexNumbers => "roots: all complex numbers".to_owned(),
                AlgebraicRootSet::Finite(values) => format!("roots: {}", values.len()),
            };
            if let AlgebraicRootSet::Finite(values) = result.roots() {
                for (index, root) in values.iter().enumerate() {
                    match root {
                        ExactQuadraticRoot::Rational(value) => {
                            write!(&mut out, "\nroot {}: {value}", index + 1)
                                .expect("writing to String is infallible");
                        }
                        ExactQuadraticRoot::Algebraic {
                            minimal_polynomial,
                            branch,
                        } => {
                            write!(
                                &mut out,
                                "\nroot {}: {} of minimal polynomial {}",
                                index + 1,
                                branch.stable_id(),
                                minimal_polynomial.to_expr(&symbol)
                            )
                            .expect("writing to String is infallible");
                        }
                    }
                }
            }
            write!(&mut out, "\nevidence: {}", result.evidence().len())
                .expect("writing to String is infallible");
            for (index, item) in result.evidence().iter().enumerate() {
                let detail = match item {
                    AlgebraicRootEvidence::MonicNormalization(monic) => {
                        format!(": {}", monic.to_expr(&symbol))
                    }
                    AlgebraicRootEvidence::Discriminant(value) => {
                        format!(": {value}")
                    }
                    AlgebraicRootEvidence::Classification(_) => String::new(),
                };
                write!(
                    &mut out,
                    "\n{}. [{}]{}",
                    index + 1,
                    item.rule().stable_id(),
                    detail
                )
                .expect("writing to String is infallible");
            }
            Ok(out)
        }
        ["solveq", input, name] => {
            let symbol = variable(name)?;
            let poly = polynomial(input, &symbol)?;
            let solved = EvaluationContext::default()
                .solve_quadratic(&poly)
                .map_err(|error| invalid(error.to_string()))?;
            let out = match solved.roots() {
                QuadraticRoots::AllRationals => "rational roots: all rational values".to_owned(),
                QuadraticRoots::Finite(roots) if roots.is_empty() => {
                    "rational roots: none (other roots may exist)".to_owned()
                }
                QuadraticRoots::Finite(roots) => format!(
                    "rational roots: {}",
                    roots
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            };
            Ok(out)
        }
        ["solve", input, name] => {
            let eq = equation(input)?;
            let symbol = variable(name)?;
            let solved = EvaluationContext::default()
                .solve_linear(&eq, &symbol)
                .map_err(|error| invalid(error.to_string()))?;
            let mut out = match solved.solution() {
                LinearSolution::Unique(value) => format!("solution: {symbol} = {value}"),
                LinearSolution::NoSolution => "solution: none in Q".to_owned(),
                LinearSolution::AllRationals => "solution: all rational values".to_owned(),
            };
            write!(&mut out, "\nsteps: {}", solved.steps().len())
                .expect("writing to a String is infallible");
            for (index, step) in solved.steps().iter().enumerate() {
                write!(
                    &mut out,
                    "\n{}. {} -> {} [{}]",
                    index + 1,
                    show_equation(step.before()),
                    show_equation(step.after()),
                    step.rule().stable_id()
                )
                .expect("writing to a String is infallible");
                if let Some(VerifiedCondition::Nonzero(value)) = step.verified_condition() {
                    write!(&mut out, " (verified: {value} != 0)")
                        .expect("writing to a String is infallible");
                }
            }
            Ok(out)
        }
        ["qvalue", minimal, branch, a, b, name] => {
            let value = quadratic_element(minimal, branch, a, b, name)?;
            show_quadratic(&value, &variable(name)?)
        }
        ["qinv", minimal, branch, a, b, name] => {
            let value = quadratic_element(minimal, branch, a, b, name)?;
            let inverse = value
                .inverse(&EvaluationContext::default())
                .map_err(|error| invalid(error.to_string()))?;
            show_quadratic(&inverse, &variable(name)?)
        }
        ["qop", op, minimal, branch, a, b, c, d, name] => {
            let left = quadratic_element(minimal, branch, a, b, name)?;
            let right = quadratic_element(minimal, branch, c, d, name)?;
            let ctx = EvaluationContext::default();
            let result = match *op {
                "add" => left.add(&right, &ctx),
                "sub" => left.subtract(&right, &ctx),
                "mul" => left.multiply(&right, &ctx),
                "div" => left.divide(&right, &ctx),
                _ => return Err(invalid("expected qop add, sub, mul or div")),
            }
            .map_err(|error| invalid(error.to_string()))?;
            show_quadratic(&result, &variable(name)?)
        }
        ["matdet", source] => {
            let ctx = EvaluationContext::default();
            let determinant = exact_matrix(source)?
                .determinant(&ctx)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(format!("determinant: {determinant}"))
        }
        ["matinv", source] => {
            let ctx = EvaluationContext::default();
            let inverse = exact_matrix(source)?
                .inverse(&ctx)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(match inverse {
                Some(matrix) => format!("inverse: {}", format_matrix(&matrix)),
                None => "inverse: none (singular)".to_owned(),
            })
        }
        ["matrref", source] => {
            let ctx = EvaluationContext::default();
            let reduced = exact_matrix(source)?
                .rref(&ctx)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(format!(
                "rref: {}\nrank: {}",
                format_matrix(reduced.matrix()),
                reduced.rank()
            ))
        }
        ["matmul", left, right] => {
            let ctx = EvaluationContext::default();
            let product = exact_matrix(left)?
                .multiply(&exact_matrix(right)?, &ctx)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(format!("product: {}", format_matrix(&product)))
        }
        ["matsolve", source, rhs] => {
            let ctx = EvaluationContext::default();
            let result = exact_matrix(source)?
                .solve(&ctx, &exact_vector(rhs)?)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(match result {
                LinearSystemSolution::Inconsistent => "solution: inconsistent".to_owned(),
                LinearSystemSolution::Unique(value) => {
                    format!("solution: unique\nvalue: {}", format_vector(&value))
                }
                LinearSystemSolution::Infinite {
                    particular,
                    nullspace_basis,
                } => {
                    let mut output = format!(
                        "solution: infinite\nparticular: {}",
                        format_vector(&particular),
                    );
                    for vector in nullspace_basis {
                        write!(&mut output, "\nnullspace: {}", format_vector(&vector))
                            .expect("writing to String is infallible");
                    }
                    output
                }
            })
        }
        ["poly", input, name] => {
            let symbol = variable(name)?;
            let poly = polynomial(input, &symbol)?;
            let degree = poly
                .degree()
                .map_or_else(|| "undefined".to_owned(), |n| n.to_string());
            let coefficients = poly
                .coefficients()
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join(", ");
            Ok(format!(
                "polynomial: {}\ndegree: {degree}\ncoefficients: [{coefficients}]",
                poly.to_expr(&symbol)
            ))
        }
        ["eval", input, name, value] => {
            let symbol = variable(name)?;
            let poly = polynomial(input, &symbol)?;
            let at = scalar(value)?;
            let evaluated = EvaluationContext::default()
                .evaluate_polynomial(&poly, &at)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(format!("value: {evaluated}"))
        }
        ["divide", dividend, divisor, name] => {
            let symbol = variable(name)?;
            let left = polynomial(dividend, &symbol)?;
            let right = polynomial(divisor, &symbol)?;
            let (quotient, remainder) = EvaluationContext::default()
                .divide(&left, &right)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(format!(
                "quotient: {}\nremainder: {}",
                quotient.to_expr(&symbol),
                remainder.to_expr(&symbol)
            ))
        }
        ["factor", input, name] => {
            let symbol = variable(name)?;
            let poly = polynomial(input, &symbol)?;
            let result = EvaluationContext::default()
                .factor_rational_polynomial(&poly)
                .map_err(|error| invalid(error.to_string()))?;
            let mut output = format!(
                "status: {}\nunit: {}",
                if result.is_complete() {
                    "complete"
                } else {
                    "partial"
                },
                result.unit(),
            );
            for factor in result.factors() {
                write!(
                    &mut output,
                    "\nfactor: {} ; multiplicity: {}",
                    factor.polynomial().to_expr(&symbol),
                    factor.multiplicity(),
                )
                .expect("writing to String is infallible");
            }
            for factor in result.unresolved() {
                write!(
                    &mut output,
                    "\nunresolved: {} ; multiplicity: {}",
                    factor.polynomial().to_expr(&symbol),
                    factor.multiplicity(),
                )
                .expect("writing to String is infallible");
            }
            Ok(output)
        }
        ["fieldmin", minimal, value, name] => {
            let symbol = variable(name)?;
            let ctx = EvaluationContext::default();
            let field = CertifiedAlgebraicField::new(&ctx, polynomial(minimal, &symbol)?)
                .map_err(|error| invalid(error.to_string()))?;
            let value = field
                .element(&ctx, polynomial(value, &symbol)?)
                .map_err(|error| invalid(error.to_string()))?;
            let minimal = value
                .minimal_polynomial(&ctx)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(format!(
                "field: {}\nelement: {}\nminimal_polynomial: {}\nverified: true",
                field.modulus().to_expr(&symbol),
                value.coefficients().to_expr(&symbol),
                minimal.to_expr(&symbol),
            ))
        }
        ["fieldpow", minimal, value, exponent, name] => {
            let symbol = variable(name)?;
            let ctx = EvaluationContext::default();
            let power = exponent
                .parse::<i64>()
                .map_err(|_| invalid("invalid signed exponent"))?;
            let field = CertifiedAlgebraicField::new(&ctx, polynomial(minimal, &symbol)?)
                .map_err(|error| invalid(error.to_string()))?;
            let value = field
                .element(&ctx, polynomial(value, &symbol)?)
                .map_err(|error| invalid(error.to_string()))?;
            let result = value
                .pow_signed(power, &ctx)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(format!(
                "element: {}\nfield: {}",
                result.coefficients().to_expr(&symbol),
                field.modulus().to_expr(&symbol),
            ))
        }
        ["fieldop", operation, minimal, left, right, name] => {
            let symbol = variable(name)?;
            let ctx = EvaluationContext::default();
            let field = CertifiedAlgebraicField::new(&ctx, polynomial(minimal, &symbol)?)
                .map_err(|error| invalid(error.to_string()))?;
            let a = field
                .element(&ctx, polynomial(left, &symbol)?)
                .map_err(|error| invalid(error.to_string()))?;
            let b = field
                .element(&ctx, polynomial(right, &symbol)?)
                .map_err(|error| invalid(error.to_string()))?;
            let result = match *operation {
                "add" => a.add(&b, &ctx),
                "sub" => a.subtract(&b, &ctx),
                "mul" => a.multiply(&b, &ctx),
                "div" => a.divide(&b, &ctx),
                _ => return Err(invalid("expected fieldop add, sub, mul or div")),
            }
            .map_err(|error| invalid(error.to_string()))?;
            Ok(format!(
                "element: {}\nfield: {}",
                result.coefficients().to_expr(&symbol),
                field.modulus().to_expr(&symbol),
            ))
        }
        ["gcd", left, right, name] => {
            let symbol = variable(name)?;
            let first = polynomial(left, &symbol)?;
            let second = polynomial(right, &symbol)?;
            Ok(format!(
                "gcd: {}",
                EvaluationContext::default()
                    .gcd(&first, &second)
                    .map_err(|error| invalid(error.to_string()))?
                    .to_expr(&symbol)
            ))
        }
        ["egcd", left, right, name] => {
            let symbol = variable(name)?;
            let first = polynomial(left, &symbol)?;
            let second = polynomial(right, &symbol)?;
            let result = EvaluationContext::default()
                .extended_gcd(&first, &second)
                .map_err(|error| invalid(error.to_string()))?;
            let mut output = format!(
                "gcd: {}\nleft_coefficient: {}\nright_coefficient: {}\ndivisions: {}",
                result.gcd().to_expr(&symbol),
                result.left_coefficient().to_expr(&symbol),
                result.right_coefficient().to_expr(&symbol),
                result.divisions().len(),
            );
            for (index, step) in result.divisions().iter().enumerate() {
                write!(
                    &mut output,
                    "\n{}. {} = ({})*({}) + ({})",
                    index + 1,
                    step.dividend().to_expr(&symbol),
                    step.quotient().to_expr(&symbol),
                    step.divisor().to_expr(&symbol),
                    step.remainder().to_expr(&symbol),
                )
                .expect("writing to String is infallible");
            }
            Ok(output)
        }
        ["modinv", input, modulus, name] => {
            let symbol = variable(name)?;
            let value = polynomial(input, &symbol)?;
            let modulus = polynomial(modulus, &symbol)?;
            let inverse = EvaluationContext::default()
                .inverse_mod_polynomial(&value, &modulus)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(match inverse {
                Some(value) => format!("inverse: {}", value.to_expr(&symbol)),
                None => "inverse: none (noncoprime polynomials)".to_owned(),
            })
        }
        ["modreduce", input, modulus, name] => {
            let symbol = variable(name)?;
            let ctx = EvaluationContext::default();
            let value = PolynomialResidue::new(
                &ctx,
                polynomial(input, &symbol)?,
                polynomial(modulus, &symbol)?,
            )
            .map_err(|error| invalid(error.to_string()))?;
            Ok(format!(
                "residue: {}\nmodulus: {}",
                value.representative().to_expr(&symbol),
                value.modulus().to_expr(&symbol),
            ))
        }
        ["modop", op, left, right, modulus, name] => {
            let symbol = variable(name)?;
            let ctx = EvaluationContext::default();
            let modulus = polynomial(modulus, &symbol)?;
            let left = PolynomialResidue::new(&ctx, polynomial(left, &symbol)?, modulus.clone())
                .map_err(|error| invalid(error.to_string()))?;
            let right = PolynomialResidue::new(&ctx, polynomial(right, &symbol)?, modulus)
                .map_err(|error| invalid(error.to_string()))?;
            let answer = match *op {
                "add" => left.add(&right, &ctx),
                "sub" => left.subtract(&right, &ctx),
                "mul" => left.multiply(&right, &ctx),
                _ => return Err(invalid("expected modop add, sub or mul")),
            }
            .map_err(|error| invalid(error.to_string()))?;
            Ok(format!(
                "residue: {}\nmodulus: {}",
                answer.representative().to_expr(&symbol),
                answer.modulus().to_expr(&symbol),
            ))
        }
        ["modpow", input, modulus, exponent, name] => {
            let symbol = variable(name)?;
            let ctx = EvaluationContext::default();
            let power = exponent
                .parse::<i64>()
                .map_err(|_| invalid("invalid signed exponent"))?;
            let value = PolynomialResidue::new(
                &ctx,
                polynomial(input, &symbol)?,
                polynomial(modulus, &symbol)?,
            )
            .map_err(|error| invalid(error.to_string()))?;
            let Some(answer) = value
                .pow_signed(power, &ctx)
                .map_err(|error| invalid(error.to_string()))?
            else {
                return Ok("residue: undefined (noninvertible element)".to_owned());
            };
            Ok(format!(
                "residue: {}\nmodulus: {}",
                answer.representative().to_expr(&symbol),
                answer.modulus().to_expr(&symbol),
            ))
        }
        ["diff", input, name] => {
            let symbol = variable(name)?;
            let poly = polynomial(input, &symbol)?;
            let derivative = EvaluationContext::default()
                .differentiate(&poly)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(format!("derivative: {}", derivative.to_expr(&symbol)))
        }
        ["sqfree", input, name] => {
            let symbol = variable(name)?;
            let poly = polynomial(input, &symbol)?;
            let decomposition = EvaluationContext::default()
                .square_free_decomposition(&poly)
                .map_err(|error| invalid(error.to_string()))?;
            let mut out = format!("unit: {}", decomposition.unit());
            for entry in decomposition.factors() {
                write!(
                    &mut out,
                    "\nfactor (multiplicity {}): {}",
                    entry.multiplicity(),
                    entry.polynomial().to_expr(&symbol)
                )
                .expect("writing to a String is infallible");
            }
            Ok(out)
        }
        ["diffreal", input, name] => {
            let source = parse_domain_expression_in_domain(input, ScalarDomain::Real)
                .map_err(|error| invalid(error.to_string()))?;
            let symbol = variable(name)?;
            let result = EvaluationContext::default()
                .differentiate_domain_expression(&source, &symbol, ScalarDomain::Real)
                .map_err(|error| invalid(error.to_string()))?;
            let mut out = format!(
                "derivative: {}\nconditions: {}\nsteps: {}",
                result.derivative(),
                result.conditions().len(),
                result.steps().len()
            );
            for condition in result.conditions() {
                write!(&mut out, "\nrequired: {}", condition_text(condition))
                    .expect("writing to String is infallible");
            }
            for (index, step) in result.steps().iter().enumerate() {
                write!(
                    &mut out,
                    "\n{}. d/d{symbol}({}) = {} [{}; derivative_of]",
                    index + 1,
                    step.before(),
                    step.derivative(),
                    step.rule().stable_id()
                )
                .expect("writing to String is infallible");
            }
            Ok(out)
        }
        ["diffexpr", input, name] => {
            let original = expression(input)?;
            let symbol = variable(name)?;
            let result = EvaluationContext::default()
                .differentiate_expression(&original, &symbol)
                .map_err(|error| invalid(error.to_string()))?;
            let mut out = format!(
                "derivative: {}\nsteps: {}",
                result.derivative(),
                result.steps().len()
            );
            for (index, step) in result.steps().iter().enumerate() {
                write!(
                    &mut out,
                    "\n{}. d/d{symbol}({}) = {} [{}; derivative_of]",
                    index + 1,
                    step.before(),
                    step.derivative(),
                    step.rule().stable_id()
                )
                .expect("writing to a String is infallible");
            }
            Ok(out)
        }
        ["rsimplify", input, name] => {
            let symbol = variable(name)?;
            let source = domain_expression(input)?;
            let result = EvaluationContext::default()
                .rational_expression(&source, &symbol)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(show_rational(&result, &symbol))
        }
        ["rdiff", input, name] => {
            let symbol = variable(name)?;
            let source = domain_expression(input)?;
            let ctx = EvaluationContext::default();
            let function = ctx
                .rational_expression(&source, &symbol)
                .map_err(|error| invalid(error.to_string()))?;
            let derivative = ctx
                .differentiate_rational_function(&function)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(show_rational(&derivative, &symbol))
        }
        ["reval", input, name, at] => {
            let symbol = variable(name)?;
            let source = domain_expression(input)?;
            let value = scalar(at)?;
            let ctx = EvaluationContext::default();
            let function = ctx
                .rational_expression(&source, &symbol)
                .map_err(|error| invalid(error.to_string()))?;
            let answer = ctx
                .evaluate_rational_function(&function, &value)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(format!("value: {answer}"))
        }
        ["rsolve", input, name] => {
            let symbol = variable(name)?;
            let parsed =
                parse_domain_statement(input).map_err(|error| invalid(error.to_string()))?;
            let DomainStatement::Equation { left, right } = parsed else {
                return Err(invalid("expected an equation containing '='"));
            };
            check_domain(&left)?;
            check_domain(&right)?;
            let ctx = EvaluationContext::default();
            let left = ctx
                .rational_expression(&left, &symbol)
                .map_err(|error| invalid(error.to_string()))?;
            let right = ctx
                .rational_expression(&right, &symbol)
                .map_err(|error| invalid(error.to_string()))?;
            let result = ctx
                .solve_rational_quadratic_equation(&left, &right)
                .map_err(|error| invalid(error.to_string()))?;
            let mut output = match result.roots() {
                RationalQuadraticRoots::AllAdmissibleRationals => {
                    "rational roots: all admissible rationals".to_owned()
                }
                RationalQuadraticRoots::Finite(roots) if roots.is_empty() => {
                    "rational roots: none (other roots may exist)".to_owned()
                }
                RationalQuadraticRoots::Finite(roots) => format!(
                    "rational roots: {}",
                    roots
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            };
            if result.domain_conditions().is_empty() {
                output.push_str("\nconditions: none");
            } else {
                for condition in result.domain_conditions() {
                    write!(
                        &mut output,
                        "\ncondition: {} != 0",
                        condition.to_expr(&symbol)
                    )
                    .expect("writing to a String is infallible");
                }
            }
            Ok(output)
        }
        ["rat", numerator, denominator, name] => {
            let symbol = variable(name)?;
            let result = rational_function(numerator, denominator, &symbol)?;
            Ok(show_rational(&result, &symbol))
        }
        ["rateval", numerator, denominator, name, value] => {
            let symbol = variable(name)?;
            let f = rational_function(numerator, denominator, &symbol)?;
            let at = scalar(value)?;
            let answer = EvaluationContext::default()
                .evaluate_rational_function(&f, &at)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(format!("value: {answer}"))
        }
        ["ratdiff", numerator, denominator, name] => {
            let symbol = variable(name)?;
            let f = rational_function(numerator, denominator, &symbol)?;
            let derivative = EvaluationContext::default()
                .differentiate_rational_function(&f)
                .map_err(|error| invalid(error.to_string()))?;
            Ok(show_rational(&derivative, &symbol))
        }
        ["ratsolveq", n1, d1, n2, d2, name] => {
            let symbol = variable(name)?;
            let lhs = rational_function(n1, d1, &symbol)?;
            let rhs = rational_function(n2, d2, &symbol)?;
            let result = EvaluationContext::default()
                .solve_rational_quadratic_equation(&lhs, &rhs)
                .map_err(|error| invalid(error.to_string()))?;
            let mut out = match result.roots() {
                RationalQuadraticRoots::AllAdmissibleRationals => {
                    "rational roots: all admissible rationals".to_owned()
                }
                RationalQuadraticRoots::Finite(roots) if roots.is_empty() => {
                    "rational roots: none (other roots may exist)".to_owned()
                }
                RationalQuadraticRoots::Finite(roots) => format!(
                    "rational roots: {}",
                    roots
                        .iter()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            };
            if result.domain_conditions().is_empty() {
                out.push_str("\nconditions: none");
            } else {
                for condition in result.domain_conditions() {
                    write!(&mut out, "\ncondition: {} != 0", condition.to_expr(&symbol))
                        .expect("writing to a String is infallible");
                }
            }
            Ok(out)
        }
        ["ratop", operation, n1, d1, n2, d2, name] => {
            let symbol = variable(name)?;
            let lhs = rational_function(n1, d1, &symbol)?;
            let rhs = rational_function(n2, d2, &symbol)?;
            let ctx = EvaluationContext::default();
            let result = match *operation {
                "add" => ctx.add_rational_functions(&lhs, &rhs),
                "sub" => ctx.subtract_rational_functions(&lhs, &rhs),
                "mul" => ctx.multiply_rational_functions(&lhs, &rhs),
                "div" => ctx.divide_rational_functions(&lhs, &rhs),
                _ => return Err(invalid("expected ratop add, sub, mul or div")),
            }
            .map_err(|error| invalid(error.to_string()))?;
            Ok(show_rational(&result, &symbol))
        }
        _ => Err(invalid("invalid command or argument count; use --help")),
    }
}
