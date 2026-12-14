//! Principal matrix functions for rational symmetric positive-definite A.
//! All arithmetic and spectral checks share a WorkBudget. A spectral
//! norm remainder bounds the absolute error of each entry.
use super::*;

const MAX_TERMS: usize = 512;
const MAX_REFINEMENT: usize = 256;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Function {
    Sqrt,
    Log,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enclosure {
    pub function: Function,
    pub spectral_lower: Rational,
    pub spectral_upper: Rational,
    /// Number of nonconstant sqrt terms, or number of atanh log terms.
    pub terms: usize,
    pub radius: Rational,
    pub lower: Rows,
    pub upper: Rows,
}

fn positive(x: &Rational) -> bool {
    x.numerator() > &Integer::zero()
}

fn abs(x: &Rational) -> Rational {
    if positive(x) { x.clone() } else { -x }
}

fn identity(n: usize) -> Rows {
    let mut m = vec![vec![q(0); n]; n];
    for (i, row) in m.iter_mut().enumerate() {
        row[i] = q(1);
    }
    m
}

fn product(work: &mut WorkBudget, a: &Rows, b: &Rows) -> Result<Rows, Error> {
    let mut result = vec![vec![q(0); a.len()]; a.len()];
    for (row, out) in a.iter().zip(&mut result) {
        for (j, x) in out.iter_mut().enumerate() {
            *x = dot(work, row, b.iter().map(|r| &r[j]))?;
        }
    }
    Ok(result)
}

fn accumulate(
    work: &mut WorkBudget,
    sum: &mut Rows,
    power: &Rows,
    coefficient: &Rational,
) -> Result<(), Error> {
    for (s, x) in sum.iter_mut().flatten().zip(power.iter().flatten()) {
        let term = work.multiply_scalar(coefficient, x)?;
        *s = work.add_scalar(s, &term)?;
    }
    Ok(())
}

fn norm(work: &mut WorkBudget, a: &ExactMatrix) -> Result<Rational, Error> {
    let mut bound = q(0);
    for row in a.rows() {
        let mut total = q(0);
        for x in row {
            total = work.add_scalar(&total, &abs(x))?;
        }
        if positive(&work.subtract_scalar(&total, &bound)?) {
            bound = total;
        }
    }
    Ok(bound)
}

fn shifted_positive(
    work: &mut WorkBudget,
    a: &ExactMatrix,
    lower: &Rational,
) -> Result<bool, Error> {
    let mut shifted = a.rows().to_vec();
    for (i, row) in shifted.iter_mut().enumerate() {
        row[i] = work.subtract_scalar(&row[i], lower)?;
    }
    Ok(matches!(ldl(work, &shifted)?, Definiteness::Positive(_)))
}

fn spectral_lower(
    work: &mut WorkBudget,
    a: &ExactMatrix,
    upper: &Rational,
) -> Result<Rational, Error> {
    if !shifted_positive(work, a, &q(0))? {
        return Err(Error::NotPositiveDefinite);
    }
    let mut lower = work.quotient(upper, &q(2))?;
    for _ in 0..=MAX_REFINEMENT {
        if shifted_positive(work, a, &lower)? {
            return Ok(lower);
        }
        lower = work.quotient(&lower, &q(2))?;
    }
    Err(Error::UnsupportedSize)
}

// Choose a positive rational s=2^k with s^2 >= upper, and s^2/4 < upper.
// Then sqrt(s^2)=s exactly, so no separate scalar sqrt call is needed.
fn square_scale(work: &mut WorkBudget, upper: &Rational) -> Result<(Rational, Rational), Error> {
    let mut s = q(1);
    let mut c = q(1);
    for _ in 0..=MAX_REFINEMENT {
        if positive(&work.subtract_scalar(upper, &c)?) {
            s = work.multiply_scalar(&s, &q(2))?;
            c = work.multiply_scalar(&c, &q(4))?;
            continue;
        }
        let next = work.quotient(&c, &q(4))?;
        if positive(&work.subtract_scalar(upper, &next)?) {
            return Ok((s, c));
        }
        c = next;
        s = work.quotient(&s, &q(2))?;
    }
    Err(Error::UnsupportedSize)
}

fn all_zero(m: &Rows) -> bool {
    m.iter().flatten().all(|x| *x == q(0))
}

struct Series {
    sum: Rows,
    radius: Rational,
    terms: usize,
}

fn stop(
    work: &mut WorkBudget,
    radius: &Rational,
    width: &Rational,
    terms: usize,
    requested: Option<usize>,
) -> Result<bool, Error> {
    if requested.is_some_and(|n| n != terms) {
        return Ok(false);
    }
    let diameter = work.multiply_scalar(radius, &q(2))?;
    let fits = !positive(&work.subtract_scalar(&diameter, width)?);
    if requested.is_some() {
        require(fits)?;
    }
    Ok(fits)
}

fn sqrt_series(
    work: &mut WorkBudget,
    a: &ExactMatrix,
    lower: &Rational,
    upper: &Rational,
    width: &Rational,
    requested: Option<usize>,
) -> Result<Series, Error> {
    let (s, c) = square_scale(work, upper)?;
    let n = a.row_count();
    let mut x = identity(n);
    for (row, arow) in x.iter_mut().zip(a.rows()) {
        for (slot, value) in row.iter_mut().zip(arow) {
            let scaled = work.quotient(value, &c)?;
            *slot = work.subtract_scalar(slot, &scaled)?;
        }
    }
    // 0 <= X <= (1-lower/c)I. Coefficients of the binomial tail
    // after the constant have absolute value <=1.
    let lower_scaled = work.quotient(lower, &c)?;
    let ratio = if all_zero(&x) {
        q(0)
    } else {
        work.subtract_scalar(&q(1), &lower_scaled)?
    };
    let denominator = work.subtract_scalar(&q(1), &ratio)?;
    require(!positive(&(-&ratio)) && positive(&denominator))?;
    let mut sum = identity(n);
    for (i, row) in sum.iter_mut().enumerate() {
        row[i] = s.clone();
    }
    let mut power = identity(n);
    let mut tail_power = ratio.clone();
    let mut coefficient = work.quotient(&s, &q(2))?;
    for terms in 0..=MAX_TERMS {
        let scaled = work.multiply_scalar(&s, &tail_power)?;
        let radius = work.quotient(&scaled, &denominator)?;
        if stop(work, &radius, width, terms, requested)? {
            return Ok(Series { sum, radius, terms });
        }
        if terms == MAX_TERMS {
            break;
        }
        power = product(work, &power, &x)?;
        accumulate(work, &mut sum, &power, &(-&coefficient))?;
        let k = terms + 1;
        let next = work.multiply_scalar(&coefficient, &q(2 * k - 1))?;
        coefficient = work.quotient(&next, &q(2 * k + 2))?;
        tail_power = work.multiply_scalar(&tail_power, &ratio)?;
    }
    Err(Error::UnsupportedSize)
}

// Y=(A+I)^-1(A-I) is symmetric and commutes with A. Its eigenvalues
// (lambda-1)/(lambda+1) have absolute value bounded by the larger
// endpoint magnitude. log(A)=2*atanh(Y), all rational coefficients.
fn cayley(work: &mut WorkBudget, a: &ExactMatrix) -> Result<Rows, Error> {
    let n = a.row_count();
    let mut plus = a.rows().to_vec();
    let mut minus = plus.clone();
    for (i, (p, m)) in plus.iter_mut().zip(&mut minus).enumerate() {
        p[i] = work.add_scalar(&p[i], &q(1))?;
        m[i] = work.subtract_scalar(&m[i], &q(1))?;
    }
    let mut y = vec![vec![q(0); n]; n];
    for j in 0..n {
        let rhs: Vec<_> = minus.iter().map(|r| r[j].clone()).collect();
        let solved = solve_rows(work, &plus, &rhs)?;
        let LinearSystemSolution::Unique(col) = solved.solution else {
            return Err(Error::InvalidCertificate);
        };
        for (row, value) in y.iter_mut().zip(col) {
            row[j] = value;
        }
    }
    require(product(work, &plus, &y)? == minus)?;
    require(
        y.iter()
            .enumerate()
            .all(|(i, row)| row.iter().take(i).enumerate().all(|(j, v)| *v == y[j][i])),
    )?;
    Ok(y)
}

fn cayley_abs(work: &mut WorkBudget, x: &Rational) -> Result<Rational, Error> {
    let numerator = work.subtract_scalar(x, &q(1))?;
    let denominator = work.add_scalar(x, &q(1))?;
    Ok(abs(&work.quotient(&numerator, &denominator)?))
}

fn log_series(
    work: &mut WorkBudget,
    a: &ExactMatrix,
    lower: &Rational,
    upper: &Rational,
    width: &Rational,
    requested: Option<usize>,
) -> Result<Series, Error> {
    let y = cayley(work, a)?;
    let l = cayley_abs(work, lower)?;
    let u = cayley_abs(work, upper)?;
    let ratio = if all_zero(&y) {
        q(0)
    } else if positive(&work.subtract_scalar(&l, &u)?) {
        l
    } else {
        u
    };
    let ratio2 = work.multiply_scalar(&ratio, &ratio)?;
    let denominator = work.subtract_scalar(&q(1), &ratio2)?;
    require(positive(&denominator))?;
    let y2 = product(work, &y, &y)?;
    let n = a.row_count();
    let mut sum = vec![vec![q(0); n]; n];
    let mut power = y;
    let mut tail_power = ratio;
    for terms in 0..=MAX_TERMS {
        let scaled = work.multiply_scalar(&q(2), &tail_power)?;
        let tail_den = work.multiply_scalar(&q(2 * terms + 1), &denominator)?;
        let radius = work.quotient(&scaled, &tail_den)?;
        if stop(work, &radius, width, terms, requested)? {
            return Ok(Series { sum, radius, terms });
        }
        if terms == MAX_TERMS {
            break;
        }
        let coefficient = work.quotient(&q(2), &q(2 * terms + 1))?;
        accumulate(work, &mut sum, &power, &coefficient)?;
        power = product(work, &power, &y2)?;
        tail_power = work.multiply_scalar(&tail_power, &ratio2)?;
    }
    Err(Error::UnsupportedSize)
}

fn series(
    work: &mut WorkBudget,
    a: &ExactMatrix,
    lower: &Rational,
    upper: &Rational,
    function: Function,
    width: &Rational,
    terms: Option<usize>,
) -> Result<Series, Error> {
    match function {
        Function::Sqrt => sqrt_series(work, a, lower, upper, width, terms),
        Function::Log => log_series(work, a, lower, upper, width, terms),
    }
}

fn endpoints(
    ctx: &EvaluationContext,
    work: &mut WorkBudget,
    s: &Series,
) -> Result<(Rows, Rows), Error> {
    let mut lower = s.sum.clone();
    let mut upper = s.sum.clone();
    for ((l, u), x) in lower
        .iter_mut()
        .flatten()
        .zip(upper.iter_mut().flatten())
        .zip(s.sum.iter().flatten())
    {
        *l = work.subtract_scalar(x, &s.radius)?;
        *u = work.add_scalar(x, &s.radius)?;
        ctx.check_rational(l)?;
        ctx.check_rational(u)?;
    }
    Ok((lower, upper))
}

fn prepare(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    width: &Rational,
) -> Result<WorkBudget, Error> {
    symmetric(a)?;
    let mut work = input(ctx, a)?;
    admit(ctx, &mut work, std::slice::from_ref(width))?;
    if !positive(width) {
        return Err(Error::InvalidInput);
    }
    Ok(work)
}

fn check(
    ctx: &EvaluationContext,
    work: &mut WorkBudget,
    a: &ExactMatrix,
    width: &Rational,
    r: &Enclosure,
) -> Result<(), Error> {
    let n = a.row_count();
    require(r.terms <= MAX_TERMS)?;
    admit(
        ctx,
        work,
        &[
            r.spectral_lower.clone(),
            r.spectral_upper.clone(),
            r.radius.clone(),
        ],
    )?;
    require(positive(&r.spectral_lower) && r.radius.numerator() >= &Integer::zero())?;
    require(norm(work, a)? == r.spectral_upper)?;
    require(shifted_positive(work, a, &r.spectral_lower)?)?;
    for m in [&r.lower, &r.upper] {
        require(m.len() == n && m.iter().all(|row| row.len() == n))?;
        for row in m {
            admit(ctx, work, row)?;
        }
    }
    let s = series(
        work,
        a,
        &r.spectral_lower,
        &r.spectral_upper,
        r.function,
        width,
        Some(r.terms),
    )?;
    let (lower, upper) = endpoints(ctx, work, &s)?;
    require(s.terms == r.terms && s.radius == r.radius && lower == r.lower && upper == r.upper)
}

/// Compute a closed enclosure of every entry, or refuse on a work/term cap.
pub fn enclose(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    function: Function,
    width: &Rational,
) -> Result<Enclosure, Error> {
    let mut work = prepare(ctx, a, width)?;
    let upper = norm(&mut work, a)?;
    let lower = spectral_lower(&mut work, a, &upper)?;
    let s = series(&mut work, a, &lower, &upper, function, width, None)?;
    let (lo, hi) = endpoints(ctx, &mut work, &s)?;
    let result = Enclosure {
        function,
        spectral_lower: lower,
        spectral_upper: upper,
        terms: s.terms,
        radius: s.radius,
        lower: lo,
        upper: hi,
    };
    check(ctx, &mut work, a, width, &result)?;
    Ok(result)
}

pub fn verify(
    ctx: &EvaluationContext,
    a: &ExactMatrix,
    function: Function,
    width: &Rational,
    result: &Enclosure,
) -> Result<(), Error> {
    require(function == result.function)?;
    check(ctx, &mut prepare(ctx, a, width)?, a, width, result)
}

#[test]
fn principal_diagonal_and_identity() {
    let ctx = EvaluationContext::default();
    let a = ExactMatrix::new(&ctx, vec![vec![q(1), q(0)], vec![q(0), q(4)]]).unwrap();
    let width = Rational::new(1.into(), 32.into()).unwrap();
    let mut root = enclose(&ctx, &a, Function::Sqrt, &width).unwrap();
    for (i, value) in [q(1), q(2)].iter().enumerate() {
        assert!(!positive(&(&root.lower[i][i] - value)));
        assert!(!positive(&(value - &root.upper[i][i])));
    }
    verify(&ctx, &a, Function::Sqrt, &width, &root).unwrap();
    root.radius = q(0);
    assert!(verify(&ctx, &a, Function::Sqrt, &width, &root).is_err());
    let log = enclose(&ctx, &a, Function::Log, &width).unwrap();
    let low = Rational::new(138.into(), 100.into()).unwrap();
    let high = Rational::new(139.into(), 100.into()).unwrap();
    assert!(!positive(&(&log.lower[1][1] - &high)));
    assert!(!positive(&(&low - &log.upper[1][1])));
    verify(&ctx, &a, Function::Log, &width, &log).unwrap();
    let id = ExactMatrix::identity(&ctx, 2).unwrap();
    let r = enclose(&ctx, &id, Function::Sqrt, &width).unwrap();
    assert_eq!(r.lower, id.rows());
    assert_eq!(r.upper, id.rows());
    let r = enclose(&ctx, &id, Function::Log, &width).unwrap();
    assert_eq!(r.lower, vec![vec![q(0); 2]; 2]);
    assert_eq!(r.lower, r.upper);
    let indefinite = ExactMatrix::new(&ctx, vec![vec![-q(1)]]).unwrap();
    assert_eq!(
        enclose(&ctx, &indefinite, Function::Log, &width),
        Err(Error::NotPositiveDefinite)
    );
}

#[test]
fn nondiagonal_is_not_entrywise() {
    let ctx = EvaluationContext::default();
    let a = ExactMatrix::new(&ctx, vec![vec![q(5), q(4)], vec![q(4), q(5)]]).unwrap();
    let width = Rational::new(1.into(), 8.into()).unwrap();
    let r = enclose(&ctx, &a, Function::Sqrt, &width).unwrap();
    for (i, row) in [vec![q(2), q(1)], vec![q(1), q(2)]].iter().enumerate() {
        for (j, value) in row.iter().enumerate() {
            assert!(!positive(&(&r.lower[i][j] - value)));
            assert!(!positive(&(value - &r.upper[i][j])));
        }
    }
}
