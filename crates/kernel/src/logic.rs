//! Propositional logic over total Boolean variables. Node references
//! point strictly backwards; the last node is the root.
use crate::budget::WorkBudget;
use crate::{EvaluationContext, EvaluationError};

pub mod sat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Error {
    InvalidFormula,
    UnsupportedSize,
    InvalidCertificate,
    Evaluation(EvaluationError),
}

impl From<EvaluationError> for Error {
    fn from(value: EvaluationError) -> Self {
        Self::Evaluation(value)
    }
}

fn require(ok: bool) -> Result<(), Error> {
    ok.then_some(()).ok_or(Error::InvalidCertificate)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Node {
    Constant(bool),
    Variable(usize),
    Not(usize),
    And(usize, usize),
    Or(usize, usize),
    Implies(usize, usize),
    Iff(usize, usize),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Formula {
    pub variables: usize,
    pub nodes: Vec<Node>,
}

impl Formula {
    fn prepare(&self, ctx: &EvaluationContext, cap: usize) -> Result<WorkBudget, Error> {
        if self.nodes.len() > 256 || self.variables > cap {
            return Err(Error::UnsupportedSize);
        }
        if self.nodes.is_empty() {
            return Err(Error::InvalidFormula);
        }
        let mut b = WorkBudget::new(ctx.limits());
        b.charge(self.nodes.len() as u64)?;
        for (i, node) in self.nodes.iter().enumerate() {
            let valid = match *node {
                Node::Constant(_) => true,
                Node::Variable(x) => x < self.variables,
                Node::Not(x) => x < i,
                Node::And(x, y) | Node::Or(x, y) | Node::Implies(x, y) | Node::Iff(x, y) => {
                    x < i && y < i
                }
            };
            if !valid {
                return Err(Error::InvalidFormula);
            }
        }
        Ok(b)
    }

    fn evaluate(&self, assignment: u64) -> bool {
        let mut v = [false; 256];
        for (i, node) in self.nodes.iter().enumerate() {
            v[i] = match *node {
                Node::Constant(x) => x,
                Node::Variable(x) => assignment & (1 << x) != 0,
                Node::Not(x) => !v[x],
                Node::And(x, y) => v[x] && v[y],
                Node::Or(x, y) => v[x] || v[y],
                Node::Implies(x, y) => !v[x] || v[y],
                Node::Iff(x, y) => v[x] == v[y],
            };
        }
        v[self.nodes.len() - 1]
    }

    pub fn truth_table(&self, ctx: &EvaluationContext) -> Result<TruthTable, Error> {
        let mut b = self.prepare(ctx, 16)?;
        let rows = 1usize << self.variables;
        let words = rows.div_ceil(64);
        b.charge((words * (self.nodes.len() + 64 * self.variables + 1)) as u64)?;
        let mut values = Vec::with_capacity(words);
        let mut witness = None;
        for word in 0..words {
            let mut vars = [0u64; 16];
            for (j, mask) in vars.iter_mut().enumerate().take(self.variables) {
                for offset in 0..64 {
                    if (64 * word + offset) & (1 << j) != 0 {
                        *mask |= 1 << offset;
                    }
                }
            }
            let mut v = [0u64; 256];
            for (i, node) in self.nodes.iter().enumerate() {
                v[i] = match *node {
                    Node::Constant(x) => u64::from(x).wrapping_neg(),
                    Node::Variable(x) => vars[x],
                    Node::Not(x) => !v[x],
                    Node::And(x, y) => v[x] & v[y],
                    Node::Or(x, y) => v[x] | v[y],
                    Node::Implies(x, y) => !v[x] | v[y],
                    Node::Iff(x, y) => !(v[x] ^ v[y]),
                };
            }
            let bits = v[self.nodes.len() - 1] & (u64::MAX >> (64 - rows.min(64)));
            if witness.is_none() && bits != 0 {
                witness = Some(word * 64 + bits.trailing_zeros() as usize);
            }
            values.push(bits);
        }
        let table = TruthTable { values, witness };
        self.check_table(&mut b, &table)?;
        Ok(table)
    }

    pub fn verify_table(&self, ctx: &EvaluationContext, table: &TruthTable) -> Result<(), Error> {
        let mut b = self.prepare(ctx, 16)?;
        self.check_table(&mut b, table)
    }

    fn check_table(&self, b: &mut WorkBudget, t: &TruthTable) -> Result<(), Error> {
        let rows = 1usize << self.variables;
        require(t.values.len() == rows.div_ceil(64))?;
        if rows < 64 {
            require(t.values[0] >> rows == 0)?;
        }
        b.charge((rows * (1 + self.nodes.len())) as u64)?;
        let mut first = None;
        for i in 0..rows {
            let value = self.evaluate(i as u64);
            require(value == (t.values[i / 64] & (1 << (i % 64)) != 0))?;
            if value && first.is_none() {
                first = Some(i);
            }
        }
        require(first == t.witness)
    }
}

/// Bit i is the result with variable j equal to bit j of i.
/// Unused storage bits are zero. The witness is the first true row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TruthTable {
    pub values: Vec<u64>,
    pub witness: Option<usize>,
}

#[test]
fn truth_rows() {
    use Node::*;
    let ctx = EvaluationContext::default();
    let f = Formula {
        variables: 2,
        nodes: vec![Variable(0), Variable(1), Implies(0, 1)],
    };
    let mut t = f.truth_table(&ctx).unwrap();
    assert_eq!(t.values, [0b1101]);
    assert_eq!(t.witness, Some(0));
    t.values[0] |= 16;
    assert!(f.verify_table(&ctx, &t).is_err());
    let bad = Formula {
        variables: 1,
        nodes: vec![Not(0)],
    };
    assert_eq!(bad.truth_table(&ctx), Err(Error::InvalidFormula));
}
