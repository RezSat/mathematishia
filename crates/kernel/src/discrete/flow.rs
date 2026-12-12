//! Edmonds-Karp with original edge IDs, including antiparallel arcs.
use super::*;
use crate::integer_congruence::Meter;
use std::collections::{BTreeSet, VecDeque};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Arc {
    pub from: usize,
    pub to: usize,
    pub capacity: Integer,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Flow {
    pub amounts: Vec<Integer>,
    pub source_side: Vec<bool>,
    pub value: Integer,
}

pub struct Network<'a> {
    pub vertices: usize,
    pub arcs: &'a [Arc],
    pub source: usize,
    pub sink: usize,
}

impl Network<'_> {
    fn prepare(&self, ctx: &EvaluationContext) -> Result<Meter, Error> {
        let n = self.vertices;
        if n > 32 || self.arcs.len() > 128 {
            return Err(Error::UnsupportedSize);
        }
        if self.source >= n || self.sink >= n || self.source == self.sink {
            return Err(Error::InvalidInput);
        }
        let mut m = Meter::new(ctx);
        m.charge((n + self.arcs.len()) as u64)?;
        let mut seen = BTreeSet::new();
        for e in self.arcs {
            if e.capacity.bit_len() > ctx.limits().max_scalar_bits {
                return Err(EvaluationError::Limit(crate::ResourceLimitKind::ScalarBits).into());
            }
            m.size(e.capacity.bit_len())?;
            if e.from >= n
                || e.to >= n
                || e.capacity < Integer::zero()
                || !seen.insert((e.from, e.to))
            {
                return Err(Error::InvalidInput);
            }
        }
        Ok(m)
    }

    pub fn solve(&self, ctx: &EvaluationContext) -> Result<Flow, Error> {
        let mut m = self.prepare(ctx)?;
        let mut f = Flow {
            amounts: vec![Integer::zero(); self.arcs.len()],
            source_side: vec![false; self.vertices],
            value: Integer::zero(),
        };
        let mut adj = vec![Vec::new(); self.vertices];
        for (i, e) in self.arcs.iter().enumerate() {
            adj[e.from].push((i, e.to, true));
            adj[e.to].push((i, e.from, false));
        }
        loop {
            m.charge(self.vertices as u64)?;
            let mut parent = vec![None; self.vertices];
            f.source_side.fill(false);
            f.source_side[self.source] = true;
            let mut queue = VecDeque::from([self.source]);
            while let Some(u) = queue.pop_front() {
                for &(i, v, forward) in &adj[u] {
                    m.charge(1)?;
                    if f.source_side[v] {
                        continue;
                    }
                    let room = if forward {
                        m.sub(&self.arcs[i].capacity, &f.amounts[i])?
                    } else {
                        f.amounts[i].clone()
                    };
                    if !room.is_zero() {
                        parent[v] = Some((u, i, forward, room));
                        f.source_side[v] = true;
                        queue.push_back(v);
                    }
                }
            }
            if !f.source_side[self.sink] {
                break;
            }
            let mut path = Vec::new();
            let mut v = self.sink;
            while let Some((u, i, forward, room)) = parent[v].take() {
                path.push((i, forward, room));
                v = u;
            }
            let delta = path
                .iter()
                .map(|x| &x.2)
                .min()
                .ok_or(Error::InvalidCertificate)?;
            f.value = m.add(&f.value, delta)?;
            for &(i, forward, _) in &path {
                f.amounts[i] = if forward {
                    m.add(&f.amounts[i], delta)?
                } else {
                    m.sub(&f.amounts[i], delta)?
                };
            }
        }
        self.validate(&mut m, &f)?;
        Ok(f)
    }

    pub fn verify(&self, ctx: &EvaluationContext, f: &Flow) -> Result<(), Error> {
        self.validate(&mut self.prepare(ctx)?, f)
    }

    fn validate(&self, m: &mut Meter, f: &Flow) -> Result<(), Error> {
        require(f.amounts.len() == self.arcs.len() && f.source_side.len() == self.vertices)?;
        require(f.source_side[self.source] && !f.source_side[self.sink])?;
        m.size(f.value.bit_len())?;
        let mut net = vec![Integer::zero(); self.vertices];
        let mut cut = Integer::zero();
        for (e, x) in self.arcs.iter().zip(&f.amounts) {
            m.size(x.bit_len())?;
            require(*x >= Integer::zero() && x <= &e.capacity)?;
            net[e.from] = m.add(&net[e.from], x)?;
            net[e.to] = m.sub(&net[e.to], x)?;
            if f.source_side[e.from] && !f.source_side[e.to] {
                cut = m.add(&cut, &e.capacity)?;
            }
        }
        require(cut == f.value)?;
        net[self.source] = m.sub(&net[self.source], &cut)?;
        net[self.sink] = m.add(&net[self.sink], &cut)?;
        require(net.iter().all(Integer::is_zero))
    }
}

#[test]
fn cut_and_conservation() {
    let ctx = EvaluationContext::default();
    let arc = |from, to, c: i32| Arc {
        from,
        to,
        capacity: Integer::from(c),
    };
    let arcs = [arc(0, 1, 3), arc(1, 2, 2), arc(0, 2, 1), arc(1, 0, 1)];
    let g = Network {
        vertices: 3,
        arcs: &arcs,
        source: 0,
        sink: 2,
    };
    let mut f = g.solve(&ctx).unwrap();
    assert_eq!(f.value, Integer::from(3));
    assert_eq!(f.source_side, [true, true, false]);
    f.amounts[0] = Integer::zero();
    assert!(g.verify(&ctx, &f).is_err());
    let mut limits = ctx.limits();
    limits.max_work_units = 0;
    assert!(matches!(
        g.solve(&EvaluationContext::new(limits)),
        Err(Error::Evaluation(_))
    ));
}
