//! Formal power series modulo x^(order+1). Trailing zeros are significant.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Series {
    pub coefficients: Vec<Rational>,
}

pub(super) fn convolution(
    b: &mut WorkBudget,
    a: &[Rational],
    d: &[Rational],
    len: usize,
) -> Result<Vec<Rational>, Error> {
    let mut result = vec![q(0); len];
    for (i, x) in a.iter().enumerate().take(len) {
        if *x == q(0) {
            continue;
        }
        for (slot, y) in result[i..].iter_mut().zip(d) {
            let term = b.multiply_scalar(x, y)?;
            *slot = b.add_scalar(slot, &term)?;
        }
    }
    Ok(result)
}

pub(super) fn reciprocal(b: &mut WorkBudget, a: &[Rational]) -> Result<Vec<Rational>, Error> {
    if a[0] == q(0) {
        return Err(Error::InvalidInput);
    }
    let mut inv = vec![b.quotient(&q(1), &a[0])?];
    for n in 1..a.len() {
        let mut sum = q(0);
        for i in 1..=n {
            let t = b.multiply_scalar(&a[i], &inv[n - i])?;
            sum = b.add_scalar(&sum, &t)?;
        }
        inv.push(b.quotient(&(-sum), &a[0])?);
    }
    let product = convolution(b, a, &inv, a.len())?;
    require(product[0] == q(1) && product[1..].iter().all(|x| *x == q(0)))?;
    Ok(inv)
}

impl Series {
    fn check(&self, ctx: &EvaluationContext, b: &mut WorkBudget) -> Result<(), Error> {
        if self.coefficients.is_empty() {
            return Err(Error::InvalidInput);
        }
        if self.coefficients.len() > 129 {
            return Err(Error::UnsupportedSize);
        }
        for x in &self.coefficients {
            admit(ctx, b, x)?;
        }
        Ok(())
    }

    pub fn multiply(&self, ctx: &EvaluationContext, other: &Self) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.check(ctx, &mut b)?;
        other.check(ctx, &mut b)?;
        let (a, d) = (&self.coefficients, &other.coefficients);
        let n = a.len().min(d.len());
        let coefficients = convolution(&mut b, a, d, n)?;
        for (k, expected) in coefficients.iter().enumerate() {
            let mut sum = q(0);
            for j in 0..=k {
                let t = b.multiply_scalar(&d[j], &a[k - j])?;
                sum = b.add_scalar(&sum, &t)?;
            }
            require(sum == *expected)?;
        }
        Ok(Self { coefficients })
    }

    pub fn inverse(&self, ctx: &EvaluationContext) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.check(ctx, &mut b)?;
        let coefficients = reciprocal(&mut b, &self.coefficients)?;
        Ok(Self { coefficients })
    }

    pub fn compose(&self, ctx: &EvaluationContext, inner: &Self) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.check(ctx, &mut b)?;
        inner.check(ctx, &mut b)?;
        if inner.coefficients[0] != q(0) {
            return Err(Error::InvalidInput);
        }
        let n = self.coefficients.len().min(inner.coefficients.len());
        let mut coefficients = vec![q(0); n];
        for x in self.coefficients[..n].iter().rev() {
            coefficients = convolution(&mut b, &coefficients, &inner.coefficients, n)?;
            coefficients[0] = x.clone();
        }
        // Independent power expansion, omitting the known leading zeros.
        let mut power = vec![q(1)];
        let mut sum = vec![q(0); n];
        for (i, c) in self.coefficients.iter().take(n).enumerate() {
            for (slot, v) in sum[i..].iter_mut().zip(&power) {
                let term = b.multiply_scalar(c, v)?;
                *slot = b.add_scalar(slot, &term)?;
            }
            power = convolution(&mut b, &power, &inner.coefficients[1..], n - i - 1)?;
        }
        require(sum == coefficients)?;
        Ok(Self { coefficients })
    }

    pub fn derivative(&self, ctx: &EvaluationContext) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.check(ctx, &mut b)?;
        if self.coefficients.len() == 1 {
            // No coefficient is known even at order zero.
            return Err(Error::InvalidInput);
        }
        let mut coefficients = Vec::new();
        for (i, x) in self.coefficients.iter().enumerate().skip(1) {
            coefficients.push(b.multiply_scalar(&q(i), x)?);
        }
        Ok(Self { coefficients })
    }

    pub fn integral(&self, ctx: &EvaluationContext, constant: Rational) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.check(ctx, &mut b)?;
        admit(ctx, &mut b, &constant)?;
        if self.coefficients.len() == 129 {
            return Err(Error::UnsupportedSize);
        }
        let mut coefficients = vec![constant];
        for (i, x) in self.coefficients.iter().enumerate() {
            coefficients.push(b.quotient(x, &q(i + 1))?);
        }
        Ok(Self { coefficients })
    }
}

#[test]
fn precision_and_units() {
    let ctx = EvaluationContext::default();
    let a = Series {
        coefficients: vec![q(1), -q(1), q(0), q(0)],
    };
    assert_eq!(a.inverse(&ctx).unwrap().coefficients, vec![q(1); 4]);
    let inner = Series {
        coefficients: vec![q(0), q(1), q(1)],
    };
    assert!(inner.inverse(&ctx).is_err());
    assert!(inner.compose(&ctx, &a).is_err());
    let t = inner.compose(&ctx, &inner).unwrap();
    assert_eq!(t.coefficients, [q(0), q(1), q(2)]);
    let primitive = a.integral(&ctx, q(2)).unwrap();
    assert_eq!(primitive.derivative(&ctx), Ok(a));
}
