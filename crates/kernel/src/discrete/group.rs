//! Exhaustive finite Cayley-table checks, including negative evidence.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Witness {
    Group(usize, Vec<usize>),
    NotClosed(usize, usize),
    NoIdentity,
    NoInverse(usize, usize),
    NonAssociative(usize, usize, usize),
}

type Table = [Vec<usize>];

fn shape(t: &Table) -> Result<(), Error> {
    let n = t.len();
    if n > 32 {
        return Err(Error::UnsupportedSize);
    }
    if n == 0 || t.iter().any(|row| row.len() != n) {
        return Err(Error::InvalidInput);
    }
    Ok(())
}

fn identity(t: &Table, e: usize) -> bool {
    e < t.len() && (0..t.len()).all(|a| t[e][a] == a && t[a][e] == a)
}

fn inverse(t: &Table, e: usize, a: usize, b: usize) -> bool {
    b < t.len() && t[a][b] == e && t[b][a] == e
}

fn associative(t: &Table, a: usize, b: usize, c: usize) -> bool {
    t[t[a][b]][c] == t[a][t[b][c]]
}

fn classify(t: &Table) -> Witness {
    let n = t.len();
    for (i, row) in t.iter().enumerate() {
        if let Some(j) = row.iter().position(|&x| x >= n) {
            return Witness::NotClosed(i, j);
        }
    }
    let Some(e) = (0..n).find(|&i| identity(t, i)) else {
        return Witness::NoIdentity;
    };
    let mut inv = Vec::with_capacity(n);
    for a in 0..n {
        let Some(b) = (0..n).find(|&b| inverse(t, e, a, b)) else {
            return Witness::NoInverse(e, a);
        };
        inv.push(b);
    }
    for a in 0..n {
        for b in 0..n {
            for c in 0..n {
                if !associative(t, a, b, c) {
                    return Witness::NonAssociative(a, b, c);
                }
            }
        }
    }
    Witness::Group(e, inv)
}

fn cost(n: usize) -> u64 {
    (n * n * (n + 4)) as u64
}

pub fn check(ctx: &EvaluationContext, t: &Table) -> Result<Witness, Error> {
    let mut budget = WorkBudget::new(ctx.limits());
    checked(&mut budget, t)
}

pub(super) fn checked(budget: &mut WorkBudget, t: &Table) -> Result<Witness, Error> {
    shape(t)?;
    budget.charge(2 * cost(t.len()))?;
    let w = classify(t);
    validate(t, &w)?;
    Ok(w)
}

pub fn verify(ctx: &EvaluationContext, t: &Table, w: &Witness) -> Result<(), Error> {
    shape(t)?;
    WorkBudget::new(ctx.limits()).charge(cost(t.len()))?;
    validate(t, w)
}

fn validate(t: &Table, w: &Witness) -> Result<(), Error> {
    let n = t.len();
    if let Witness::NotClosed(i, j) = *w {
        return require(i < n && j < n && t[i][j] >= n);
    }
    require(t.iter().flatten().all(|&x| x < n))?;
    match *w {
        Witness::Group(e, ref inv) => {
            require(identity(t, e) && inv.len() == n)?;
            require(inv.iter().enumerate().all(|(a, &b)| inverse(t, e, a, b)))?;
            // Left translations must compose as L_a L_b = L_(ab).
            for row in t {
                for (b, &ab) in row.iter().enumerate() {
                    require(t[ab].iter().copied().eq(t[b].iter().map(|&bc| row[bc])))?;
                }
            }
            Ok(())
        }
        Witness::NoIdentity => require(!(0..n).any(|e| identity(t, e))),
        Witness::NoInverse(e, a) => {
            require(a < n && identity(t, e) && !(0..n).any(|b| inverse(t, e, a, b)))
        }
        Witness::NonAssociative(a, b, c) => {
            require(a < n && b < n && c < n && !associative(t, a, b, c))
        }
        Witness::NotClosed(..) => Err(Error::InvalidCertificate),
    }
}

#[test]
fn tables() {
    let ctx = EvaluationContext::default();
    let t = [vec![0, 1], vec![1, 0]];
    assert_eq!(check(&ctx, &t), Ok(Witness::Group(0, vec![0, 1])));
    assert!(verify(&ctx, &t, &Witness::Group(0, vec![1, 0])).is_err());
    assert_eq!(check(&ctx, &[]), Err(Error::InvalidInput));
    assert_eq!(check(&ctx, &[vec![2]]), Ok(Witness::NotClosed(0, 0)));
    assert_eq!(
        check(&ctx, &[vec![0, 0], vec![0, 0]]),
        Ok(Witness::NoIdentity)
    );
    assert!(check(&ctx, &[vec![]]).is_err());
    let t = [vec![0, 1, 2], vec![1, 0, 0], vec![2, 0, 0]];
    assert!(matches!(check(&ctx, &t), Ok(Witness::NonAssociative(..))));
}
