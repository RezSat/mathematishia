//! Checked real primitives for bounded rational expressions with two simple poles.

use super::{ElementaryIntegrationError as Failure, logarithmic};
use crate::budget::WorkBudget;
use crate::quadratic::checked_quadratic;
use crate::{EvaluationContext, QuadraticRoots, RationalPolynomial};
use mathema::{DomainExpression, Expr, Integer, Rational, Symbol};

/// One term c/(x-r) of the normalized partial fraction decomposition.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SimplePoleTerm {
    pub pole: Rational,
    pub residue: Rational,
}

/// A primitive P + sum(c log(abs(x-r))) on the original real domain.
/// The arbitrary constant is independent on each connected component.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PartialFractionPrimitive {
    source: DomainExpression,
    variable: Symbol,
    primitive: DomainExpression,
    numerator: RationalPolynomial,
    denominator: RationalPolynomial,
    polynomial_part: RationalPolynomial,
    terms: [SimplePoleTerm; 2],
}

impl PartialFractionPrimitive {
    pub fn source(&self) -> &DomainExpression {
        &self.source
    }

    pub fn primitive(&self) -> &DomainExpression {
        &self.primitive
    }

    pub fn numerator(&self) -> &RationalPolynomial {
        &self.numerator
    }

    pub fn denominator(&self) -> &RationalPolynomial {
        &self.denominator
    }

    pub fn polynomial_part(&self) -> &RationalPolynomial {
        &self.polynomial_part
    }

    /// Two distinct poles of the source denominator, ordered increasingly.
    /// A zero residue denotes a canceled pole, still excluded in the source.
    pub fn terms(&self) -> &[SimplePoleTerm; 2] {
        &self.terms
    }

    pub const fn stable_id(&self) -> &'static str {
        "calculus.integrate_real_partial_fractions"
    }
}

fn linear_factor(root: &Rational) -> RationalPolynomial {
    RationalPolynomial::new(vec![-root, Rational::from(Integer::one())])
}

fn candidate(
    context: &EvaluationContext,
    source: &DomainExpression,
    variable: &Symbol,
    polynomial: &RationalPolynomial,
    terms: &[SimplePoleTerm; 2],
) -> Result<DomainExpression, Failure> {
    context.check_polynomial(polynomial)?;
    for term in terms {
        context.check_rational(&term.pole)?;
        context.check_rational(&term.residue)?;
    }
    let logs = terms
        .iter()
        .filter(|term| !term.residue.numerator().is_zero())
        .map(|term| {
            Expr::mul([
                Expr::from(term.residue.clone()),
                Expr::log(Expr::abs(linear_factor(&term.pole).to_expr(variable))),
            ])
        });
    let expression = Expr::add(std::iter::once(polynomial.to_expr(variable)).chain(logs));
    context.check_expression(&expression)?;
    let limits = context.limits();
    // Any new nonzero condition names a factor of D. The verifier proves
    // these conditions follow from the inherited condition D != 0.
    Ok(source.rebuild_with_expression(
        expression,
        limits.max_expression_nodes,
        limits.max_rational_conditions,
    )?)
}

fn term(
    work: &mut WorkBudget,
    remainder: &RationalPolynomial,
    derivative: &RationalPolynomial,
    pole: &Rational,
) -> Result<SimplePoleTerm, Failure> {
    let numerator = work.evaluate(remainder, pole)?;
    let denominator = work.evaluate(derivative, pole)?;
    Ok(SimplePoleTerm {
        pole: pole.clone(),
        residue: work.quotient(&numerator, &denominator)?,
    })
}

impl EvaluationContext {
    /// Integrates N/D for a source-bound real polynomial ratio whose
    /// quadratic denominator splits into two distinct rational linear
    /// factors. Repeated, irrational and non-real poles are unsupported.
    pub fn integrate_real_partial_fractions(
        &self,
        source: &DomainExpression,
        variable: &Symbol,
    ) -> Result<PartialFractionPrimitive, Failure> {
        let mut work = logarithmic::budget(self);
        let input = logarithmic::input(self, source, variable, &mut work)?;
        if input.denominator.degree() != Some(2) {
            return Err(Failure::UnsupportedForm);
        }
        let roots = checked_quadratic(&input.denominator, &mut work)?;
        let QuadraticRoots::Finite(roots) = roots.roots() else {
            return Err(Failure::UnsupportedForm);
        };
        let [left, right] = roots.as_slice() else {
            return Err(Failure::UnsupportedForm);
        };
        let (quotient, remainder) = work.divide(&input.numerator, &input.denominator)?;
        let derivative = work.differentiate(&input.denominator)?;
        let terms = [
            term(&mut work, &remainder, &derivative, left)?,
            term(&mut work, &remainder, &derivative, right)?,
        ];
        let mut coefficients = vec![Rational::from(Integer::zero())];
        for (power, coefficient) in quotient.coefficients().iter().enumerate() {
            coefficients
                .push(work.quotient(coefficient, &Rational::from(Integer::from(power + 1)))?);
        }
        let polynomial_part = RationalPolynomial::new(coefficients);
        let primitive = candidate(self, source, variable, &polynomial_part, &terms)?;
        let claim = PartialFractionPrimitive {
            source: source.clone(),
            variable: variable.clone(),
            primitive,
            numerator: input.numerator,
            denominator: input.denominator,
            polynomial_part,
            terms,
        };
        self.verify_real_partial_fraction_primitive(source, variable, &claim)?;
        Ok(claim)
    }

    /// Verifies the source and the factorization D = a L1 L2 independently
    /// of the root search. Verifies N = P' D + a(c1 L2 + c2 L1), which proves
    /// both exact recomposition and the derivative identity on the original
    /// open domain. The factors are nonzero wherever D is nonzero.
    pub fn verify_real_partial_fraction_primitive(
        &self,
        source: &DomainExpression,
        variable: &Symbol,
        claim: &PartialFractionPrimitive,
    ) -> Result<(), Failure> {
        if claim.source != *source || claim.variable != *variable {
            return Err(Failure::SourceMismatch);
        }
        let mut work = logarithmic::budget(self);
        let input = logarithmic::input(self, source, variable, &mut work)?;
        if input.denominator.degree() != Some(2) {
            return Err(Failure::UnsupportedForm);
        }
        let [left, right] = &claim.terms;
        if input.numerator != claim.numerator
            || input.denominator != claim.denominator
            || left.pole >= right.pole
        {
            return Err(Failure::IncorrectAffineEvidence);
        }
        let polynomial = &claim.polynomial_part;
        if polynomial
            .coefficients()
            .first()
            .is_some_and(|constant| !constant.numerator().is_zero())
        {
            return Err(Failure::IncorrectPrimitive);
        }
        let primitive = candidate(self, source, variable, polynomial, &claim.terms)?;
        if claim.primitive != primitive {
            return Err(Failure::IncorrectPrimitive);
        }

        let scale = RationalPolynomial::new(vec![input.denominator.coefficients()[2].clone()]);
        let left_factor = linear_factor(&left.pole);
        let right_factor = linear_factor(&right.pole);
        let factors = work.multiply(&left_factor, &right_factor)?;
        if work.multiply(&scale, &factors)? != input.denominator {
            return Err(Failure::IncorrectAffineEvidence);
        }
        let left_residue = RationalPolynomial::new(vec![left.residue.clone()]);
        let right_residue = RationalPolynomial::new(vec![right.residue.clone()]);
        let left_term = work.multiply(&left_residue, &right_factor)?;
        let right_term = work.multiply(&right_residue, &left_factor)?;
        let sum = work.add(&left_term, &right_term)?;
        let fractional_part = work.multiply(&scale, &sum)?;
        let polynomial_derivative = work.differentiate(polynomial)?;
        let polynomial_term = work.multiply(&polynomial_derivative, &input.denominator)?;
        if work.add(&polynomial_term, &fractional_part)? != input.numerator {
            return Err(Failure::IncorrectDerivative);
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{EvaluationError, ResourceLimitKind, ResourceLimits};
    use mathema::{Condition, ScalarDomain};

    fn rational(numerator: i64, denominator: i64) -> Rational {
        Rational::new(Integer::from(numerator), Integer::from(denominator)).unwrap()
    }

    fn variable() -> Symbol {
        Symbol::new("x").unwrap()
    }

    fn expression(coefficients: &[i64]) -> Expr {
        RationalPolynomial::new(
            coefficients
                .iter()
                .map(|&coefficient| rational(coefficient, 1))
                .collect(),
        )
        .to_expr(&variable())
    }

    fn bound(expression: Expr) -> DomainExpression {
        DomainExpression::from_expr_in_domain(expression, ScalarDomain::Real, 256, 32).unwrap()
    }

    fn ratio(numerator: &[i64], denominator: &[i64]) -> DomainExpression {
        bound(expression(numerator))
            .divide(bound(expression(denominator)), 32)
            .unwrap()
    }

    #[test]
    fn proper_quadratic_ratios_have_exact_independently_keyed_residues() {
        let context = EvaluationContext::default();
        for (numerator, denominator, poles, residues) in [
            (
                [1, 0],
                [-1, 0, 1],
                [rational(-1, 1), rational(1, 1)],
                [rational(-1, 2), rational(1, 2)],
            ),
            (
                [3, 2],
                [-1, 0, 1],
                [rational(-1, 1), rational(1, 1)],
                [rational(-1, 2), rational(5, 2)],
            ),
            (
                [3, 0],
                [2, -3, -2],
                [rational(-2, 1), rational(1, 2)],
                [rational(3, 5), rational(-3, 5)],
            ),
        ] {
            let source = ratio(&numerator, &denominator);
            let proof = context
                .integrate_real_partial_fractions(&source, &variable())
                .unwrap();
            assert_eq!(
                proof.terms().each_ref().map(|term| term.pole.clone()),
                poles
            );
            assert_eq!(
                proof.terms().each_ref().map(|term| term.residue.clone()),
                residues
            );
            assert!(proof.polynomial_part().is_zero());
            assert_eq!(
                context.verify_real_partial_fraction_primitive(&source, &variable(), &proof),
                Ok(())
            );
        }
    }

    #[test]
    fn quotient_and_cancelled_residue_preserve_original_domain() {
        let context = EvaluationContext::default();
        // (x³ + x² + x - 3)/(x² - 1) = x + 1 + 2/(x+1).
        let quotient = ratio(&[-3, 1, 1, 1], &[-1, 0, 1]);
        let hole = ratio(&[0], &[-4, 1]);
        let source = DomainExpression::add([quotient, hole], 32).unwrap();
        let proof = context
            .integrate_real_partial_fractions(&source, &variable())
            .unwrap();
        assert_eq!(proof.terms()[0].residue, rational(2, 1));
        assert_eq!(proof.terms()[1].residue, rational(0, 1));
        assert_eq!(
            proof.polynomial_part().coefficients(),
            &[rational(0, 1), rational(1, 1), rational(1, 2)]
        );
        let expected = Expr::add([
            proof.polynomial_part().to_expr(&variable()),
            Expr::mul([Expr::from(2), Expr::log(Expr::abs(expression(&[1, 1])))]),
        ]);
        assert_eq!(proof.primitive().expression(), &expected);
        assert!(
            proof
                .primitive()
                .conditions()
                .contains(&Condition::NonZero(expression(&[-4, 1])))
        );
        for restriction in source.conditions() {
            assert!(proof.primitive().conditions().contains(restriction));
        }
    }

    #[test]
    fn refuses_out_of_scope_denominators_and_exhausted_work() {
        let context = EvaluationContext::default();
        for denominator in [&[1, -2, 1][..], &[-2, 0, 1], &[1, 0, 1], &[-1, 0, 0, 1]] {
            assert_eq!(
                context.integrate_real_partial_fractions(&ratio(&[1], denominator), &variable()),
                Err(Failure::UnsupportedForm)
            );
        }
        let source = ratio(&[1], &[-1, 0, 1]);
        let unbound = DomainExpression::from_expr(source.expression().clone(), 256).unwrap();
        assert_eq!(
            context.integrate_real_partial_fractions(&unbound, &variable()),
            Err(Failure::SourceMismatch)
        );
        let constrained = EvaluationContext::new(ResourceLimits {
            max_work_units: 0,
            ..ResourceLimits::default()
        });
        assert_eq!(
            constrained.integrate_real_partial_fractions(&source, &variable()),
            Err(Failure::Evaluation(EvaluationError::Limit(
                ResourceLimitKind::WorkUnits
            )))
        );
    }

    #[test]
    fn verifier_rejects_forged_factor_residue_or_domain() {
        let context = EvaluationContext::default();
        let source = ratio(&[1], &[-1, 0, 1]);
        let variable = variable();
        let claim = context
            .integrate_real_partial_fractions(&source, &variable)
            .unwrap();
        assert_eq!(
            context.verify_real_partial_fraction_primitive(
                &ratio(&[3], &[-1, 0, 1]),
                &variable,
                &claim,
            ),
            Err(Failure::SourceMismatch)
        );

        let rebuild = |forged: &mut PartialFractionPrimitive| {
            forged.primitive = candidate(
                &context,
                &source,
                &variable,
                &forged.polynomial_part,
                &forged.terms,
            )
            .unwrap();
        };
        let mut forged = claim.clone();
        forged.terms[0].pole = rational(-2, 1);
        rebuild(&mut forged);
        assert_eq!(
            context.verify_real_partial_fraction_primitive(&source, &variable, &forged),
            Err(Failure::IncorrectAffineEvidence)
        );
        forged = claim.clone();
        forged.terms[1].residue = rational(7, 2);
        rebuild(&mut forged);
        assert_eq!(
            context.verify_real_partial_fraction_primitive(&source, &variable, &forged),
            Err(Failure::IncorrectDerivative)
        );
        forged = claim;
        forged.primitive = bound(forged.primitive.expression().clone());
        assert_eq!(
            context.verify_real_partial_fraction_primitive(&source, &variable, &forged),
            Err(Failure::IncorrectPrimitive)
        );
    }
}
