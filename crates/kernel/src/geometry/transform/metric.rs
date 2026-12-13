//! Affine metric classification and inverse-transpose hyperplane images.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metric<const N: usize> {
    pub determinant: Rational,
    pub gram: [[Rational; N]; N],
    /// A positive squared similarity scale. One means an isometry.
    pub scale_squared: Option<Rational>,
    pub inverse: Option<Affine<N>>,
}

impl<const N: usize> Affine<N> {
    // Signed cofactor at row i, column j. In dimension three the cyclic
    // row and column orders absorb both cofactor signs.
    fn cofactor(&self, b: &mut WorkBudget, i: usize, j: usize) -> Result<Rational, Error> {
        if N == 2 {
            let x = self.matrix[1 - i][1 - j].clone();
            return Ok(if i == j { x } else { -x });
        }
        let a = &self.matrix[(i + 1) % 3];
        let d = &self.matrix[(i + 2) % 3];
        let left = (j + 1) % 3;
        let right = (j + 2) % 3;
        let first = b.multiply_scalar(&a[left], &d[right])?;
        let second = b.multiply_scalar(&a[right], &d[left])?;
        Ok(b.subtract_scalar(&first, &second)?)
    }

    fn analyze(&self, b: &mut WorkBudget) -> Result<Metric<N>, Error> {
        let mut gram = std::array::from_fn(|_| std::array::from_fn(|_| q(0)));
        let mut determinant = q(0);
        let mut similarity = true;
        for i in 0..N {
            let cofactor = self.cofactor(b, 0, i)?;
            let term = b.multiply_scalar(&self.matrix[0][i], &cofactor)?;
            determinant = b.add_scalar(&determinant, &term)?;
            for j in 0..N {
                let mut value = q(0);
                for row in &self.matrix {
                    let product = b.multiply_scalar(&row[i], &row[j])?;
                    value = b.add_scalar(&value, &product)?;
                }
                gram[i][j] = value;
                similarity &= if i == j {
                    gram[i][j] == gram[0][0]
                } else {
                    gram[i][j] == q(0)
                };
            }
        }
        let scale_squared = (similarity && sign(&gram[0][0]).is_gt()).then(|| gram[0][0].clone());
        let inverse = if determinant == q(0) {
            None
        } else {
            let mut matrix = gram.clone();
            let mut shift = std::array::from_fn(|_| q(0));
            for (i, row) in matrix.iter_mut().enumerate() {
                for (j, value) in row.iter_mut().enumerate() {
                    let cofactor = self.cofactor(b, j, i)?;
                    *value = b.quotient(&cofactor, &determinant)?;
                    let offset = b.multiply_scalar(value, &self.shift[j])?;
                    shift[i] = b.subtract_scalar(&shift[i], &offset)?;
                }
            }
            let inv = Self { matrix, shift };
            // Both compositions agree with identity on an affine basis.
            for i in 0..=N {
                let point = std::array::from_fn(|j| q(i32::from(i == j)));
                let forward = self.map(b, &point)?;
                let backward = inv.map(b, &point)?;
                require(inv.map(b, &forward)? == point && self.map(b, &backward)? == point)?;
            }
            Some(inv)
        };
        Ok(Metric {
            determinant,
            gram,
            scale_squared,
            inverse,
        })
    }

    pub fn metric(&self, ctx: &EvaluationContext) -> Result<Metric<N>, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        self.analyze(&mut b)
    }

    /// Transform normal dot x = offset. Singular maps return None because
    /// the image need not be a hyperplane of the same dimension.
    pub fn hyperplane(
        &self,
        ctx: &EvaluationContext,
        normal: &[Rational; N],
        offset: &Rational,
    ) -> Result<Option<([Rational; N], Rational)>, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.prepare(ctx, &mut b)?;
        check(ctx, &mut b, normal)?;
        ctx.check_rational(offset)?;
        if normal.iter().all(|x| *x == q(0)) {
            return Err(Error::InvalidInput);
        }
        let Some(inv) = self.analyze(&mut b)?.inverse else {
            return Ok(None);
        };
        let mut image = std::array::from_fn(|_| q(0));
        let mut rhs = offset.clone();
        for (i, x) in normal.iter().enumerate() {
            let shift = b.multiply_scalar(x, &inv.shift[i])?;
            rhs = b.subtract_scalar(&rhs, &shift)?;
            for (v, coefficient) in image.iter_mut().zip(&inv.matrix[i]) {
                let term = b.multiply_scalar(x, coefficient)?;
                *v = b.add_scalar(v, &term)?;
            }
        }
        Ok(Some((image, rhs)))
    }
}

#[test]
fn shear_and_singular_images() {
    let ctx = EvaluationContext::default();
    let mut shear = Affine {
        matrix: [[q(1), q(2)], [q(0), q(1)]],
        shift: [q(3), q(1)],
    };
    let fit = shear.metric(&ctx).unwrap();
    assert_eq!(fit.scale_squared, None);
    assert_eq!(fit.determinant, q(1));
    let line = shear.hyperplane(&ctx, &[q(1), q(0)], &q(4)).unwrap();
    assert_eq!(line, Some(([q(1), q(-2)], q(5))));
    shear.matrix[1][1] = q(0);
    assert_eq!(shear.metric(&ctx).unwrap().inverse, None);
    let map = Affine {
        matrix: [[q(0), q(2), q(0)], [q(2), q(0), q(0)], [q(0), q(0), q(2)]],
        shift: [q(1), q(2), q(3)],
    };
    let fit = map.metric(&ctx).unwrap();
    assert_eq!(fit.scale_squared, Some(q(4)));
    assert_eq!(fit.determinant, q(-8));
}
