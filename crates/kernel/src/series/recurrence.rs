//! Exact unilateral constant-coefficient recurrences. Indices start at zero.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recurrence {
    pub initial: Vec<Rational>,
    /// c[0] multiplies a_(n-1), c[1] multiplies a_(n-2), etc.
    pub coefficients: Vec<Rational>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GeneratingFunction {
    pub numerator: Poly,
    pub denominator: Poly,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Term {
    pub value: Rational,
    /// Companion powers C, C², C⁴, ... through the highest set bit.
    pub powers: Vec<Vec<Vec<Rational>>>,
}

type Matrix = Vec<Vec<Rational>>;

fn apply(b: &mut WorkBudget, a: &Matrix, x: &[Rational]) -> Result<Vec<Rational>, Error> {
    let mut result = Vec::new();
    for row in a {
        let mut sum = q(0);
        for (u, v) in row.iter().zip(x) {
            let term = b.multiply_scalar(u, v)?;
            sum = b.add_scalar(&sum, &term)?;
        }
        result.push(sum);
    }
    Ok(result)
}

fn square(b: &mut WorkBudget, a: &Matrix) -> Result<Matrix, Error> {
    let mut rows = vec![vec![q(0); a.len()]; a.len()];
    for (i, row) in a.iter().enumerate() {
        for (x, other) in row.iter().zip(a) {
            for (slot, y) in rows[i].iter_mut().zip(other) {
                let term = b.multiply_scalar(x, y)?;
                *slot = b.add_scalar(slot, &term)?;
            }
        }
    }
    Ok(rows)
}

impl Recurrence {
    fn prepare(&self, ctx: &EvaluationContext) -> Result<WorkBudget, Error> {
        if self.initial.len() > 8 {
            return Err(Error::UnsupportedSize);
        }
        if self.initial.is_empty() || self.initial.len() != self.coefficients.len() {
            return Err(Error::InvalidInput);
        }
        let mut b = WorkBudget::new(ctx.limits());
        for x in self.initial.iter().chain(&self.coefficients) {
            admit(ctx, &mut b, x)?;
        }
        Ok(b)
    }

    fn generate(&self, b: &mut WorkBudget) -> Result<GeneratingFunction, Error> {
        let mut denominator = vec![q(1)];
        denominator.extend(self.coefficients.iter().map(|x| -x));
        let n = self.initial.len();
        let numerator = formal::convolution(b, &denominator, &self.initial, n)?;
        Ok(GeneratingFunction {
            numerator: Poly::new(numerator),
            denominator: Poly::new(denominator),
        })
    }

    fn validate(&self, b: &mut WorkBudget, values: &[Rational]) -> Result<(), Error> {
        let d = self.initial.len();
        let g = self.generate(b)?;
        let p = formal::convolution(b, g.denominator.coefficients(), values, values.len())?;
        for (i, x) in p.iter().enumerate() {
            if i < d {
                require(values[i] == self.initial[i])?;
            }
            require(
                *x == g
                    .numerator
                    .coefficients()
                    .get(i)
                    .cloned()
                    .unwrap_or_else(|| q(0)),
            )?;
        }
        Ok(())
    }

    pub fn verify_prefix(
        &self,
        ctx: &EvaluationContext,
        len: usize,
        values: &[Rational],
    ) -> Result<(), Error> {
        if len > 128 {
            return Err(Error::UnsupportedSize);
        }
        require(values.len() == len)?;
        let mut b = self.prepare(ctx)?;
        self.validate(&mut b, values)
    }

    pub fn prefix(&self, ctx: &EvaluationContext, len: usize) -> Result<Vec<Rational>, Error> {
        if len > 128 {
            return Err(Error::UnsupportedSize);
        }
        let mut b = self.prepare(ctx)?;
        let mut result = self.initial[..len.min(self.initial.len())].to_vec();
        while result.len() < len {
            let mut sum = q(0);
            for (x, y) in self.coefficients.iter().zip(result.iter().rev()) {
                let term = b.multiply_scalar(x, y)?;
                sum = b.add_scalar(&sum, &term)?;
            }
            result.push(sum);
        }
        self.validate(&mut b, &result)?;
        Ok(result)
    }

    /// Formal generating function and its first len coefficients by
    /// division. No analytic radius of convergence is asserted.
    pub fn generating(
        &self,
        ctx: &EvaluationContext,
        len: usize,
    ) -> Result<(GeneratingFunction, Vec<Rational>), Error> {
        if len > 128 {
            return Err(Error::UnsupportedSize);
        }
        let mut b = self.prepare(ctx)?;
        let g = self.generate(&mut b)?;
        ctx.check_polynomial(&g.numerator)?;
        ctx.check_polynomial(&g.denominator)?;
        let mut denominator = g.denominator.coefficients().to_vec();
        denominator.resize(len.max(self.initial.len()), q(0));
        let inv = formal::reciprocal(&mut b, &denominator)?;
        let mut values = formal::convolution(&mut b, g.numerator.coefficients(), &inv, inv.len())?;
        self.validate(&mut b, &values)?;
        values.truncate(len);
        Ok((g, values))
    }

    fn companion(&self) -> Matrix {
        let d = self.initial.len();
        let mut rows = vec![vec![q(0); d]; d];
        rows[0].clone_from(&self.coefficients);
        for (i, row) in rows.iter_mut().enumerate().skip(1) {
            row[i - 1] = q(1);
        }
        rows
    }

    pub fn term(&self, ctx: &EvaluationContext, n: usize) -> Result<Term, Error> {
        if n > 1_000_000 {
            return Err(Error::UnsupportedSize);
        }
        let mut b = self.prepare(ctx)?;
        let d = self.initial.len();
        if n < d {
            return Ok(Term {
                value: self.initial[n].clone(),
                powers: Vec::new(),
            });
        }
        let mut exponent = n + 1 - d;
        let mut state: Vec<_> = self.initial.iter().rev().cloned().collect();
        let mut power = self.companion();
        let mut powers = Vec::new();
        while exponent > 0 {
            if exponent & 1 != 0 {
                state = apply(&mut b, &power, &state)?;
            }
            powers.push(power);
            exponent >>= 1;
            if exponent == 0 {
                break;
            }
            power = square(&mut b, powers.last().ok_or(Error::InvalidCertificate)?)?;
        }
        let term = Term {
            value: state[0].clone(),
            powers,
        };
        self.check(&mut b, n, &term)?;
        Ok(term)
    }

    pub fn verify_term(&self, ctx: &EvaluationContext, n: usize, term: &Term) -> Result<(), Error> {
        if n > 1_000_000 {
            return Err(Error::UnsupportedSize);
        }
        self.check(&mut self.prepare(ctx)?, n, term)
    }

    fn check(&self, b: &mut WorkBudget, n: usize, term: &Term) -> Result<(), Error> {
        let d = self.initial.len();
        if n < d {
            return require(term.powers.is_empty() && term.value == self.initial[n]);
        }
        let exponent = n + 1 - d;
        require(term.powers.len() == exponent.ilog2() as usize + 1)?;
        require(term.powers[0] == self.companion())?;
        for pair in term.powers.windows(2) {
            let (prior, next) = (&pair[0], &pair[1]);
            require(next.len() == d && next.iter().all(|row| row.len() == d))?;
            for j in 0..d {
                let col: Vec<_> = prior.iter().map(|row| row[j].clone()).collect();
                let image = apply(b, prior, &col)?;
                require(next.iter().zip(image).all(|(row, x)| row[j] == x))?;
            }
        }
        let mut state: Vec<_> = self.initial.iter().rev().cloned().collect();
        for (j, power) in term.powers.iter().enumerate().rev() {
            if exponent & (1 << j) != 0 {
                state = apply(b, power, &state)?;
            }
        }
        require(term.value == state[0])
    }
}

#[test]
fn fibonacci() {
    let c = EvaluationContext::default();
    let f = Recurrence {
        initial: vec![q(0), q(1)],
        coefficients: vec![q(1); 2],
    };
    let expected = [0, 1, 1, 2, 3, 5].map(q);
    assert_eq!(f.prefix(&c, 6).unwrap(), expected);
    let (g, values) = f.generating(&c, 6).unwrap();
    assert_eq!(g.denominator.coefficients(), [q(1), -q(1), -q(1)]);
    assert_eq!(values, expected);
    let mut term = f.term(&c, 20).unwrap();
    assert_eq!(term.value, q(6765));
    term.powers.pop();
    assert!(f.verify_term(&c, 20, &term).is_err());
    assert!(f.verify_prefix(&c, 7, &expected).is_err());
    assert!(f.prefix(&c, 0).unwrap().is_empty());
}
