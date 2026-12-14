//! Certified spectrum of a symmetric rational pencil A - tB, B positive definite.
//! Congruence preserves inertia, so counts are exact even at a repeated root.
//! A bracket (lower, upper] carries the difference of the two cumulative counts.
use super::*;

const MAX_ORDER: usize = 16;
const MAX_DEPTH: usize = 128;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Inertia {
    pub negative: usize,
    pub zero: usize,
    pub positive: usize,
}

impl Inertia {
    fn through(self) -> usize {
        self.negative + self.zero
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bracket {
    pub lower: Rational,
    pub upper: Rational,
    pub lower_inertia: Inertia,
    pub upper_inertia: Inertia,
    pub multiplicity: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spectrum {
    /// B - mass_lower I is positive definite, so lambda_min(B) > mass_lower.
    pub mass_lower: Rational,
    /// Disjoint half-open intervals, sorted; empty gaps are omitted.
    pub brackets: Vec<Bracket>,
}

fn positive(x: &Rational) -> bool {
    x.numerator() > &Integer::zero()
}

fn symmetric(a: &ExactMatrix) -> bool {
    a.row_count() == a.column_count()
        && a.rows().iter().enumerate().all(|(i, row)| {
            row.iter()
                .take(i)
                .enumerate()
                .all(|(j, x)| *x == a.rows()[j][i])
        })
}

fn prepare(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    mass: &ExactMatrix,
) -> Result<WorkBudget, Error> {
    if a.row_count() > MAX_ORDER {
        return Err(Error::UnsupportedSize);
    }
    if !symmetric(a) || !symmetric(mass) || a.row_count() != mass.row_count() {
        return Err(Error::InvalidInput);
    }
    let mut work = input(ctx, a)?;
    for row in mass.rows() {
        admit(ctx, &mut work, row)?;
    }
    Ok(work)
}

// Symmetric elimination is a congruence. A nonzero diagonal pivot splits
// off its sign and its Schur complement. If every diagonal is zero, a
// nonzero off-diagonal entry supplies a nonsingular 2x2 block [[0,c],[c,0]]
// with one positive and one negative eigenvalue. Its inverse is exact.
fn inertia(work: &mut WorkBudget, mut s: Rows) -> Result<Inertia, Error> {
    let mut answer = Inertia {
        negative: 0,
        zero: 0,
        positive: 0,
    };
    while !s.is_empty() {
        let n = s.len();
        work.charge((n * n) as u64)?;
        if let Some(k) = (0..n).find(|&i| s[i][i] != q(0)) {
            s.swap(0, k);
            for row in &mut s {
                row.swap(0, k);
            }
            let d = s[0][0].clone();
            if positive(&d) {
                answer.positive += 1;
            } else {
                answer.negative += 1;
            }
            let mut next = vec![vec![q(0); n - 1]; n - 1];
            for (i, row) in next.iter_mut().enumerate() {
                let ratio = work.quotient(&s[i + 1][0], &d)?;
                for (j, slot) in row.iter_mut().enumerate() {
                    let term = work.multiply_scalar(&ratio, &s[0][j + 1])?;
                    *slot = work.subtract_scalar(&s[i + 1][j + 1], &term)?;
                }
            }
            s = next;
        } else if let Some((i, j)) =
            (0..n).find_map(|i| ((i + 1)..n).find(|&j| s[i][j] != q(0)).map(|j| (i, j)))
        {
            // i < j, hence moving i to 0 never moves j.
            s.swap(0, i);
            for row in &mut s {
                row.swap(0, i);
            }
            s.swap(1, j);
            for row in &mut s {
                row.swap(1, j);
            }
            let c = s[0][1].clone();
            answer.positive += 1;
            answer.negative += 1;
            let mut next = vec![vec![q(0); n - 2]; n - 2];
            for (i, row) in next.iter_mut().enumerate() {
                let first = work.quotient(&s[i + 2][1], &c)?;
                let second = work.quotient(&s[i + 2][0], &c)?;
                for (j, slot) in row.iter_mut().enumerate() {
                    let left = work.multiply_scalar(&first, &s[0][j + 2])?;
                    let right = work.multiply_scalar(&second, &s[1][j + 2])?;
                    let term = work.add_scalar(&left, &right)?;
                    *slot = work.subtract_scalar(&s[i + 2][j + 2], &term)?;
                }
            }
            s = next;
        } else {
            answer.zero += n;
            break;
        }
    }
    Ok(answer)
}

fn pencil(
    work: &mut WorkBudget,
    a: &ExactMatrix,
    mass: &ExactMatrix,
    t: &Rational,
) -> Result<Inertia, Error> {
    let mut s = a.rows().to_vec();
    for (row, brow) in s.iter_mut().zip(mass.rows()) {
        for (x, y) in row.iter_mut().zip(brow) {
            let scaled = work.multiply_scalar(t, y)?;
            *x = work.subtract_scalar(x, &scaled)?;
        }
    }
    inertia(work, s)
}

fn shifted_mass_positive(
    work: &mut WorkBudget,
    mass: &ExactMatrix,
    lower: &Rational,
) -> Result<bool, Error> {
    let mut shifted = mass.rows().to_vec();
    for (i, row) in shifted.iter_mut().enumerate() {
        row[i] = work.subtract_scalar(&row[i], lower)?;
    }
    // The existing LDL generator verifies its factor before returning.
    Ok(matches!(
        factors::ldl(work, &shifted)?,
        factors::Definiteness::Positive(_)
    ))
}

fn check_lower(
    ctx: &EvaluationContext,
    work: &mut WorkBudget,
    mass: &ExactMatrix,
    lower: &Rational,
) -> Result<(), Error> {
    admit(ctx, work, std::slice::from_ref(lower))?;
    require(positive(lower))?;
    require(shifted_mass_positive(work, mass, lower)?)
}

fn find_lower(work: &mut WorkBudget, mass: &ExactMatrix) -> Result<Rational, Error> {
    if !shifted_mass_positive(work, mass, &q(0))? {
        return Err(Error::NotPositiveDefinite);
    }
    let mut lower = q(1);
    for _ in 0..=MAX_DEPTH {
        if shifted_mass_positive(work, mass, &lower)? {
            return Ok(lower);
        }
        lower = work.quotient(&lower, &q(2))?;
    }
    Err(Error::UnsupportedSize)
}

fn outer(work: &mut WorkBudget, a: &ExactMatrix, lower: &Rational) -> Result<Rational, Error> {
    let mut norm = q(0);
    for row in a.rows() {
        let mut sum = q(0);
        for x in row {
            let magnitude = if positive(x) { x.clone() } else { -x };
            sum = work.add_scalar(&sum, &magnitude)?;
        }
        if positive(&work.subtract_scalar(&sum, &norm)?) {
            norm = sum;
        }
    }
    let bound = work.quotient(&norm, lower)?;
    Ok(work.add_scalar(&bound, &q(1))?)
}

fn check(
    ctx: &EvaluationContext,
    work: &mut WorkBudget,
    a: &ExactMatrix,
    mass: &ExactMatrix,
    width: &Rational,
    result: &Spectrum,
) -> Result<(), Error> {
    let n = a.row_count();
    require(!result.brackets.is_empty() && result.brackets.len() <= n)?;
    check_lower(ctx, work, mass, &result.mass_lower)?;
    let mut count = 0usize;
    let mut prior: Option<&Rational> = None;
    for r in &result.brackets {
        admit(ctx, work, &[r.lower.clone(), r.upper.clone()])?;
        let gap = work.subtract_scalar(&r.upper, &r.lower)?;
        require(positive(&gap) && !positive(&work.subtract_scalar(&gap, width)?))?;
        if let Some(p) = prior {
            require(!positive(&work.subtract_scalar(p, &r.lower)?))?;
        }
        let l = pencil(work, a, mass, &r.lower)?;
        let u = pencil(work, a, mass, &r.upper)?;
        require(l == r.lower_inertia && u == r.upper_inertia)?;
        let k = u
            .through()
            .checked_sub(l.through())
            .ok_or(Error::InvalidCertificate)?;
        require(k > 0 && k == r.multiplicity)?;
        count = count.checked_add(k).ok_or(Error::InvalidCertificate)?;
        require(count <= n)?;
        prior = Some(&r.upper);
    }
    // SPD reduction to a real symmetric matrix proves that the spectrum
    // has exactly n real eigenvalues counted with algebraic multiplicity.
    // Disjoint intervals and their verified counts therefore prove coverage.
    require(count == n)
}

/// Certified multiplicity-counted spectral brackets, not floating point eigenvalues.
pub fn spectrum(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    mass: &ExactMatrix,
    width: &Rational,
) -> Result<Spectrum, Error> {
    let mut work = prepare(ctx, a, mass)?;
    admit(ctx, &mut work, std::slice::from_ref(width))?;
    if !positive(width) {
        return Err(Error::InvalidInput);
    }
    let lower = find_lower(&mut work, mass)?;
    let bound = outer(&mut work, a, &lower)?;
    let left = -&bound;
    let l = pencil(&mut work, a, mass, &left)?;
    let u = pencil(&mut work, a, mass, &bound)?;
    require(l.through() == 0 && u.negative == a.row_count())?;
    let mut todo = vec![(left, bound, l, u, 0usize)];
    let mut brackets = Vec::new();
    while let Some((left, right, l, u, depth)) = todo.pop() {
        let count = u
            .through()
            .checked_sub(l.through())
            .ok_or(Error::InvalidCertificate)?;
        if count == 0 {
            continue;
        }
        let gap = work.subtract_scalar(&right, &left)?;
        if !positive(&work.subtract_scalar(&gap, width)?) {
            brackets.push(Bracket {
                lower: left,
                upper: right,
                lower_inertia: l,
                upper_inertia: u,
                multiplicity: count,
            });
            continue;
        }
        if depth == MAX_DEPTH {
            return Err(Error::UnsupportedSize);
        }
        let sum = work.add_scalar(&left, &right)?;
        let mid = work.quotient(&sum, &q(2))?;
        let m = pencil(&mut work, a, mass, &mid)?;
        require(l.through() <= m.through() && m.through() <= u.through())?;
        if m.through() < u.through() {
            todo.push((mid.clone(), right, m, u, depth + 1));
        }
        if l.through() < m.through() {
            todo.push((left, mid, l, m, depth + 1));
        }
    }
    let result = Spectrum {
        mass_lower: lower,
        brackets,
    };
    check(ctx, &mut work, a, mass, width, &result)?;
    Ok(result)
}

pub fn verify(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    mass: &ExactMatrix,
    width: &Rational,
    result: &Spectrum,
) -> Result<(), Error> {
    let mut work = prepare(ctx, a, mass)?;
    admit(ctx, &mut work, std::slice::from_ref(width))?;
    if !positive(width) {
        return Err(Error::InvalidInput);
    }
    check(ctx, &mut work, a, mass, width, result)
}

/// Squared distance from t to at least one generalized eigenvalue.
/// If B > mI, C=B^-1/2 A B^-1/2 and w=B^1/2 v, then
/// ||(C-tI)w||^2 / ||w||^2 <= ||Av-tBv||^2/(m v^T Bv).
/// This neither identifies a cluster nor proves an eigenbasis.
pub fn residual_distance_squared(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    mass: &ExactMatrix,
    mass_lower: &Rational,
    t: &Rational,
    v: &[Rational],
) -> Result<Rational, Error> {
    let mut work = prepare(ctx, a, mass)?;
    if v.len() != a.row_count() || v.iter().all(|x| *x == q(0)) {
        return Err(Error::InvalidInput);
    }
    admit(ctx, &mut work, v)?;
    admit(ctx, &mut work, std::slice::from_ref(t))?;
    check_lower(ctx, &mut work, mass, mass_lower)?;
    let av = apply(&mut work, a.rows(), v)?;
    let bv = apply(&mut work, mass.rows(), v)?;
    let mut residual = q(0);
    for (x, y) in av.iter().zip(&bv) {
        let scaled = work.multiply_scalar(t, y)?;
        let r = work.subtract_scalar(x, &scaled)?;
        let rr = work.multiply_scalar(&r, &r)?;
        residual = work.add_scalar(&residual, &rr)?;
    }
    let norm = dot(&mut work, v, bv.iter())?;
    require(positive(&norm))?;
    let denominator = work.multiply_scalar(mass_lower, &norm)?;
    let bound = work.quotient(&residual, &denominator)?;
    ctx.check_rational(&bound)?;
    Ok(bound)
}

#[test]
fn counted_generalized_brackets_and_residual() {
    let ctx = EvaluationContext::default();
    let a = ExactMatrix::new(&ctx, vec![vec![q(2), q(0)], vec![q(0), q(6)]]).unwrap();
    let b = ExactMatrix::new(&ctx, vec![vec![q(1), q(0)], vec![q(0), q(2)]]).unwrap();
    let width = Rational::new(1.into(), 8.into()).unwrap();
    let mut s = spectrum(&ctx, &a, &b, &width).unwrap();
    assert_eq!(s.brackets.len(), 2);
    for (r, x) in s.brackets.iter().zip([q(2), q(3)]) {
        assert!(positive(&(&x - &r.lower)));
        assert!(!positive(&(&x - &r.upper)));
        assert_eq!(r.multiplicity, 1);
    }
    assert_eq!(
        residual_distance_squared(&ctx, &a, &b, &s.mass_lower, &q(2), &[q(1), q(0)]).unwrap(),
        q(0)
    );
    verify(&ctx, &a, &b, &width, &s).unwrap();
    s.brackets[0].multiplicity = 2;
    assert!(verify(&ctx, &a, &b, &width, &s).is_err());
}

#[test]
fn repeated_boundary_and_indefinite_pivot() {
    let ctx = EvaluationContext::default();
    let b = ExactMatrix::identity(&ctx, 2).unwrap();
    let a = ExactMatrix::new(&ctx, vec![vec![q(0), q(1)], vec![q(1), q(0)]]).unwrap();
    let mut work = prepare(&ctx, &a, &b).unwrap();
    assert_eq!(
        pencil(&mut work, &a, &b, &q(0)).unwrap(),
        Inertia {
            negative: 1,
            zero: 0,
            positive: 1
        }
    );
    let s = spectrum(&ctx, &b, &b, &q(1)).unwrap();
    assert_eq!(s.brackets.len(), 1);
    assert_eq!(s.brackets[0].multiplicity, 2);
    assert_eq!(
        spectrum(&ctx, &b, &a, &q(1)),
        Err(Error::NotPositiveDefinite)
    );
    let singular = ExactMatrix::new(&ctx, vec![vec![q(1), q(0)], vec![q(0), q(0)]]).unwrap();
    assert_eq!(
        spectrum(&ctx, &b, &singular, &q(1)),
        Err(Error::NotPositiveDefinite)
    );
    assert!(residual_distance_squared(&ctx, &a, &b, &q(2), &q(1), &[q(1), q(0)]).is_err());
}
