//! Checked arithmetic in F_p[t]/(m), characteristic-p square-free
//! decomposition, and bounded distinct/equal-degree factorization.
use super::{FiniteFieldError, FiniteFieldPolynomial as Fp, inv_mod};
use crate::{EvaluationContext, EvaluationError, budget::WorkBudget};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExtensionError {
    InvalidInput,
    InvalidCertificate,
    UnsupportedSize,
    DifferentFields,
    ZeroDivisor,
    Base(FiniteFieldError),
    Evaluation(EvaluationError),
}

impl From<FiniteFieldError> for ExtensionError {
    fn from(value: FiniteFieldError) -> Self {
        Self::Base(value)
    }
}

impl From<EvaluationError> for ExtensionError {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

type Result<T> = std::result::Result<T, ExtensionError>;
type Poly = Vec<Fp>;

fn require(ok: bool) -> Result<()> {
    ok.then_some(()).ok_or(ExtensionError::InvalidCertificate)
}

fn trim(p: &mut Poly) {
    while p.last().is_some_and(Fp::is_zero) {
        p.pop();
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    modulus: Fp,
    degree: usize,
    order: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Element {
    field: Field,
    value: Fp,
}

impl Element {
    pub fn coefficients(&self) -> &[u32] {
        self.value.coefficients()
    }

    pub fn field(&self) -> &Field {
        &self.field
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Polynomial {
    field: Field,
    terms: Poly,
}

impl Polynomial {
    pub fn coefficients(&self) -> Vec<Element> {
        self.terms
            .iter()
            .map(|x| self.field.wrap(x.clone()))
            .collect()
    }
}

impl Field {
    pub fn new(ctx: &EvaluationContext, prime: u32, modulus: &[i64]) -> Result<Self> {
        if !(3..=9).contains(&modulus.len()) {
            return Err(ExtensionError::UnsupportedSize);
        }
        let m = Fp::new(prime, modulus.to_vec())?;
        let degree = modulus.len() - 1;
        if m.degree() != Some(degree) || m.coefficients().last() != Some(&1) {
            return Err(ExtensionError::InvalidInput);
        }
        let order = u64::from(prime)
            .checked_pow(degree as u32)
            .ok_or(ExtensionError::UnsupportedSize)?;
        let field = Self {
            modulus: m,
            degree,
            order,
        };
        let mut c = Core::new(ctx, &field)?;
        c.work.charge((100 * degree.pow(3)) as u64)?;
        if !field.modulus.is_irreducible()? {
            return Err(ExtensionError::InvalidInput);
        }
        Ok(field)
    }

    pub fn order(&self) -> u64 {
        self.order
    }

    pub fn modulus(&self) -> &Fp {
        &self.modulus
    }

    fn wrap(&self, value: Fp) -> Element {
        Element {
            field: self.clone(),
            value,
        }
    }

    fn poly(&self, terms: Poly) -> Polynomial {
        Polynomial {
            field: self.clone(),
            terms,
        }
    }

    fn check_element(&self, x: &Element) -> Result<()> {
        if &x.field != self {
            return Err(ExtensionError::DifferentFields);
        }
        Ok(())
    }

    pub fn element(&self, ctx: &EvaluationContext, terms: &[i64]) -> Result<Element> {
        if terms.len() > 33 || terms.len().saturating_sub(1) > ctx.limits().max_polynomial_degree {
            return Err(ExtensionError::UnsupportedSize);
        }
        let mut c = Core::new(ctx, self)?;
        c.work
            .charge((terms.len() * (self.degree + 1) + 16) as u64)?;
        let p = Fp::new(self.modulus.prime(), terms.to_vec())?;
        Ok(self.wrap(p.divide_with_remainder(&self.modulus)?.1))
    }

    pub fn polynomial(&self, ctx: &EvaluationContext, terms: &[Element]) -> Result<Polynomial> {
        let mut c = Core::new(ctx, self)?;
        c.admit_len(terms.len())?;
        for x in terms {
            self.check_element(x)?;
        }
        let mut values: Poly = terms.iter().map(|x| x.value.clone()).collect();
        trim(&mut values);
        Ok(self.poly(values))
    }

    pub fn add(&self, ctx: &EvaluationContext, a: &Element, b: &Element) -> Result<Element> {
        self.check_element(a)?;
        self.check_element(b)?;
        let mut c = Core::new(ctx, self)?;
        Ok(self.wrap(c.add(&a.value, &b.value)?))
    }

    pub fn multiply(&self, ctx: &EvaluationContext, a: &Element, b: &Element) -> Result<Element> {
        self.check_element(a)?;
        self.check_element(b)?;
        let mut c = Core::new(ctx, self)?;
        Ok(self.wrap(c.mul(&a.value, &b.value)?))
    }

    pub fn inverse(&self, ctx: &EvaluationContext, a: &Element) -> Result<Element> {
        self.check_element(a)?;
        let mut c = Core::new(ctx, self)?;
        Ok(self.wrap(c.inverse(&a.value)?))
    }

    pub fn power(&self, ctx: &EvaluationContext, a: &Element, k: u128) -> Result<Element> {
        self.check_element(a)?;
        let mut c = Core::new(ctx, self)?;
        Ok(self.wrap(c.power(&a.value, k)?))
    }

    pub fn frobenius(&self, ctx: &EvaluationContext, a: &Element) -> Result<Element> {
        self.power(ctx, a, u128::from(self.modulus.prime()))
    }
}

struct Core<'a> {
    field: &'a Field,
    work: WorkBudget,
    degree_limit: usize,
}

impl<'a> Core<'a> {
    fn new(ctx: &EvaluationContext, field: &'a Field) -> Result<Self> {
        let limits = ctx.limits();
        let bits = u64::from(u32::BITS - field.modulus.prime().leading_zeros());
        if field.degree > limits.max_polynomial_degree
            || bits
                > limits
                    .max_scalar_bits
                    .min(limits.max_intermediate_scalar_bits)
        {
            return Err(ExtensionError::UnsupportedSize);
        }
        Ok(Self {
            field,
            work: WorkBudget::new(limits),
            degree_limit: limits.max_polynomial_degree.min(16),
        })
    }

    fn admit_len(&mut self, len: usize) -> Result<()> {
        if len.saturating_sub(1) > self.degree_limit {
            return Err(ExtensionError::UnsupportedSize);
        }
        self.work.charge((len * self.field.degree) as u64)?;
        Ok(())
    }

    fn zero(&self) -> Fp {
        Fp::zero(self.field.modulus.prime())
    }

    fn one(&self) -> Fp {
        Fp::one(self.field.modulus.prime())
    }

    fn x(&self) -> Poly {
        vec![self.zero(), self.one()]
    }

    fn add(&mut self, a: &Fp, b: &Fp) -> Result<Fp> {
        self.work.charge(self.field.degree as u64)?;
        Ok(a.add(b)?)
    }

    fn sub(&mut self, a: &Fp, b: &Fp) -> Result<Fp> {
        self.work.charge(self.field.degree as u64)?;
        Ok(a.subtract(b)?)
    }

    fn mul(&mut self, a: &Fp, b: &Fp) -> Result<Fp> {
        self.work
            .charge((4 * self.field.degree.pow(2) + 8) as u64)?;
        Ok(a.multiply(b)?.divide_with_remainder(&self.field.modulus)?.1)
    }

    fn inverse(&mut self, a: &Fp) -> Result<Fp> {
        if a.is_zero() {
            return Err(ExtensionError::ZeroDivisor);
        }
        let (mut r, mut s) = (self.field.modulus.clone(), a.clone());
        let (mut u, mut v) = (self.zero(), self.one());
        while !s.is_zero() {
            self.work
                .charge((16 * self.field.degree.pow(2) + 32) as u64)?;
            let (q, rem) = r.divide_with_remainder(&s)?;
            let next = u.subtract(&q.multiply(&v)?)?;
            (r, s) = (s, rem);
            (u, v) = (v, next);
        }
        require(r.degree() == Some(0))?;
        let inv = inv_mod(r.coefficients()[0], r.prime());
        let result = u.scale(inv).divide_with_remainder(&self.field.modulus)?.1;
        let check = self.mul(a, &result)?;
        require(check == self.one())?;
        Ok(result)
    }

    fn power(&mut self, a: &Fp, mut k: u128) -> Result<Fp> {
        let mut base = a.clone();
        let mut out = self.one();
        while k > 0 {
            if k & 1 == 1 {
                out = self.mul(&out, &base)?;
            }
            k >>= 1;
            if k > 0 {
                base = self.mul(&base, &base)?;
            }
        }
        Ok(out)
    }

    fn psub(&mut self, a: &[Fp], b: &[Fp]) -> Result<Poly> {
        let zero = self.zero();
        let mut out = Vec::new();
        for i in 0..a.len().max(b.len()) {
            out.push(self.sub(a.get(i).unwrap_or(&zero), b.get(i).unwrap_or(&zero))?);
        }
        trim(&mut out);
        Ok(out)
    }

    fn padd(&mut self, a: &[Fp], b: &[Fp]) -> Result<Poly> {
        let zero = self.zero();
        let mut out = Vec::new();
        for i in 0..a.len().max(b.len()) {
            out.push(self.add(a.get(i).unwrap_or(&zero), b.get(i).unwrap_or(&zero))?);
        }
        trim(&mut out);
        Ok(out)
    }

    fn pmul(&mut self, a: &[Fp], b: &[Fp]) -> Result<Poly> {
        if a.is_empty() || b.is_empty() {
            return Ok(Vec::new());
        }
        if a.len() + b.len() > 34 {
            return Err(ExtensionError::UnsupportedSize);
        }
        let mut out = vec![self.zero(); a.len() + b.len() - 1];
        for (i, x) in a.iter().enumerate() {
            for (j, y) in b.iter().enumerate() {
                let z = self.mul(x, y)?;
                out[i + j] = self.add(&out[i + j], &z)?;
            }
        }
        trim(&mut out);
        Ok(out)
    }

    fn divrem(&mut self, a: &[Fp], b: &[Fp]) -> Result<(Poly, Poly)> {
        let leading = b.last().ok_or(ExtensionError::ZeroDivisor)?;
        if a.len() < b.len() {
            return Ok((Vec::new(), a.to_vec()));
        }
        let inv = if leading == &self.one() {
            self.one()
        } else {
            self.inverse(leading)?
        };
        let mut r = a.to_vec();
        let mut q = vec![self.zero(); a.len() - b.len() + 1];
        while r.len() >= b.len() {
            let offset = r.len() - b.len();
            let t = self.mul(&r[r.len() - 1], &inv)?;
            q[offset] = t.clone();
            for (x, y) in r[offset..].iter_mut().zip(b) {
                let z = self.mul(&t, y)?;
                *x = self.sub(x, &z)?;
            }
            trim(&mut r);
        }
        trim(&mut q);
        Ok((q, r))
    }

    fn exact(&mut self, a: &[Fp], b: &[Fp]) -> Result<Poly> {
        let (q, r) = self.divrem(a, b)?;
        require(r.is_empty())?;
        Ok(q)
    }

    fn monic(&mut self, a: &[Fp]) -> Result<Poly> {
        let Some(leading) = a.last() else {
            return Ok(Vec::new());
        };
        if leading == &self.one() {
            return Ok(a.to_vec());
        }
        let inv = self.inverse(leading)?;
        a.iter().map(|x| self.mul(x, &inv)).collect()
    }

    fn gcd(&mut self, mut a: Poly, mut b: Poly) -> Result<Poly> {
        while !b.is_empty() {
            let r = self.divrem(&a, &b)?.1;
            (a, b) = (b, r);
        }
        self.monic(&a)
    }

    fn derivative(&mut self, a: &[Fp]) -> Result<Poly> {
        let prime = self.field.modulus.prime();
        self.work.charge((a.len() * self.field.degree) as u64)?;
        let mut out: Poly = a
            .iter()
            .enumerate()
            .skip(1)
            .map(|(i, x)| x.scale(i as u32 % prime))
            .collect();
        trim(&mut out);
        Ok(out)
    }

    fn ppow(&mut self, a: &[Fp], mut k: u128, m: &[Fp]) -> Result<Poly> {
        let mut base = self.divrem(a, m)?.1;
        let mut out = vec![self.one()];
        while k > 0 {
            if k & 1 == 1 {
                let product = self.pmul(&out, &base)?;
                out = self.divrem(&product, m)?.1;
            }
            k >>= 1;
            if k > 0 {
                let product = self.pmul(&base, &base)?;
                base = self.divrem(&product, m)?.1;
            }
        }
        Ok(out)
    }

    // Rabin's criterion: x^(q^n)=x and no smaller prime-divisor degree.
    fn irreducible(&mut self, f: &[Fp]) -> Result<bool> {
        let n = f.len().saturating_sub(1);
        if n == 0 {
            return Ok(false);
        }
        let x = self.divrem(&self.x(), f)?.1;
        let mut h = x.clone();
        for j in 1..=n {
            h = self.ppow(&h, u128::from(self.field.order), f)?;
            if j < n && n.is_multiple_of(j) {
                let difference = self.psub(&h, &x)?;
                if self.gcd(f.to_vec(), difference)?.len() != 1 {
                    return Ok(false);
                }
            }
        }
        Ok(h == x)
    }

    fn root(&mut self, f: &[Fp]) -> Result<Poly> {
        let p = self.field.modulus.prime() as usize;
        let mut out = Vec::new();
        for (i, x) in f.iter().enumerate() {
            if i.is_multiple_of(p) {
                let mut value = x.clone();
                for _ in 1..self.field.degree {
                    value = self.power(&value, p as u128)?;
                }
                out.push(value);
            } else {
                require(x.is_zero())?;
            }
        }
        Ok(out)
    }

    fn square_free(
        &mut self,
        f: Poly,
        multiplier: usize,
        out: &mut Vec<(Poly, usize)>,
    ) -> Result<()> {
        if f.len() <= 1 {
            return Ok(());
        }
        let derivative = self.derivative(&f)?;
        let mut c = self.gcd(f.clone(), derivative)?;
        let mut w = self.exact(&f, &c)?;
        let mut i = 1;
        while w.len() > 1 {
            let y = self.gcd(w.clone(), c.clone())?;
            let z = self.exact(&w, &y)?;
            if z.len() > 1 {
                out.push((z, i * multiplier));
            }
            c = self.exact(&c, &y)?;
            w = y;
            i += 1;
        }
        if c.len() > 1 {
            let root = self.root(&c)?;
            self.square_free(root, multiplier * self.field.modulus.prime() as usize, out)?;
        }
        Ok(())
    }

    fn candidate(&self, mut index: u64, n: usize) -> Poly {
        let mut out = Vec::new();
        let p = u64::from(self.field.modulus.prime());
        for _ in 0..n {
            let mut digit = index % self.field.order;
            index /= self.field.order;
            let mut terms = Vec::new();
            for _ in 0..self.field.degree {
                terms.push((digit % p) as u32);
                digit /= p;
            }
            out.push(Fp::from_canonical(p as u32, terms));
        }
        trim(&mut out);
        out
    }

    fn equal_degree(
        &mut self,
        f: Poly,
        j: usize,
        multiplicity: usize,
        answer: &mut Factorization,
    ) -> Result<()> {
        let n = f.len() - 1;
        if n == j {
            answer.factors.push(self.factor(f, multiplicity));
            return Ok(());
        }
        let q = self.field.order;
        let prime = self.field.modulus.prime();
        let last = q.saturating_pow(n as u32).saturating_sub(1).min(4096);
        for index in q..=last {
            self.work.charge(1)?;
            let a = self.candidate(index, n);
            if a.len() <= 1 {
                continue;
            }
            let mut g = self.gcd(f.clone(), a.clone())?;
            if g.len() <= 1 || g.len() == f.len() {
                let z = if prime == 2 {
                    let mut trace = a.clone();
                    let mut h = a;
                    for _ in 1..self.field.degree * j {
                        h = self.ppow(&h, 2, &f)?;
                        trace = self.padd(&trace, &h)?;
                    }
                    trace
                } else {
                    let power = u128::from(q).pow(j as u32);
                    let h = self.ppow(&a, (power - 1) / 2, &f)?;
                    self.psub(&h, &[self.one()])?
                };
                g = self.gcd(f.clone(), z)?;
            }
            if g.len() > 1 && g.len() < f.len() {
                let other = self.exact(&f, &g)?;
                self.equal_degree(g, j, multiplicity, answer)?;
                self.equal_degree(other, j, multiplicity, answer)?;
                return Ok(());
            }
        }
        answer.unresolved.push(self.factor(f, multiplicity));
        Ok(())
    }

    fn distinct_degree(
        &mut self,
        mut f: Poly,
        multiplicity: usize,
        answer: &mut Factorization,
    ) -> Result<()> {
        let x = self.x();
        let mut h = x.clone();
        let mut j = 1;
        while 2 * j < f.len() {
            h = self.ppow(&h, u128::from(self.field.order), &f)?;
            let difference = self.psub(&h, &x)?;
            let g = self.gcd(f.clone(), difference)?;
            if g.len() > 1 {
                f = self.exact(&f, &g)?;
                self.equal_degree(g, j, multiplicity, answer)?;
                h = self.divrem(&h, &f)?.1;
            }
            j += 1;
        }
        if f.len() > 1 {
            answer.factors.push(self.factor(f, multiplicity));
        }
        Ok(())
    }

    fn factor(&self, p: Poly, multiplicity: usize) -> Factor {
        Factor {
            polynomial: self.field.poly(p),
            multiplicity,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factor {
    pub polynomial: Polynomial,
    pub multiplicity: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factorization {
    pub unit: Element,
    pub factors: Vec<Factor>,
    pub unresolved: Vec<Factor>,
}

fn check(
    c: &mut Core<'_>,
    f: &Polynomial,
    answer: &Factorization,
    irreducible: bool,
) -> Result<()> {
    let n = f.terms.len().saturating_sub(1);
    require(answer.factors.len() <= n && answer.unresolved.len() <= n)?;
    require(answer.factors.len() + answer.unresolved.len() <= n)?;
    c.field.check_element(&answer.unit)?;
    require(f.terms.last() == Some(&answer.unit.value))?;
    require(irreducible || answer.unresolved.is_empty())?;
    let mut product = vec![answer.unit.value.clone()];
    let mut seen: Vec<&[Fp]> = Vec::new();
    let mut degree = 0;
    for (i, factor) in answer.factors.iter().chain(&answer.unresolved).enumerate() {
        require(&factor.polynomial.field == c.field)?;
        let p = &factor.polynomial.terms;
        c.admit_len(p.len())?;
        require(p.len() > 1 && p.last() == Some(&c.one()))?;
        require((1..=n).contains(&factor.multiplicity))?;
        degree += (p.len() - 1) * factor.multiplicity;
        require(degree <= n)?;
        let derivative = c.derivative(p)?;
        require(c.gcd(p.clone(), derivative)?.len() == 1)?;
        if irreducible && i < answer.factors.len() {
            require(c.irreducible(p)?)?;
        }
        for prior in &seen {
            require(c.gcd(prior.to_vec(), p.clone())?.len() == 1)?;
        }
        seen.push(p);
        for _ in 0..factor.multiplicity {
            product = c.pmul(&product, p)?;
        }
    }
    require(product == f.terms)
}

fn decompose(ctx: &EvaluationContext, f: &Polynomial, split: bool) -> Result<Factorization> {
    let mut c = Core::new(ctx, &f.field)?;
    c.admit_len(f.terms.len())?;
    if split && f.field.order > 256 {
        return Err(ExtensionError::UnsupportedSize);
    }
    let unit = f.terms.last().ok_or(ExtensionError::InvalidInput)?;
    let mut answer = Factorization {
        unit: f.field.wrap(unit.clone()),
        factors: Vec::new(),
        unresolved: Vec::new(),
    };
    let mut blocks = Vec::new();
    let monic = c.monic(&f.terms)?;
    c.square_free(monic, 1, &mut blocks)?;
    for (p, multiplicity) in blocks {
        if split {
            c.distinct_degree(p, multiplicity, &mut answer)?;
        } else {
            answer.factors.push(c.factor(p, multiplicity));
        }
    }
    check(&mut c, f, &answer, split)?;
    Ok(answer)
}

pub fn square_free(ctx: &EvaluationContext, f: &Polynomial) -> Result<Factorization> {
    decompose(ctx, f, false)
}

/// Bounded DDF/EDF; unresolved blocks are never labeled irreducible.
pub fn factor(ctx: &EvaluationContext, f: &Polynomial) -> Result<Factorization> {
    decompose(ctx, f, true)
}

pub fn verify(
    ctx: &EvaluationContext,
    f: &Polynomial,
    answer: &Factorization,
    irreducible: bool,
) -> Result<()> {
    let mut c = Core::new(ctx, &f.field)?;
    c.admit_len(f.terms.len())?;
    require(!f.terms.is_empty())?;
    if irreducible && f.field.order > 256 {
        return Err(ExtensionError::UnsupportedSize);
    }
    check(&mut c, f, answer, irreducible)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn field_and_inverse_frobenius() {
        let c = EvaluationContext::default();
        let f = Field::new(&c, 2, &[1, 1, 1]).unwrap();
        let a = f.element(&c, &[0, 1]).unwrap();
        let a2 = f.element(&c, &[1, 1]).unwrap();
        assert_eq!(f.multiply(&c, &a, &a).unwrap(), a2);
        assert_eq!(f.inverse(&c, &a).unwrap(), a2);
        assert_eq!(f.frobenius(&c, &a2).unwrap(), a);
        assert_eq!(f.power(&c, &a, 4).unwrap(), a);
        assert!(Field::new(&c, 2, &[1, 0, 1]).is_err());
        let other = Field::new(&c, 3, &[1, 0, 1]).unwrap();
        let foreign = other.element(&c, &[1]).unwrap();
        assert!(f.add(&c, &a, &foreign).is_err());
        let zero = f.element(&c, &[]).unwrap();
        assert!(f.inverse(&c, &zero).is_err());
        let one = f.element(&c, &[1]).unwrap();
        let p = f.polynomial(&c, &[a, zero, one.clone()]).unwrap();
        let mut proof = square_free(&c, &p).unwrap();
        assert_eq!(proof.factors[0].multiplicity, 2);
        assert_eq!(proof.factors[0].polynomial.coefficients(), [a2, one]);
        proof.factors[0].multiplicity = 1;
        assert!(verify(&c, &p, &proof, false).is_err());
    }

    #[test]
    fn extension_factorization_and_multiplicity() {
        let c = EvaluationContext::default();
        let f = Field::new(&c, 2, &[1, 1, 1]).unwrap();
        let one = f.element(&c, &[1]).unwrap();
        let p = f.polynomial(&c, &[one.clone(), one.clone(), one]).unwrap();
        let proof = factor(&c, &p).unwrap();
        assert_eq!(proof.factors.len(), 2);
        assert!(proof.unresolved.is_empty());
        verify(&c, &p, &proof, true).unwrap();
        let f = Field::new(&c, 3, &[1, 0, 1]).unwrap();
        let one = f.element(&c, &[1]).unwrap();
        let two = f.element(&c, &[2]).unwrap();
        let zero = f.element(&c, &[]).unwrap();
        let terms = [
            one.clone(),
            zero.clone(),
            zero.clone(),
            two,
            zero.clone(),
            zero,
            one,
        ];
        let p = f.polynomial(&c, &terms).unwrap();
        let proof = square_free(&c, &p).unwrap();
        assert_eq!(proof.factors.len(), 1);
        assert_eq!(proof.factors[0].multiplicity, 6);
    }
}
