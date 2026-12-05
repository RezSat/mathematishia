//! Opt-in natural input. These adapters do not change the legacy parser.
//!
//! Angles: sin/cos/tan(signed integer coefficient times pi or π, optionally
//! divided by a positive integer). Multiplication before pi may be implicit.
//! Equations: one outer abs(...) or |...| per side, with total rational-affine
//! operands in one named real variable. At least one side must contain abs.
//! Nested bars, general function composition and radicals are not admitted.

use mathema::{DefinednessError, Integer, Rational, ScalarDomain, Symbol};
use mathematishia_kernel::{
    AbsoluteAffine, AbsoluteEquation, AbsoluteEquationError, AbsoluteEquationResult,
    AbsoluteExpression, EvaluationContext, EvaluationError, PiMultiple, ProblemRequest,
    ProblemStatement, SpecialAngleCertificate, TrigError, TrigFunction, TrigLimits,
    evaluate_special_angle, solve_absolute_equation, verify_absolute_equation,
    verify_special_angle,
};

use crate::advanced::AdvancedError;
use crate::problem::{self, RequestError};
use crate::{DomainParseError, TokenKind, tokenize};

const MAX_BYTES: usize = 4096;
const MAX_TOKENS: usize = 128;
const MAX_LITERAL_DIGITS: usize = 64;

/// A frontend-local request, ready for the checked real-domain kernel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NaturalRequest {
    SpecialAngle {
        function: TrigFunction,
        angle: PiMultiple,
    },
    AbsoluteEquation(Box<AbsoluteEquation>),
}

/// An exact checked outcome. A tangent pole remains explicitly undefined.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NaturalOutcome {
    SpecialAngle(Box<SpecialAngleCertificate>),
    AbsoluteEquation(AbsoluteEquationResult),
}

fn invalid(message: &'static str) -> AdvancedError {
    AdvancedError::Input(RequestError::Invalid(message))
}

fn unsupported(message: &'static str) -> AdvancedError {
    AdvancedError::Unsupported(message.into())
}

fn domain(message: &'static str) -> AdvancedError {
    AdvancedError::Domain(message.into())
}

fn resource() -> AdvancedError {
    AdvancedError::Resource("natural v1 input limit exceeded".into())
}

fn evaluation(error: EvaluationError) -> AdvancedError {
    match error {
        EvaluationError::Limit(_) => AdvancedError::Resource(error.to_string()),
        EvaluationError::DivisionByZero => domain("division by zero"),
        _ => AdvancedError::Unsupported(error.to_string()),
    }
}

fn request_error(error: RequestError) -> AdvancedError {
    match error {
        RequestError::Evaluation(error) => evaluation(error),
        RequestError::Parse(DomainParseError::Domain(DefinednessError::ZeroDenominator)) => {
            domain("division by zero")
        }
        RequestError::Parse(DomainParseError::Domain(
            DefinednessError::NodeLimitExceeded | DefinednessError::ConditionLimitExceeded,
        )) => resource(),
        RequestError::Unsupported(message) => unsupported(message),
        _ => AdvancedError::Input(error),
    }
}

fn tokens(input: &str) -> Result<Vec<TokenKind<'_>>, AdvancedError> {
    let tokens = tokenize(input).map_err(|error| RequestError::Parse(error.into()))?;
    if tokens.len() > MAX_TOKENS
        || tokens.iter().any(|token| match token.kind {
            TokenKind::Integer(digits) | TokenKind::Decimal(digits) => {
                digits.len() > MAX_LITERAL_DIGITS
            }
            _ => false,
        })
    {
        return Err(resource());
    }
    Ok(tokens
        .into_iter()
        .filter_map(|token| (token.kind != TokenKind::End).then_some(token.kind))
        .collect())
}

fn integer(digits: &str) -> Result<Integer, AdvancedError> {
    digits.parse().map_err(|_| invalid("invalid angle integer"))
}

fn angle(context: &EvaluationContext, argument: &str) -> Result<PiMultiple, AdvancedError> {
    use TokenKind::{Identifier, Integer as Digits, Minus, Plus, Slash, Star};

    let tokens = tokens(argument)?;
    let (negative, rest) = match tokens.as_slice() {
        [Minus, rest @ ..] => (true, rest),
        [Plus, rest @ ..] => (false, rest),
        rest => (false, rest),
    };
    let (numerator, rest) = match rest {
        [Digits(digits), Star, rest @ ..] | [Digits(digits), rest @ ..] => (*digits, rest),
        rest => ("1", rest),
    };
    let denominator = match rest {
        [Identifier("pi" | "π")] => "1",
        [Identifier("pi" | "π"), Slash, Digits(digits)] => *digits,
        _ => {
            return Err(unsupported(
                "expected a signed integer multiple of pi[/integer]",
            ));
        }
    };
    let numerator = integer(numerator)?;
    let numerator = if negative { -numerator } else { numerator };
    let coefficient = Rational::new(numerator, integer(denominator)?)
        .map_err(|_| domain("angle denominator must not be zero"))?;
    context.check_rational(&coefficient).map_err(evaluation)?;
    Ok(PiMultiple::new(coefficient))
}

fn affine(
    context: &EvaluationContext,
    source: &str,
    variable: &Symbol,
) -> Result<AbsoluteAffine, AdvancedError> {
    let tokens = tokens(source)?;
    for token in &tokens {
        match token {
            TokenKind::Identifier(name) if *name == variable.name() => {}
            TokenKind::Identifier(_) | TokenKind::Caret => {
                return Err(unsupported(
                    "expected rational-affine input in the named variable",
                ));
            }
            _ => {}
        }
    }
    if tokens.windows(3).any(|window| {
        matches!(
            window,
            [
                TokenKind::Slash,
                TokenKind::Integer(_) | TokenKind::Decimal(_),
                TokenKind::Identifier(_) | TokenKind::LeftParen
            ]
        )
    }) {
        return Err(invalid("ambiguous implicit multiplication after division"));
    }
    let parsed = problem::source(source, ScalarDomain::Real).map_err(request_error)?;
    if !parsed.conditions().is_empty() {
        return Err(domain(
            "absolute equations cannot discard source restrictions",
        ));
    }
    let polynomial = context
        .polynomial(parsed.expression(), variable)
        .map_err(evaluation)?;
    if polynomial.degree().is_some_and(|degree| degree > 1) {
        return Err(unsupported("absolute-value operands must be affine"));
    }
    let coefficient = |index| {
        polynomial
            .coefficients()
            .get(index)
            .cloned()
            .unwrap_or_else(|| Rational::from(Integer::zero()))
    };
    Ok(AbsoluteAffine {
        slope: coefficient(1),
        constant: coefficient(0),
    })
}

fn side(
    context: &EvaluationContext,
    source: &str,
    variable: &Symbol,
) -> Result<AbsoluteExpression, AdvancedError> {
    let source = source.trim();
    let (operand, absolute) = if let Some(rest) = source.strip_prefix('|') {
        (
            rest.strip_suffix('|')
                .ok_or_else(|| invalid("unclosed absolute-value bar"))?,
            true,
        )
    } else if let Some(rest) = source.strip_prefix("abs") {
        let rest = rest.trim_start();
        (
            rest.strip_prefix('(')
                .and_then(|inner| inner.strip_suffix(')'))
                .ok_or_else(|| invalid("expected abs(...)"))?,
            true,
        )
    } else {
        (source, false)
    };
    if operand.contains('|') {
        return Err(invalid("nested or unmatched absolute-value bars"));
    }
    let base = affine(context, operand, variable)?;
    let layers = if absolute {
        vec![AbsoluteAffine {
            slope: Rational::from(Integer::from(1)),
            constant: Rational::from(Integer::zero()),
        }]
    } else {
        Vec::new()
    };
    Ok(AbsoluteExpression {
        variable: variable.clone(),
        base,
        layers,
    })
}

/// Parse only natural grammar v1; never fall back to legacy symbol semantics.
/// The variable argument is used only for equations.
pub fn parse_v1(
    context: &EvaluationContext,
    source: &str,
    variable: &str,
) -> Result<NaturalRequest, AdvancedError> {
    if source.len() > MAX_BYTES || variable.len() > MAX_LITERAL_DIGITS {
        return Err(resource());
    }
    let source = source.trim();
    if let Some((left, right)) = source.split_once('=') {
        if right.contains('=') {
            return Err(invalid("expected exactly one equality"));
        }
        let variable = problem::variable(context, variable).map_err(request_error)?;
        if matches!(
            variable.name(),
            "pi" | "π" | "abs" | "sqrt" | "sin" | "cos" | "tan"
        ) {
            return Err(invalid("reserved natural v1 variable"));
        }
        let left = side(context, left, &variable)?;
        let right = side(context, right, &variable)?;
        if left.layers.is_empty() && right.layers.is_empty() {
            return Err(unsupported("expected at least one absolute-value operand"));
        }
        return Ok(NaturalRequest::AbsoluteEquation(Box::new(
            AbsoluteEquation {
                domain: ScalarDomain::Real,
                left,
                right,
            },
        )));
    }
    let (name, argument) = source
        .split_once('(')
        .ok_or_else(|| invalid("expected a natural v1 call or equation"))?;
    let argument = argument
        .strip_suffix(')')
        .ok_or_else(|| invalid("expected a closing parenthesis"))?;
    let function = match name.trim() {
        "sin" => TrigFunction::Sin,
        "cos" => TrigFunction::Cos,
        "tan" => TrigFunction::Tan,
        "sqrt" => {
            let kinds = tokens(argument)?;
            if kinds
                .iter()
                .any(|kind| matches!(kind, TokenKind::Identifier(_) | TokenKind::Caret))
            {
                return Err(unsupported(
                    "square roots require a checked rational argument",
                ));
            }
            let value = problem::scalar(context, argument).map_err(request_error)?;
            if value.numerator() < &Integer::zero() {
                return Err(domain("negative square root is undefined over the reals"));
            }
            return Err(unsupported(
                "principal rational square root dispatch is not admitted",
            ));
        }
        _ => {
            return Err(unsupported(
                "expected sin, cos, tan or an absolute equation",
            ));
        }
    };
    Ok(NaturalRequest::SpecialAngle {
        function,
        angle: angle(context, argument)?,
    })
}

/// Parse opt-in school notation into an existing checked-kernel request.
///
/// Bare equations select real source-bound solving; comparisons select the
/// real inequality operation. Bare expressions and `evaluate:` select exact
/// evaluation. The other explicit prefixes are `solve:`, `expand:`,
/// `differentiate:` and `integrate:`. No operation is inferred from prose.
/// Existing pi-angle and affine absolute equation requests retain their v1
/// meanings. Admission is not a promise that the kernel can solve the request.
pub fn parse_v2(
    context: &EvaluationContext,
    source: &str,
    variable: &str,
) -> Result<ProblemRequest, AdvancedError> {
    if source.len() > MAX_BYTES || variable.len() > MAX_LITERAL_DIGITS {
        return Err(resource());
    }
    let variable = problem::variable(context, variable).map_err(request_error)?;
    if matches!(
        variable.name(),
        "pi" | "π" | "abs" | "sqrt" | "log" | "ln" | "sin" | "cos" | "tan" | "exp"
    ) {
        return Err(invalid("reserved natural variable"));
    }
    let normalized: String = source
        .chars()
        .map(|c| match c {
            '−' => '-',
            '×' => '*',
            '÷' => '/',
            _ => c,
        })
        .collect();
    let (operation, input) = match normalized.split_once(':') {
        Some((operation, input)) => (operation.trim(), input.trim()),
        None => ("", normalized.trim()),
    };
    if input.is_empty() || input.contains(':') {
        return Err(invalid("expected one natural expression or relation"));
    }
    if !matches!(
        operation,
        "" | "solve" | "evaluate" | "expand" | "differentiate" | "integrate"
    ) {
        return Err(unsupported("unknown explicit natural operation"));
    }
    // Bars are only parsed by the existing absolute-equation adapter. Replacing
    // them with spaces here counts the whole input without lowering it.
    let lexical = input.replace('|', " ");
    let kinds = school_tokens(&lexical)?;
    let relation = kinds.iter().any(|kind| {
        matches!(
            kind,
            TokenKind::Equal
                | TokenKind::Less
                | TokenKind::LessOrEqual
                | TokenKind::Greater
                | TokenKind::GreaterOrEqual
        )
    });
    let comparison = kinds.iter().any(|kind| {
        matches!(
            kind,
            TokenKind::Less
                | TokenKind::LessOrEqual
                | TokenKind::Greater
                | TokenKind::GreaterOrEqual
        )
    });
    let absolute = input.contains('|') || kinds.contains(&TokenKind::Identifier("abs"));
    let pi = kinds
        .iter()
        .any(|kind| matches!(kind, TokenKind::Identifier("pi" | "π")));
    let radical = kinds.contains(&TokenKind::Identifier("sqrt"));
    let v1 = absolute || pi || radical;
    validate_school_tokens(&kinds, variable.name(), v1)?;

    if relation && !matches!(operation, "" | "solve") {
        return Err(invalid("expression operation cannot consume a relation"));
    }
    if operation == "solve" && !relation {
        return Err(invalid("solve requires an equation or comparison"));
    }
    if v1 {
        if absolute && !matches!(operation, "" | "solve") {
            return Err(unsupported("only affine absolute equations are admitted"));
        }
        if !absolute && !matches!(operation, "" | "evaluate") {
            return Err(unsupported("this function operation is not admitted"));
        }
        return problem::request(context, &["natural", input, variable.name()])
            .map_err(school_request_error);
    }
    let name = variable.name();
    let request = if comparison {
        problem::request(context, &["inequality", input, name])
    } else if relation {
        problem::request(context, &["solvefield", input, name, "R"])
    } else {
        match operation {
            "expand" => problem::request(context, &["expandall", input, name]),
            "differentiate" => problem::request(context, &["diffreal", input, name]),
            "integrate" => problem::request(context, &["integrate", input, name]),
            _ => problem::request(context, &["evalexact", input]),
        }
    }
    .map_err(school_request_error)?;
    match &request.statement {
        ProblemStatement::Expression(source) => {
            context
                .check_expression(source.expression())
                .map_err(evaluation)?;
        }
        ProblemStatement::SourceEquation { left, right }
        | ProblemStatement::Comparison { left, right, .. } => {
            context
                .check_expression(left.expression())
                .map_err(evaluation)?;
            context
                .check_expression(right.expression())
                .map_err(evaluation)?;
        }
        _ => {}
    }
    Ok(request)
}

fn school_request_error(error: RequestError) -> AdvancedError {
    match error {
        RequestError::Advanced(error) => *error,
        RequestError::Parse(DomainParseError::Domain(
            DefinednessError::UnsupportedExponent | DefinednessError::UnsupportedFunction,
        )) => unsupported("function or exponent semantics are not admitted"),
        RequestError::Parse(DomainParseError::Syntax(error))
            if matches!(
                error.kind(),
                crate::ParseErrorKind::InputLimitExceeded
                    | crate::ParseErrorKind::TokenLimitExceeded
                    | crate::ParseErrorKind::NestingLimitExceeded
                    | crate::ParseErrorKind::DecimalDigitLimitExceeded
            ) =>
        {
            resource()
        }
        error => request_error(error),
    }
}

fn school_tokens(input: &str) -> Result<Vec<TokenKind<'_>>, AdvancedError> {
    let tokens = crate::tokenize_with_comparisons(input, true)
        .map_err(|error| school_request_error(RequestError::Parse(error.into())))?;
    if tokens.len() > MAX_TOKENS
        || tokens.iter().any(|token| match token.kind {
            TokenKind::Integer(digits) | TokenKind::Decimal(digits) => {
                digits.len() > MAX_LITERAL_DIGITS
            }
            _ => false,
        })
    {
        return Err(resource());
    }
    Ok(tokens
        .into_iter()
        .filter_map(|token| (token.kind != TokenKind::End).then_some(token.kind))
        .collect())
}

const MAX_SCHOOL_NESTING: usize = 32;

fn validate_school_tokens(
    kinds: &[TokenKind<'_>],
    variable: &str,
    v1: bool,
) -> Result<(), AdvancedError> {
    validate_school_tokens_mode(kinds, variable, v1, false)
}

fn validate_school_tokens_mode(
    kinds: &[TokenKind<'_>],
    variable: &str,
    v1: bool,
    allow_log: bool,
) -> Result<(), AdvancedError> {
    use TokenKind::*;

    // Each parenthesis level has its own multiplicative term. After division
    // or a power, require an explicit product until a binary sum or relation.
    // In particular 1/2x, 1/-2x, and 1/(2)(x) are not silently interpreted.
    let mut explicit = vec![false];
    let mut previous = End;
    for (index, &kind) in kinds.iter().enumerate() {
        if let Identifier(name) = kind {
            let call = kinds.get(index + 1) == Some(&LeftParen);
            match name {
                "log" if allow_log && call => {}
                "log" | "ln" => return Err(unsupported("logarithm admission is gated")),
                "sin" | "cos" | "tan" | "exp" if call => {}
                "sqrt" | "abs" if v1 && call => {}
                "pi" | "π" if v1 && !call => {}
                name if name == variable && !call => {}
                _ => return Err(unsupported("unknown or ambiguous natural identifier")),
            }
        }
        let implicit = matches!(
            (previous, kind),
            (Integer(_) | Decimal(_), Identifier(_) | LeftParen) | (RightParen, LeftParen)
        );
        if implicit && explicit.last() == Some(&true) {
            return Err(invalid("ambiguous juxtaposition after division or power"));
        }
        match kind {
            LeftParen => {
                if explicit.len() > MAX_SCHOOL_NESTING {
                    return Err(resource());
                }
                explicit.push(false);
            }
            RightParen => {
                if explicit.len() == 1 {
                    return Err(invalid("unmatched closing parenthesis"));
                }
                explicit.pop();
            }
            Slash | Caret => {
                *explicit.last_mut().expect("nonempty nesting stack") = true;
            }
            Equal | Less | LessOrEqual | Greater | GreaterOrEqual => {
                *explicit.last_mut().expect("nonempty nesting stack") = false;
            }
            Plus | Minus
                if matches!(
                    previous,
                    Integer(_) | Decimal(_) | Identifier(_) | RightParen
                ) =>
            {
                *explicit.last_mut().expect("nonempty nesting stack") = false;
            }
            _ => {}
        }
        previous = kind;
    }
    if explicit.len() != 1 {
        return Err(invalid("unclosed parenthesis"));
    }
    Ok(())
}

fn trig_error(error: TrigError) -> AdvancedError {
    match error {
        TrigError::ScalarLimit | TrigError::InvalidLimits => {
            AdvancedError::Resource(error.to_string())
        }
        TrigError::InvalidEvidence => AdvancedError::Verification(error.to_string()),
        _ => AdvancedError::Unsupported(error.to_string()),
    }
}

fn absolute_error(error: AbsoluteEquationError) -> AdvancedError {
    match error {
        AbsoluteEquationError::Evaluation(error) => evaluation(error),
        AbsoluteEquationError::CaseLimit => AdvancedError::Resource(error.to_string()),
        AbsoluteEquationError::VerificationFailed => AdvancedError::Verification(error.to_string()),
        _ => AdvancedError::Unsupported(error.to_string()),
    }
}

/// Evaluate an admitted request through existing independently checked kernels.
pub fn evaluate_v1(
    context: &EvaluationContext,
    request: &NaturalRequest,
) -> Result<NaturalOutcome, AdvancedError> {
    match request {
        NaturalRequest::SpecialAngle { function, angle } => {
            context
                .check_rational(angle.coefficient())
                .map_err(evaluation)?;
            let limits = TrigLimits::default();
            let domain = ScalarDomain::Real;
            let result =
                evaluate_special_angle(angle, *function, domain, limits).map_err(trig_error)?;
            if !verify_special_angle(angle, *function, domain, &result, limits)
                .map_err(trig_error)?
            {
                return Err(AdvancedError::Verification(
                    "special angle evidence failed verification".into(),
                ));
            }
            Ok(NaturalOutcome::SpecialAngle(Box::new(result)))
        }
        NaturalRequest::AbsoluteEquation(equation) => {
            let result = solve_absolute_equation(context, equation).map_err(absolute_error)?;
            if !verify_absolute_equation(context, equation, &result).map_err(absolute_error)? {
                return Err(AdvancedError::Verification(
                    "absolute equation evidence failed verification".into(),
                ));
            }
            Ok(NaturalOutcome::AbsoluteEquation(result))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mathema::ExprView;
    use mathematishia_kernel::{ExactQuadraticRoot, ResourceLimits, SpecialAngleOutcome};

    fn context() -> EvaluationContext {
        EvaluationContext::new(ResourceLimits::default())
    }

    fn ratio(n: i32, d: i32) -> Rational {
        Rational::new(Integer::from(n), Integer::from(d)).unwrap()
    }

    #[test]
    fn exact_rational_angles() {
        let context = context();
        for (source, expected) in [
            ("sin(pi/6)", ratio(1, 2)),
            ("cos(-2π/3)", ratio(-1, 2)),
            ("tan(5*pi/4)", ratio(1, 1)),
            ("sin(+pi)", ratio(0, 1)),
            ("cos(4pi)", ratio(1, 1)),
        ] {
            let request = parse_v1(&context, source, "x").unwrap();
            let NaturalOutcome::SpecialAngle(result) = evaluate_v1(&context, &request).unwrap()
            else {
                panic!("expected checked angle");
            };
            assert_eq!(
                result.outcome,
                SpecialAngleOutcome::Exact(ExactQuadraticRoot::Rational(expected))
            );
        }
    }

    #[test]
    fn tangent_pole_is_not_a_value() {
        let context = context();
        let request = parse_v1(&context, "tan(pi/2)", "x").unwrap();
        let NaturalOutcome::SpecialAngle(result) = evaluate_v1(&context, &request).unwrap() else {
            panic!("expected checked angle");
        };
        assert_eq!(result.outcome, SpecialAngleOutcome::UndefinedTangentPole);
    }

    #[test]
    fn absolute_equations_preserve_exact_solutions() {
        let context = context();
        for source in ["|2x-5|=7", "abs(2x-5)=7", "7=abs (2*x-5)"] {
            let request = parse_v1(&context, source, "x").unwrap();
            let NaturalOutcome::AbsoluteEquation(result) = evaluate_v1(&context, &request).unwrap()
            else {
                panic!("expected checked absolute equation");
            };
            assert_eq!(result.solutions.len(), 2);
            for (interval, expected) in result.solutions.iter().zip([ratio(-1, 1), ratio(6, 1)]) {
                assert_eq!(interval.lower.as_ref(), Some(&expected));
                assert_eq!(interval.upper.as_ref(), Some(&expected));
            }
        }
    }

    #[test]
    fn absolute_real_intervals_and_empty_sets() {
        let context = context();
        for (source, count) in [("|x|=abs(x)", 1), ("|x|=-1", 0)] {
            let request = parse_v1(&context, source, "x").unwrap();
            let NaturalOutcome::AbsoluteEquation(result) = evaluate_v1(&context, &request).unwrap()
            else {
                panic!("expected checked absolute equation");
            };
            assert_eq!(result.solutions.len(), count);
            if count == 1 {
                assert_eq!(result.solutions[0].lower, None);
                assert_eq!(result.solutions[0].upper, None);
            }
        }
    }

    #[test]
    fn legacy_pi_is_still_a_symbol() {
        let expression = crate::parse_expression("pi").unwrap();
        assert!(matches!(expression.view(), ExprView::Symbol(s) if s.name() == "pi"));
        assert!(parse_v1(&context(), "pi", "x").is_err());
    }

    #[test]
    fn refuses_ambiguous_and_unsupported_syntax() {
        let context = context();
        for source in [
            "|x=1",
            "||x||=1",
            "|x|+|x|=1",
            "abs(abs(x))=1",
            "|x^2|=1",
            "|1/2x|=1",
            "|x+0*y|=1",
            "|x|=1=2",
            "sin(pizza/6)",
            "sin(pi*pi)",
            "sin(1/2pi)",
            "sin(pi/6)+1",
        ] {
            assert!(parse_v1(&context, source, "x").is_err(), "{source}");
        }
    }

    #[test]
    fn source_restrictions_and_zero_denominators_are_not_erased() {
        let context = context();
        for source in ["|0*(1/x)|=0", "|x/x|=1", "|1/0|=1", "sin(pi/0)"] {
            assert!(
                matches!(
                    parse_v1(&context, source, "x"),
                    Err(AdvancedError::Domain(_))
                ),
                "{source}"
            );
        }
    }

    #[test]
    fn radical_dispatch_is_gated_and_negative_radicand_is_undefined() {
        let context = context();
        for source in ["sqrt(16)", "sqrt(2)", "sqrt(x)"] {
            assert!(matches!(
                parse_v1(&context, source, "x"),
                Err(AdvancedError::Unsupported(_))
            ));
        }
        assert!(matches!(
            parse_v1(&context, "sqrt(-1)", "x"),
            Err(AdvancedError::Domain(_))
        ));
    }

    #[test]
    fn unsupported_table_angle_and_resource_limits_are_explicit() {
        let context = context();
        let request = parse_v1(&context, "sin(pi/7)", "x").unwrap();
        assert!(matches!(
            evaluate_v1(&context, &request),
            Err(AdvancedError::Unsupported(_))
        ));
        let oversized = format!("sin({}pi)", "9".repeat(65));
        assert!(matches!(
            parse_v1(&context, &oversized, "x"),
            Err(AdvancedError::Resource(_))
        ));
        assert!(matches!(
            parse_v1(&context, &" ".repeat(MAX_BYTES + 1), "x"),
            Err(AdvancedError::Resource(_))
        ));
    }

    #[test]
    fn school_routes_existing_operations() {
        use mathematishia_kernel::ProblemOperation;

        let context = context();
        for (source, operation) in [
            ("2x−5=7", ProblemOperation::SolveSourceEquation),
            ("solve: x^2=4", ProblemOperation::SolveSourceEquation),
            ("x÷2≤3", ProblemOperation::Inequality),
            ("evaluate: (1/2+1/4)", ProblemOperation::EvaluateExact),
            ("expand: (x+1)(x−1)", ProblemOperation::Expand),
            ("differentiate: x^2", ProblemOperation::Differentiate),
            ("integrate: 2×x", ProblemOperation::Integrate),
            ("sin(π/6)", ProblemOperation::EvaluateSpecialAngle),
            ("|2x−5|=7", ProblemOperation::SolveAbsolute),
        ] {
            let request = parse_v2(&context, source, "x").unwrap();
            assert_eq!(request.operation, operation, "{source}");
            assert_eq!(request.domain, ScalarDomain::Real);
            assert_eq!(parse_v2(&context, source, "x").unwrap(), request);
        }
    }

    #[test]
    fn school_exact_arithmetic_uses_checked_dispatch() {
        use mathematishia_kernel::{ExactAnswer, ProblemOutcome, dispatch_problem};

        let context = context();
        let request = parse_v2(&context, "((1/2+1/4)×2)÷3", "x").unwrap();
        let result = dispatch_problem(&context, &request).unwrap();
        assert_eq!(
            result.outcome(),
            &ProblemOutcome::SolvedExact(ExactAnswer::Rational(ratio(1, 2)))
        );
    }

    #[test]
    fn school_source_restrictions_survive_cancellation() {
        let context = context();
        let request = parse_v2(&context, "0/x=0", "x").unwrap();
        let ProblemStatement::SourceEquation { left, right } = request.statement else {
            panic!("expected a source equation");
        };
        assert_eq!(left, problem::source("0/x", ScalarDomain::Real).unwrap());
        assert!(!left.conditions().is_empty());
        assert!(right.conditions().is_empty());
        let request = parse_v2(&context, "0/x≤1", "x").unwrap();
        let ProblemStatement::Comparison { left, .. } = request.statement else {
            panic!("expected a comparison");
        };
        assert!(!left.conditions().is_empty());
        assert!(matches!(
            parse_v2(&context, "|0/x|=0", "x"),
            Err(AdvancedError::Domain(_))
        ));
    }

    #[test]
    fn school_rejects_ambiguous_notation_before_lowering() {
        let context = context();
        for source in [
            "1/2x=1",
            "1/-2x=1",
            "1/2^2x=1",
            "1/(2)(x)=1",
            "1/2(x+1)=0",
            "xy=1",
            "x(y)=1",
            "0*y+x=1",
            "x x=1",
            "x<2<3",
            "||x||=1",
            "|x=1",
            "solve: x+1",
            "evaluate: x=1",
            "please solve x=1",
        ] {
            assert!(parse_v2(&context, source, "x").is_err(), "{source}");
        }
        for source in ["1/(2x)=1", "2x/3=1", "1/2*x=1", "((x+1))^2=4"] {
            assert!(parse_v2(&context, source, "x").is_ok(), "{source}");
        }
    }

    #[test]
    fn school_semantic_gates_remain_explicit() {
        let context = context();
        for source in [
            "sqrt(16)",
            "sqrt(2)",
            "ln(x)",
            "log(x)",
            "x^(1/2)",
            "differentiate: sqrt(x)",
            "integrate: log(abs(x))",
        ] {
            assert!(
                matches!(
                    parse_v2(&context, source, "x"),
                    Err(AdvancedError::Unsupported(_))
                ),
                "{source}"
            );
        }
        assert!(matches!(
            parse_v2(&context, "sqrt(−1)", "x"),
            Err(AdvancedError::Domain(_))
        ));
        assert!(matches!(
            parse_v2(&context, "1/0=1", "x"),
            Err(AdvancedError::Domain(_))
        ));
        assert!(parse_v2(&context, "pi=1", "pi").is_err());
    }

    #[test]
    fn school_resource_limits_cover_whole_input() {
        let context = context();
        for source in [
            " ".repeat(MAX_BYTES + 1),
            format!("{}=1", "1".repeat(MAX_LITERAL_DIGITS + 1)),
            format!("{}1{}=1", "(".repeat(33), ")".repeat(33)),
            format!("{}1=1", "1+".repeat(MAX_TOKENS)),
        ] {
            assert!(matches!(
                parse_v2(&context, &source, "x"),
                Err(AdvancedError::Resource(_))
            ));
        }
    }
}

/// Opt-in school routing without changing the v1/v2 request contracts.
/// Source expressions are real construction-bound; the checked school adapter
/// must consume these values rather than reconstructing them from display text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NaturalV3Request {
    Problem(Box<ProblemRequest>),
    SquareRoot(mathema::DomainExpression),
    PowerDerivative {
        base: mathema::DomainExpression,
        exponent: mathema::DomainExpression,
        variable: Symbol,
    },
    InfiniteLimit {
        source: mathema::DomainExpression,
        variable: Symbol,
        end: mathematishia_kernel::InfinityEnd,
    },
    Periodic {
        function: TrigFunction,
        slope: Rational,
        shift: PiMultiple,
        target: Rational,
        variable: Symbol,
    },
    AbsoluteSum {
        left: mathema::DomainExpression,
        right: mathema::DomainExpression,
        variable: Symbol,
    },
}

fn v3_normalize(source: &str) -> Result<String, AdvancedError> {
    let mut output = String::new();
    let mut chars = source.chars().peekable();
    let mut previous = None;
    while let Some(c) = chars.next() {
        match c {
            '−' => output.push('-'),
            '×' => output.push('*'),
            '÷' => output.push('/'),
            '√' => output.push_str("sqrt"),
            '²' | '³' => {
                if !previous.is_some_and(|p: char| p.is_alphabetic() || p == ')')
                    || chars
                        .peek()
                        .is_some_and(|n| n.is_alphanumeric() || *n == '^')
                {
                    return Err(invalid("ambiguous superscript"));
                }
                output.push_str(if c == '²' { "^2" } else { "^3" });
            }
            _ => output.push(c),
        }
        previous = Some(c);
    }
    Ok(output)
}

fn v3_source(
    context: &EvaluationContext,
    input: &str,
) -> Result<mathema::DomainExpression, AdvancedError> {
    let source = crate::parse_bound_domain_expression(input, ScalarDomain::Real)
        .map_err(|error| school_request_error(RequestError::Parse(error)))?;
    context
        .check_expression(source.expression())
        .map_err(evaluation)?;
    Ok(source)
}

fn v3_scalar(context: &EvaluationContext, input: &str) -> Result<Rational, AdvancedError> {
    let kinds = school_tokens(input)?;
    if kinds
        .iter()
        .any(|kind| matches!(kind, TokenKind::Identifier(_)))
    {
        return Err(unsupported("expected an exact rational constant"));
    }
    validate_school_tokens(&kinds, "", false)?;
    problem::scalar(context, input).map_err(school_request_error)
}

fn v3_equation(input: &str) -> Result<(&str, &str), AdvancedError> {
    let (left, right) = input
        .split_once('=')
        .ok_or_else(|| invalid("expected one equality"))?;
    if right.contains('=') || left.trim().is_empty() || right.trim().is_empty() {
        return Err(invalid("expected one nonempty equality"));
    }
    Ok((left.trim(), right.trim()))
}

// Split an already validated expression at binary, outermost additive signs.
// Keep the sign on the subsequent term, including an explicit leading minus.
fn v3_additive(input: &str) -> Vec<&str> {
    let mut result = Vec::new();
    let mut depth = 0;
    let mut start = 0;
    let mut previous = None;
    for (index, c) in input.char_indices() {
        if c.is_whitespace() {
            continue;
        }
        match c {
            '(' => depth += 1,
            ')' => depth -= 1,
            '+' | '-'
                if depth == 0
                    && previous.is_some_and(|p: char| p.is_alphanumeric() || p == ')') =>
            {
                result.push(input[start..index].trim());
                start = index;
            }
            _ => {}
        }
        previous = Some(c);
    }
    result.push(input[start..].trim());
    result
}

fn v3_bars(input: &str) -> Result<String, AdvancedError> {
    let mut output = String::new();
    let mut open = false;
    for c in input.chars() {
        if c == '|' {
            if open {
                output.push(')');
            } else {
                output.push_str("abs(");
            }
            open = !open;
        } else {
            if open && matches!(c, '=' | '<' | '>' | '≤' | '≥') {
                return Err(invalid("relation inside absolute-value bars"));
            }
            output.push(c);
        }
    }
    if open {
        return Err(invalid("unclosed absolute-value bar"));
    }
    Ok(output)
}

fn v3_absolute_side(
    context: &EvaluationContext,
    input: &str,
    variable: &Symbol,
) -> Result<mathema::DomainExpression, AdvancedError> {
    for term in v3_additive(input) {
        if let Some((weight, call)) = term.split_once("abs") {
            let argument = call
                .trim_start()
                .strip_prefix('(')
                .and_then(|rest| rest.strip_suffix(')'))
                .ok_or_else(|| invalid("expected a weighted abs(...) term"))?;
            let weight = weight.trim();
            if !matches!(weight, "" | "+" | "-") {
                let weight = weight.strip_suffix('*').unwrap_or(weight).trim();
                v3_scalar(context, weight)?;
            }
            affine(context, argument, variable)?;
        } else {
            affine(context, term, variable)?;
        }
    }
    let source = v3_source(context, input)?;
    if !source.conditions().is_empty() {
        return Err(domain("absolute sums cannot discard source restrictions"));
    }
    Ok(source)
}

fn v3_periodic_call(input: &str) -> Option<(TrigFunction, &str)> {
    let (name, argument) = input.split_once('(')?;
    let function = match name.trim() {
        "sin" => TrigFunction::Sin,
        "cos" => TrigFunction::Cos,
        "tan" => TrigFunction::Tan,
        _ => return None,
    };
    Some((function, argument))
}

fn v3_periodic(
    context: &EvaluationContext,
    left: &str,
    right: &str,
    variable: Symbol,
) -> Result<NaturalV3Request, AdvancedError> {
    let (function, argument, target) = if let Some((function, argument)) = v3_periodic_call(left) {
        (function, argument, right)
    } else if let Some((function, argument)) = v3_periodic_call(right) {
        (function, argument, left)
    } else {
        return Err(unsupported("expected an affine sin, cos or tan call"));
    };
    let argument = argument
        .strip_suffix(')')
        .ok_or_else(|| invalid("expected closing parenthesis"))?;
    let parts = v3_additive(argument);
    let (linear, shift) = match parts.as_slice() {
        [linear] => (*linear, PiMultiple::new(Integer::zero().into())),
        [linear, shift] if shift.contains("pi") || shift.contains('π') => {
            (*linear, angle(context, shift)?)
        }
        _ => return Err(unsupported("expected a*x with optional signed pi shift")),
    };
    let form = affine(context, linear, &variable)?;
    if form.constant != Integer::zero().into() || form.slope == Integer::zero().into() {
        return Err(unsupported(
            "periodic argument requires nonzero slope and pi shift",
        ));
    }
    Ok(NaturalV3Request::Periodic {
        function,
        slope: form.slope,
        shift,
        target: v3_scalar(context, target)?,
        variable,
    })
}

fn v3_limit(
    context: &EvaluationContext,
    input: &str,
    variable: Symbol,
) -> Result<NaturalV3Request, AdvancedError> {
    let (expression, target) = if let Some((header, expression)) = input.split_once(':') {
        let (name, target) = header
            .split_once('→')
            .ok_or_else(|| invalid("expected limit variable→target: expression"))?;
        if name.trim() != variable.name() {
            return Err(invalid("limit variable differs from the selected variable"));
        }
        (expression.trim(), target.trim())
    } else {
        let (expression, target) = input
            .rsplit_once(" at ")
            .ok_or_else(|| invalid("expected limit expression at target"))?;
        (expression.trim(), target.trim())
    };
    let kinds = school_tokens(expression)?;
    validate_school_tokens(&kinds, variable.name(), false)?;
    let source = v3_source(context, expression)?;
    let end = match target {
        "∞" | "+∞" | "infinity" | "+infinity" => {
            Some(mathematishia_kernel::InfinityEnd::Positive)
        }
        "-∞" | "-infinity" => Some(mathematishia_kernel::InfinityEnd::Negative),
        _ => None,
    };
    if let Some(end) = end {
        return Ok(NaturalV3Request::InfiniteLimit {
            source,
            variable,
            end,
        });
    }
    let (target, direction) = match target {
        target if target.ends_with(" from left") => (
            target.trim_end_matches(" from left").trim(),
            mathematishia_kernel::LimitDirection::Left,
        ),
        target if target.ends_with(" from right") => (
            target.trim_end_matches(" from right").trim(),
            mathematishia_kernel::LimitDirection::Right,
        ),
        target => (target, mathematishia_kernel::LimitDirection::TwoSided),
    };
    if kinds.len() + school_tokens(target)?.len() >= MAX_TOKENS {
        return Err(resource());
    }
    Ok(NaturalV3Request::Problem(Box::new(ProblemRequest {
        operation: mathematishia_kernel::ProblemOperation::Limit,
        statement: ProblemStatement::Limit {
            source,
            at: v3_scalar(context, target)?,
            direction,
        },
        variables: vec![variable],
        domain: ScalarDomain::Real,
    })))
}

// The notation must name the same variable as the operation request. Lower
// only the markers, leaving the operand for the normal v3 source parser.
fn v3_calculus_notation<'a>(
    input: &'a str,
    variable: &Symbol,
) -> Result<Option<(&'static str, &'a str)>, AdvancedError> {
    if let Some(integral) = input.strip_prefix('∫') {
        let (integrand, differential) = integral
            .trim()
            .rsplit_once(char::is_whitespace)
            .ok_or_else(|| invalid("expected ∫ expression dvariable"))?;
        if differential.strip_prefix('d') != Some(variable.name()) {
            return Err(invalid(
                "integral differential differs from the selected variable",
            ));
        }
        return Ok(Some(("integrate", integrand.trim())));
    }
    if let Some(derivative) = input.strip_prefix("d/d")
        && let Some(end) = derivative.find(|c: char| c == ':' || c.is_whitespace())
        && end != 0
    {
        let (name, rest) = derivative.split_at(end);
        if name != variable.name() {
            return Err(invalid(
                "derivative variable differs from the selected variable",
            ));
        }
        let rest = rest.trim_start();
        return Ok(Some((
            "differentiate",
            rest.strip_prefix(':').unwrap_or(rest).trim(),
        )));
    }
    Ok(None)
}

/// Parse the additive v3 grammar. Familiar operation words may be followed
/// by a colon or whitespace. New routes are real-only and opt-in. Explicit
/// differentiation of top-level real powers uses separately bound operands.
/// The calculus forms `d/dx expression` and `∫ expression dx` explicitly
/// name the selected variable. Logarithm calls are admitted for explicit
/// differentiation only.
/// Periodic equations accept a rational target on either side; pi shifts are
/// signed integer multiples of pi divided by a positive integer. Absolute
/// terms are affine with rational prefix weights. This parser never solves a
/// request.
pub fn parse_v3(
    context: &EvaluationContext,
    source: &str,
    variable: &str,
) -> Result<NaturalV3Request, AdvancedError> {
    if source.len() > MAX_BYTES || variable.len() > MAX_LITERAL_DIGITS {
        return Err(resource());
    }
    let variable = problem::variable(context, variable).map_err(school_request_error)?;
    if matches!(
        variable.name(),
        "pi" | "π"
            | "abs"
            | "sqrt"
            | "log"
            | "ln"
            | "sin"
            | "cos"
            | "tan"
            | "exp"
            | "limit"
            | "at"
            | "solve"
            | "evaluate"
            | "expand"
            | "differentiate"
            | "integrate"
            | "infinity"
    ) {
        return Err(invalid("reserved natural variable"));
    }
    let normalized = v3_normalize(source)?;
    let mut operation = "";
    let mut input = normalized.trim();
    for prefix in [
        "limit",
        "solve",
        "evaluate",
        "expand",
        "differentiate",
        "integrate",
    ] {
        if let Some(rest) = input.strip_prefix(prefix) {
            if let Some(rest) = rest.strip_prefix(':') {
                operation = prefix;
                input = rest.trim();
                break;
            }
            if rest.starts_with(char::is_whitespace) {
                operation = prefix;
                input = rest.trim();
                break;
            }
        }
    }
    if operation.is_empty()
        && let Some((calculus, expression)) = v3_calculus_notation(input, &variable)?
    {
        operation = calculus;
        input = expression;
    }
    if operation == "limit" {
        return v3_limit(context, input, variable);
    }
    let mut rewritten = v3_bars(input)?;
    if operation == "differentiate" {
        let aliases: Vec<_> = crate::tokenize_with_comparisons(&rewritten, true)
            .map_err(|error| school_request_error(RequestError::Parse(error.into())))?
            .iter()
            .filter(|token| token.kind == TokenKind::Identifier("ln"))
            .map(|token| token.offset)
            .collect();
        for offset in aliases.into_iter().rev() {
            rewritten.replace_range(offset..offset + 2, "log");
        }
    }
    let kinds = school_tokens(&rewritten)?;
    validate_school_tokens_mode(&kinds, variable.name(), true, operation == "differentiate")?;
    if operation == "differentiate"
        && kinds
            .iter()
            .any(|kind| matches!(kind, TokenKind::Identifier("pi" | "π")))
    {
        return Err(unsupported(
            "pi is not admitted as an ordinary differentiation symbol",
        ));
    }
    if kinds.contains(&TokenKind::Identifier("sqrt")) {
        if !matches!(operation, "" | "evaluate" | "differentiate") {
            return Err(unsupported("only standalone principal roots are admitted"));
        }
        let argument = rewritten
            .strip_prefix("sqrt")
            .and_then(|rest| rest.trim_start().strip_prefix('('))
            .and_then(|rest| rest.strip_suffix(')'))
            .ok_or_else(|| unsupported("expected standalone sqrt(...)"))?;
        if school_tokens(argument)?
            .iter()
            .any(|kind| matches!(kind, TokenKind::Identifier(name) if *name != variable.name()))
        {
            return Err(unsupported("nested radical functions are not admitted"));
        }
        let base = v3_source(context, argument)?;
        if operation == "differentiate" {
            return Ok(NaturalV3Request::PowerDerivative {
                base,
                exponent: v3_source(context, "1/2")?,
                variable,
            });
        }
        return Ok(NaturalV3Request::SquareRoot(base));
    }
    if operation == "differentiate" {
        if let Some((base, exponent)) = crate::bound_power_operands(&rewritten)
            .map_err(|error| school_request_error(RequestError::Parse(error)))?
            && !matches!(exponent.expression().view(), mathema::ExprView::Integer(_))
        {
            context
                .check_expression(base.expression())
                .map_err(evaluation)?;
            context
                .check_expression(exponent.expression())
                .map_err(evaluation)?;
            return Ok(NaturalV3Request::PowerDerivative {
                base,
                exponent,
                variable,
            });
        }
        if kinds.contains(&TokenKind::Identifier("log")) {
            return Ok(NaturalV3Request::Problem(Box::new(ProblemRequest {
                operation: mathematishia_kernel::ProblemOperation::Differentiate,
                statement: ProblemStatement::Expression(v3_source(context, &rewritten)?),
                variables: vec![variable],
                domain: ScalarDomain::Real,
            })));
        }
    }
    if kinds.contains(&TokenKind::Identifier("abs")) {
        if !matches!(operation, "" | "solve") {
            return Err(unsupported("only affine absolute equations are admitted"));
        }
        let (left, right) = v3_equation(&rewritten)?;
        return Ok(NaturalV3Request::AbsoluteSum {
            left: v3_absolute_side(context, left, &variable)?,
            right: v3_absolute_side(context, right, &variable)?,
            variable,
        });
    }
    if rewritten.contains('=')
        && kinds
            .iter()
            .any(|kind| matches!(kind, TokenKind::Identifier("sin" | "cos" | "tan")))
    {
        if !matches!(operation, "" | "solve") {
            return Err(invalid("expression operation cannot consume a relation"));
        }
        let (left, right) = v3_equation(&rewritten)?;
        return v3_periodic(context, left, right, variable);
    }
    let legacy = if operation.is_empty() {
        rewritten.clone()
    } else {
        format!("{operation}: {rewritten}")
    };
    let mut request = parse_v2(context, &legacy, variable.name())?;
    request.statement = match request.statement {
        ProblemStatement::Expression(_) => {
            ProblemStatement::Expression(v3_source(context, &rewritten)?)
        }
        ProblemStatement::SourceEquation { .. } => {
            let (left, right) = v3_equation(&rewritten)?;
            ProblemStatement::SourceEquation {
                left: v3_source(context, left)?,
                right: v3_source(context, right)?,
            }
        }
        ProblemStatement::Comparison { operator, .. } => {
            let parsed = crate::parse_bound_real_comparison(&rewritten)
                .map_err(|error| school_request_error(RequestError::Parse(error)))?;
            ProblemStatement::Comparison {
                left: parsed.left,
                right: parsed.right,
                operator,
            }
        }
        other => other,
    };
    Ok(NaturalV3Request::Problem(Box::new(request)))
}

#[cfg(test)]
mod v3_tests {
    use super::*;
    use mathematishia_kernel::{InfinityEnd, LimitDirection, ProblemOperation, ResourceLimits};

    fn context() -> EvaluationContext {
        EvaluationContext::new(ResourceLimits::default())
    }

    #[test]
    fn principal_roots_keep_the_bound_radicand() {
        let context = context();
        for (input, radicand) in [
            ("sqrt(2)", "2"),
            ("evaluate: √(x²)", "x^2"),
            ("sqrt((1/x)^2)", "(1/x)^2"),
        ] {
            assert_eq!(
                parse_v3(&context, input, "x").unwrap(),
                NaturalV3Request::SquareRoot(v3_source(&context, radicand).unwrap())
            );
        }
    }

    #[test]
    fn periodic_routing_uses_exact_affine_parameters() {
        let context = context();
        let NaturalV3Request::Periodic {
            function,
            slope,
            shift,
            target,
            variable,
        } = parse_v3(&context, "solve sin(2x−π/3)=1/2", "x").unwrap()
        else {
            panic!("expected periodic route");
        };
        assert_eq!(function, TrigFunction::Sin);
        assert_eq!(slope, Integer::from(2).into());
        assert_eq!(
            shift.coefficient(),
            &Rational::new(Integer::from(-1), Integer::from(3)).unwrap()
        );
        assert_eq!(
            target,
            Rational::new(Integer::one(), Integer::from(2)).unwrap()
        );
        assert_eq!(variable.name(), "x");
        assert!(matches!(
            parse_v3(&context, "solve sin(2x)=1/2", "x"),
            Ok(NaturalV3Request::Periodic { .. })
        ));
    }

    #[test]
    fn absolute_sums_keep_both_original_operands() {
        let context = context();
        for (input, left) in [
            ("|x-1|+|x+1|=4", "abs(x-1)+abs(x+1)"),
            ("solve: 2*|x−1|−3*abs(x+1)=4", "2*abs(x-1)-3*abs(x+1)"),
        ] {
            let NaturalV3Request::AbsoluteSum {
                left: value,
                right,
                variable,
            } = parse_v3(&context, input, "x").unwrap()
            else {
                panic!("expected absolute sum");
            };
            assert_eq!(value, v3_source(&context, left).unwrap());
            assert_eq!(right, v3_source(&context, "4").unwrap());
            assert_eq!(variable.name(), "x");
        }
    }

    #[test]
    fn finite_and_infinite_limits_preserve_source_and_direction() {
        let context = context();
        for (input, direction) in [
            ("limit sin(3x)/x at 0", LimitDirection::TwoSided),
            ("limit x→0: sin(3x)/x", LimitDirection::TwoSided),
            ("limit: sin(3x)/x at 0 from left", LimitDirection::Left),
        ] {
            let NaturalV3Request::Problem(request) = parse_v3(&context, input, "x").unwrap() else {
                panic!("expected finite limit");
            };
            assert_eq!(request.operation, ProblemOperation::Limit);
            let ProblemStatement::Limit {
                source,
                at,
                direction: actual,
            } = request.statement
            else {
                panic!("expected limit statement");
            };
            assert_eq!(source, v3_source(&context, "sin(3x)/x").unwrap());
            assert!(!source.conditions().is_empty());
            assert_eq!(at, Integer::zero().into());
            assert_eq!(actual, direction);
        }
        let NaturalV3Request::InfiniteLimit { source, end, .. } =
            parse_v3(&context, "limit (x^2-1)/(x-1) at −∞", "x").unwrap()
        else {
            panic!("expected infinity route");
        };
        assert_eq!(end, InfinityEnd::Negative);
        assert!(!source.conditions().is_empty());
    }

    #[test]
    fn refuses_ambiguous_nested_restricted_and_gated_sources() {
        let context = context();
        for input in [
            "||x||=1",
            "|x=1",
            "|x| |x|=1",
            "abs(abs(x))=1",
            "0*abs(1/x)=0",
            "|0/x|=0",
            "0*abs(x^2)=0",
            "1/2|x|=1",
            "sin(0/x+2x)=1/2",
            "sin(2x+1)=1/2",
            "sin(sin(x))=0",
            "sin(2x)=0/x",
            "sin(2x)=1/2x",
            "1/2x=1",
            "x^2(x+1)=1",
            "sqrt(sqrt(2))",
            "sqrt(2)+1",
            "x²2=4",
            "log(x)",
            "ln(x)",
            "x^(1/2)",
            "x^x",
            "limit y→0: x",
            "limit x at 1/2x",
            "solve sqrt(2)",
            "evaluate sin(2x)=1/2",
        ] {
            assert!(parse_v3(&context, input, "x").is_err(), "{input}");
        }
        for variable in ["sqrt", "pi", "limit", "ln"] {
            assert!(parse_v3(&context, variable, variable).is_err());
        }
        assert!(parse_v3(&context, &" ".repeat(MAX_BYTES + 1), "x").is_err());
    }

    #[test]
    fn ordinary_routes_stay_bound_and_legacy_pi_stays_unchanged() {
        let context = context();
        let NaturalV3Request::Problem(request) = parse_v3(&context, "solve 0/x=0", "x").unwrap()
        else {
            panic!("expected equation route");
        };
        let ProblemStatement::SourceEquation { left, .. } = request.statement else {
            panic!("expected source equation");
        };
        assert_eq!(left, v3_source(&context, "0/x").unwrap());
        assert!(!left.conditions().is_empty());
        assert!(matches!(
            parse_v3(&context, "sin(π/6)", "x"),
            Ok(NaturalV3Request::Problem(_))
        ));
        assert!(matches!(
            crate::parse_expression("pi").unwrap().view(),
            mathema::ExprView::Symbol(symbol) if symbol.name() == "pi"
        ));
    }
}
