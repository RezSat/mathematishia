//! Bounded Tseitin translation and DPLL with a flat preorder refutation.
//! For tautology queries a model is a counterexample, and a refutation
//! proves that no falsifying assignment exists.
use super::*;

const LIMIT: usize = 100_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Query {
    Satisfiable,
    Tautology,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    Unit(usize),
    Split(usize),
    Conflict(usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Evidence {
    Model(u64),
    Refutation(Vec<Step>),
}

#[derive(Clone, Copy, Default)]
struct Assignment {
    known: u64,
    bits: u64,
}

impl Assignment {
    fn extend(self, bit: u64, value: bool) -> Self {
        Self {
            known: self.known | bit,
            bits: self.bits | if value { bit } else { 0 },
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Clause {
    positive: u64,
    negative: u64,
}

impl Clause {
    fn literal(mut self, bit: u64, positive: bool) -> Self {
        if positive {
            self.positive |= bit;
        } else {
            self.negative |= bit;
        }
        self
    }

    fn open(self, a: Assignment) -> Option<u64> {
        let satisfied = (self.positive & a.bits) | (self.negative & !a.bits);
        if satisfied & a.known != 0 || self.positive & self.negative != 0 {
            None
        } else {
            Some((self.positive | self.negative) & !a.known)
        }
    }
}

fn mask(n: usize) -> u64 {
    if n == 64 { u64::MAX } else { (1 << n) - 1 }
}

struct Cnf {
    clauses: Vec<Clause>,
    variables: usize,
}

impl Cnf {
    fn new(b: &mut WorkBudget, f: &Formula, q: Query) -> Result<Self, Error> {
        let mut variables = f.variables;
        let mut clauses = Vec::new();
        let mut ids = [0u64; 256];
        for (i, &node) in f.nodes.iter().enumerate() {
            if let Node::Variable(x) = node {
                ids[i] = 1 << x;
                continue;
            }
            if variables == 64 {
                return Err(Error::UnsupportedSize);
            }
            b.charge(8)?;
            let z = 1 << variables;
            variables += 1;
            ids[i] = z;
            match node {
                Node::Constant(value) => clauses.push(Clause::default().literal(z, value)),
                Node::Not(x) => {
                    for value in [false, true] {
                        clauses.push(Clause::default().literal(ids[x], value).literal(z, value));
                    }
                }
                Node::And(x, y) | Node::Or(x, y) | Node::Implies(x, y) | Node::Iff(x, y) => {
                    // Each row excludes exactly its incorrect output. When
                    // x=y, inconsistent rows are tautological and harmless.
                    for a in [false, true] {
                        for d in [false, true] {
                            let result = match node {
                                Node::And(..) => a && d,
                                Node::Or(..) => a || d,
                                Node::Implies(..) => !a || d,
                                _ => a == d,
                            };
                            clauses.push(
                                Clause::default()
                                    .literal(ids[x], !a)
                                    .literal(ids[y], !d)
                                    .literal(z, result),
                            );
                        }
                    }
                }
                Node::Variable(_) => return Err(Error::InvalidFormula),
            }
            if clauses.len() >= 256 {
                return Err(Error::UnsupportedSize);
            }
        }
        let root = ids[f.nodes.len() - 1];
        clauses.push(Clause::default().literal(root, q == Query::Satisfiable));
        Ok(Self { clauses, variables })
    }

    fn search(
        &self,
        b: &mut WorkBudget,
        a: Assignment,
        proof: &mut Vec<Step>,
    ) -> Result<Option<u64>, Error> {
        if proof.len() >= LIMIT {
            return Err(Error::UnsupportedSize);
        }
        b.charge(1 + self.clauses.len() as u64)?;
        let mut candidates = 0;
        for (i, &clause) in self.clauses.iter().enumerate() {
            let Some(open) = clause.open(a) else {
                continue;
            };
            if open == 0 {
                proof.push(Step::Conflict(i));
                return Ok(None);
            }
            if open.is_power_of_two() {
                proof.push(Step::Unit(i));
                let next = a.extend(open, clause.positive & open != 0);
                return self.search(b, next, proof);
            }
            candidates |= open;
        }
        if candidates == 0 {
            return Ok(Some(a.bits));
        }
        let v = candidates.trailing_zeros() as usize;
        proof.push(Step::Split(v));
        let yes = self.search(b, a.extend(1 << v, true), proof)?;
        if yes.is_some() {
            return Ok(yes);
        }
        self.search(b, a.extend(1 << v, false), proof)
    }

    // Check the cited reason literal by literal. No reliance on the
    // solver's clause selection, bit-parallel propagation or branch order.
    fn replay(
        &self,
        b: &mut WorkBudget,
        a: Assignment,
        steps: &mut std::slice::Iter<'_, Step>,
    ) -> Result<(), Error> {
        b.charge(1)?;
        let &step = steps.next().ok_or(Error::InvalidCertificate)?;
        match step {
            Step::Split(v) => {
                require(v < self.variables && a.known & (1 << v) == 0)?;
                self.replay(b, a.extend(1 << v, true), steps)?;
                self.replay(b, a.extend(1 << v, false), steps)
            }
            Step::Conflict(i) | Step::Unit(i) => {
                let c = self.clauses.get(i).ok_or(Error::InvalidCertificate)?;
                require(c.positive & c.negative == 0)?;
                let mut free = None;
                let mut bits = c.positive | c.negative;
                while bits != 0 {
                    b.charge(1)?;
                    let bit = 1u64 << bits.trailing_zeros();
                    bits &= bits - 1;
                    let value = c.positive & bit != 0;
                    if a.known & bit == 0 {
                        require(free.is_none())?;
                        free = Some(a.extend(bit, value));
                    } else {
                        require((a.bits & bit != 0) != value)?;
                    }
                }
                match (step, free) {
                    (Step::Conflict(_), None) => Ok(()),
                    (Step::Unit(_), Some(next)) => self.replay(b, next, steps),
                    _ => Err(Error::InvalidCertificate),
                }
            }
        }
    }

    fn check(&self, b: &mut WorkBudget, f: &Formula, q: Query, e: &Evidence) -> Result<(), Error> {
        match e {
            Evidence::Model(bits) => {
                b.charge(f.nodes.len() as u64)?;
                require(bits & !mask(f.variables) == 0)?;
                require(f.evaluate(*bits) == (q == Query::Satisfiable))
            }
            Evidence::Refutation(proof) => {
                require(proof.len() <= LIMIT)?;
                let mut steps = proof.iter();
                self.replay(b, Assignment::default(), &mut steps)?;
                require(steps.next().is_none())
            }
        }
    }
}

pub fn solve(ctx: &EvaluationContext, f: &Formula, q: Query) -> Result<Evidence, Error> {
    let mut b = f.prepare(ctx, 64)?;
    let cnf = Cnf::new(&mut b, f, q)?;
    let mut proof = Vec::new();
    let e = match cnf.search(&mut b, Assignment::default(), &mut proof)? {
        Some(bits) => Evidence::Model(bits & mask(f.variables)),
        None => Evidence::Refutation(proof),
    };
    cnf.check(&mut b, f, q, &e)?;
    Ok(e)
}

pub fn verify(ctx: &EvaluationContext, f: &Formula, q: Query, e: &Evidence) -> Result<(), Error> {
    let mut b = f.prepare(ctx, 64)?;
    Cnf::new(&mut b, f, q)?.check(&mut b, f, q, e)
}

#[test]
fn truth_table_differential() {
    use Node::*;
    use Query::*;
    let ctx = EvaluationContext::default();
    for gate in [Or(0, 1), And(0, 1), Implies(0, 1), Iff(0, 1)] {
        for second in [Variable(1), Variable(0), Not(0), Constant(false)] {
            let f = Formula {
                variables: 2,
                nodes: vec![Variable(0), second, gate],
            };
            let rows = f.truth_table(&ctx).unwrap().values[0];
            for q in [Satisfiable, Tautology] {
                let e = solve(&ctx, &f, q).unwrap();
                let expected = if q == Satisfiable {
                    rows != 0
                } else {
                    rows != 15
                };
                assert_eq!(matches!(e, Evidence::Model(_)), expected);
                verify(&ctx, &f, q, &e).unwrap();
            }
        }
    }
}

#[test]
fn missing_branch() {
    use Node::*;
    let ctx = EvaluationContext::default();
    let f = Formula {
        variables: 1,
        nodes: vec![Variable(0), Not(0), Or(0, 1)],
    };
    let q = Query::Tautology;
    let mut e = solve(&ctx, &f, q).unwrap();
    if let Evidence::Refutation(steps) = &mut e {
        assert!(steps.iter().any(|s| matches!(s, Step::Split(_))));
        steps.pop();
    }
    assert!(verify(&ctx, &f, q, &e).is_err());
    assert!(verify(&ctx, &f, q, &Evidence::Model(0)).is_err());
}
