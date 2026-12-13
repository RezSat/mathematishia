//! Natural-order exact sparse LDLᵀ, with a positive factor or a
//! nonzero direction of nonpositive quadratic form.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Factor {
    pub lower: Sparse,
    pub diagonal: Vec<Rational>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Positive(Box<Factor>),
    NotPositive {
        direction: Vec<Rational>,
        quadratic: Rational,
    },
}

fn admit_matrix(ctx: &EvaluationContext, b: &mut WorkBudget, a: &Sparse) -> Result<(), Error> {
    if a.rows > 128 {
        return Err(Error::UnsupportedSize);
    }
    a.validate(ctx, b)?;
    if a.rows != a.cols || a.transposed(b)? != *a {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn check(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    a: &Sparse,
    out: &Outcome,
) -> Result<(), Error> {
    let n = a.rows;
    match out {
        Outcome::Positive(f) => check_factor(ctx, b, a, f),
        Outcome::NotPositive {
            direction,
            quadratic,
        } => {
            require(direction.len() == n && direction.iter().any(|x| *x != q(0)))?;
            admit(ctx, b, direction)?;
            admit(ctx, b, std::slice::from_ref(quadratic))?;
            let av = a.apply(b, direction)?;
            require(dot(b, direction, av.iter())? == *quadratic)?;
            require(quadratic.numerator() <= &Integer::zero())
        }
    }
}

fn check_factor(
    ctx: &EvaluationContext,
    b: &mut WorkBudget,
    a: &Sparse,
    f: &Factor,
) -> Result<(), Error> {
    let n = a.rows;
    require(f.lower.rows == n && f.lower.cols == n && f.diagonal.len() == n)?;
    f.lower.validate(ctx, b)?;
    admit(ctx, b, &f.diagonal)?;
    require(f.diagonal.iter().all(|x| x.numerator() > &Integer::zero()))?;
    let mut ld = f.lower.clone();
    for i in 0..n {
        let r = f.lower.range(i);
        require(!r.is_empty())?;
        let last = r.end - 1;
        require(f.lower.indices[last] == i && f.lower.values[last] == q(1))?;
        for k in r {
            ld.values[k] = b.multiply_scalar(&ld.values[k], &f.diagonal[ld.indices[k]])?;
        }
    }
    let t = f.lower.transposed(b)?;
    require(ld.gustavson(b, &t)? == *a)
}

pub fn verify(ctx: &EvaluationContext, a: &Sparse, out: &Outcome) -> Result<(), Error> {
    let mut b = WorkBudget::new(ctx.limits());
    admit_matrix(ctx, &mut b, a)?;
    check(ctx, &mut b, a, out)
}

fn nonpositive(
    b: &mut WorkBudget,
    a: &Sparse,
    rows: &[BTreeMap<usize, Rational>],
    k: usize,
) -> Result<Outcome, Error> {
    // Choose x_k=1 and solve the preceding equations of Lᵀx=0.
    let mut x = vec![q(0); a.rows];
    x[k] = q(1);
    for j in (0..k).rev() {
        let mut sum = q(0);
        for i in j + 1..=k {
            b.charge(1)?;
            if let Some(l) = rows[i].get(&j) {
                let t = b.multiply_scalar(l, &x[i])?;
                sum = b.add_scalar(&sum, &t)?;
            }
        }
        x[j] = -sum;
    }
    let image = a.apply(b, &x)?;
    let quadratic = dot(b, &x, image.iter())?;
    Ok(Outcome::NotPositive {
        direction: x,
        quadratic,
    })
}

/// Fill is limited by the existing canonical CSR capacity. No pivot
/// perturbation or dropping of nonzero rational entries is performed.
pub fn factor(ctx: &EvaluationContext, a: &Sparse) -> Result<Outcome, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    admit_matrix(ctx, &mut b, a)?;
    let n = a.rows;
    let mut work = vec![BTreeMap::new(); n];
    let mut lower = vec![BTreeMap::new(); n];
    let mut fill = 0;
    for (i, row) in work.iter_mut().enumerate() {
        for k in a.range(i) {
            if a.indices[k] <= i {
                row.insert(a.indices[k], a.values[k].clone());
                fill += 1;
            }
        }
    }
    let mut diagonal = Vec::with_capacity(n);
    for k in 0..n {
        let d = work[k].remove(&k).unwrap_or_else(|| q(0));
        if d != q(0) {
            fill -= 1;
        }
        if d.numerator() <= &Integer::zero() {
            let out = nonpositive(&mut b, a, &lower, k)?;
            check(ctx, &mut b, a, &out)?;
            return Ok(out);
        }
        if fill == NNZ {
            return Err(Error::UnsupportedSize);
        }
        lower[k].insert(k, q(1));
        fill += 1;
        let mut neighbors = Vec::new();
        for (i, row) in work.iter_mut().enumerate().skip(k + 1) {
            b.charge(1)?;
            if let Some(v) = row.remove(&k) {
                let l = b.quotient(&v, &d)?;
                lower[i].insert(k, l);
                neighbors.push((i, v));
            }
        }
        for (index, (i, v)) in neighbors.iter().enumerate() {
            for (j, _) in &neighbors[..=index] {
                let term = b.multiply_scalar(v, &lower[*j][&k])?;
                let row = &mut work[*i];
                let had = row.contains_key(j);
                let old = row.get(j).cloned().unwrap_or_else(|| q(0));
                let value = b.subtract_scalar(&old, &term)?;
                if value == q(0) {
                    if had {
                        row.remove(j);
                        fill -= 1;
                    }
                } else {
                    if !had {
                        if fill == NNZ {
                            return Err(Error::UnsupportedSize);
                        }
                        fill += 1;
                    }
                    row.insert(*j, value);
                }
            }
        }
        diagonal.push(d);
    }
    let mut l = Sparse::empty(n, n);
    for row in lower {
        for (j, v) in row {
            l.push(j, v)?;
        }
        l.offsets.push(l.values.len());
    }
    let out = Outcome::Positive(Box::new(Factor { lower: l, diagonal }));
    check(ctx, &mut b, a, &out)?;
    Ok(out)
}

/// Checked triangular solve, with the original equation as a final
/// exact residual certificate.
pub fn solve(
    ctx: &EvaluationContext,
    a: &Sparse,
    f: &Factor,
    rhs: &[Rational],
) -> Result<Vec<Rational>, Error> {
    let mut b = WorkBudget::new(ctx.limits());
    admit_matrix(ctx, &mut b, a)?;
    if rhs.len() != a.rows {
        return Err(Error::InvalidInput);
    }
    admit(ctx, &mut b, rhs)?;
    check_factor(ctx, &mut b, a, f)?;
    let mut x = rhs.to_vec();
    for i in 0..a.rows {
        for k in f.lower.range(i) {
            let j = f.lower.indices[k];
            if j < i {
                let t = b.multiply_scalar(&f.lower.values[k], &x[j])?;
                x[i] = b.subtract_scalar(&x[i], &t)?;
            }
        }
    }
    for (v, d) in x.iter_mut().zip(&f.diagonal) {
        *v = b.quotient(v, d)?;
    }
    let t = f.lower.transposed(&mut b)?;
    for i in (0..a.rows).rev() {
        for k in t.range(i) {
            let j = t.indices[k];
            if j > i {
                let v = b.multiply_scalar(&t.values[k], &x[j])?;
                x[i] = b.subtract_scalar(&x[i], &v)?;
            }
        }
    }
    require(a.apply(&mut b, &x)? == rhs)?;
    Ok(x)
}

#[test]
fn exact_fill_and_solve() {
    let c = EvaluationContext::default();
    let a = Sparse::from_triplets(
        &c,
        3,
        3,
        &[
            (0, 0, q(4)),
            (1, 1, q(3)),
            (2, 2, q(3)),
            (0, 1, q(2)),
            (1, 0, q(2)),
            (0, 2, q(2)),
            (2, 0, q(2)),
        ],
    )
    .unwrap();
    let out = factor(&c, &a).unwrap();
    let Outcome::Positive(mut f) = out else {
        panic!("positive factor");
    };
    assert_eq!(f.lower.values.len(), 6);
    assert_eq!(f.diagonal[0], q(4));
    assert_eq!(f.diagonal[1], q(2));
    assert_eq!(
        f.diagonal[2],
        Rational::new(Integer::from(3), Integer::from(2)).unwrap()
    );
    assert_eq!(
        solve(&c, &a, &f, &[q(8), q(5), q(5)]).unwrap(),
        vec![q(1); 3]
    );
    f.diagonal[2] = q(1);
    assert!(verify(&c, &a, &Outcome::Positive(f)).is_err());
}

#[test]
fn nonpositive_witness() {
    let c = EvaluationContext::default();
    for off in [q(1), q(2)] {
        let a = Sparse::from_triplets(
            &c,
            2,
            2,
            &[(0, 0, q(1)), (1, 1, q(1)), (0, 1, off.clone()), (1, 0, off)],
        )
        .unwrap();
        let out = factor(&c, &a).unwrap();
        assert!(matches!(out, Outcome::NotPositive { .. }));
        verify(&c, &a, &out).unwrap();
        assert!(
            verify(
                &c,
                &a,
                &Outcome::NotPositive {
                    direction: vec![q(0); 2],
                    quadratic: q(0)
                }
            )
            .is_err()
        );
    }
}
