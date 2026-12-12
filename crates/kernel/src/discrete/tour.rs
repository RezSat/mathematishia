//! Directed Held-Karp tours. A single vertex has the empty tour.
//! Parallel arcs retain their individual input indices.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tour {
    pub edges: Vec<usize>,
    pub cost: Rational,
}

pub struct Problem<'a> {
    pub vertices: usize,
    pub edges: &'a [Edge],
    pub start: usize,
}

struct State {
    cost: Rational,
    last: Option<usize>,
}

// Omit the mandatory start bit. Even a complete 16-vertex graph has
// at most 524288 slots. Cap aggregate scalar storage separately.
struct Table {
    rows: Vec<Option<State>>,
    bits: u64,
}

impl Table {
    fn improve(
        &mut self,
        b: &mut WorkBudget,
        index: usize,
        cost: Rational,
        last: usize,
    ) -> Result<(), Error> {
        let size = |x: &Rational| x.numerator().bit_len() + x.denominator().bit_len();
        if let Some(old) = &self.rows[index] {
            if !less(b, &cost, &old.cost)? {
                return Ok(());
            }
            self.bits -= size(&old.cost);
        }
        self.bits += size(&cost);
        if self.bits > 128 * 1024 * 1024 {
            return Err(Error::UnsupportedSize);
        }
        self.rows[index] = Some(State {
            cost,
            last: Some(last),
        });
        Ok(())
    }
}

impl Problem<'_> {
    fn bit(&self, v: usize) -> usize {
        if v == self.start {
            0
        } else {
            1 << (v - usize::from(v > self.start))
        }
    }

    fn prepare(&self, ctx: &EvaluationContext) -> Result<WorkBudget, Error> {
        if self.start >= self.vertices {
            return Err(Error::InvalidInput);
        }
        weighted(ctx, self.vertices, self.edges, (16, 4096), true)
    }

    pub fn solve(&self, ctx: &EvaluationContext) -> Result<Option<Tour>, Error> {
        let mut b = self.prepare(ctx)?;
        let n = self.vertices;
        let count = (1 << (n - 1)) * n;
        b.charge(count as u64)?;
        let mut table = Table {
            rows: (0..count).map(|_| None).collect(),
            bits: 1,
        };
        table.rows[self.start] = Some(State {
            cost: zero(),
            last: None,
        });
        let mut adj = vec![Vec::new(); n];
        for (i, e) in self.edges.iter().enumerate() {
            adj[e.from].push(i);
        }
        for index in 0..count {
            let Some(state) = &table.rows[index] else {
                continue;
            };
            let prefix = state.cost.clone();
            let mask = index / n;
            for &i in &adj[index % n] {
                b.charge(1)?;
                let e = &self.edges[i];
                let bit = self.bit(e.to);
                if bit != 0 && mask & bit == 0 {
                    let cost = b.add_scalar(&prefix, &e.weight)?;
                    table.improve(&mut b, (mask | bit) * n + e.to, cost, i)?;
                }
            }
        }
        let mut best = (n == 1).then(|| Tour {
            edges: Vec::new(),
            cost: zero(),
        });
        for (i, e) in self.edges.iter().enumerate() {
            if n == 1 || e.to != self.start {
                continue;
            }
            let mut index = count - n + e.from;
            let Some(state) = &table.rows[index] else {
                continue;
            };
            let cost = b.add_scalar(&state.cost, &e.weight)?;
            if let Some(prior) = &best
                && !less(&mut b, &cost, &prior.cost)?
            {
                continue;
            }
            let mut edges = vec![i];
            while let Some(j) = table.rows[index].as_ref().and_then(|s| s.last) {
                edges.push(j);
                index = ((index / n) ^ self.bit(index % n)) * n + self.edges[j].from;
            }
            edges.reverse();
            best = Some(Tour { edges, cost });
        }
        drop(table);
        self.check(&mut b, best.as_ref())?;
        Ok(best)
    }

    pub fn verify(&self, ctx: &EvaluationContext, result: Option<&Tour>) -> Result<(), Error> {
        let mut b = self.prepare(ctx)?;
        self.check(&mut b, result)
    }

    fn check(&self, b: &mut WorkBudget, result: Option<&Tour>) -> Result<(), Error> {
        let n = self.vertices;
        if n == 1 {
            return require(result.is_some_and(|t| t.edges.is_empty() && t.cost == zero()));
        }
        if let Some(t) = result {
            require(t.edges.len() == n)?;
            b.add_scalar(&zero(), &t.cost)?;
            let mut u = self.start;
            let mut visited = vec![false; n];
            let mut cost = zero();
            for &i in &t.edges {
                let e = self.edges.get(i).ok_or(Error::InvalidCertificate)?;
                require(!visited[u] && e.from == u)?;
                visited[u] = true;
                cost = b.add_scalar(&cost, &e.weight)?;
                u = e.to;
            }
            require(u == self.start && cost == t.cost)?;
        }
        // Independent suffix recurrence. For each set of remaining vertices,
        // minimize the cost back to start, including the final arc.
        let count = (1 << (n - 1)) * n;
        b.charge(count as u64)?;
        let mut suffix: Vec<Option<Rational>> = vec![None; count];
        let mut adj = vec![Vec::new(); n];
        for e in self.edges {
            adj[e.from].push(e);
        }
        let mut bits = 0;
        for index in 0..count {
            let mask = index / n;
            let u = index % n;
            if mask & self.bit(u) != 0 || (u == self.start && index != count - n + u) {
                continue;
            }
            b.charge(adj[u].len() as u64)?;
            let mut best: Option<Rational> = None;
            for &e in &adj[u] {
                let bit = self.bit(e.to);
                let cost = if mask == 0 && e.to == self.start {
                    e.weight.clone()
                } else if mask & bit != 0 {
                    let Some(x) = &suffix[(mask ^ bit) * n + e.to] else {
                        continue;
                    };
                    b.add_scalar(x, &e.weight)?
                } else {
                    continue;
                };
                if let Some(old) = &best
                    && !less(b, &cost, old)?
                {
                    continue;
                }
                best = Some(cost);
            }
            if let Some(x) = &best {
                bits += x.numerator().bit_len() + x.denominator().bit_len();
                if bits > 128 * 1024 * 1024 {
                    return Err(Error::UnsupportedSize);
                }
            }
            suffix[index] = best;
        }
        require(suffix[count - n + self.start].as_ref() == result.map(|t| &t.cost))
    }
}

#[test]
fn sparse_and_signed() {
    let ctx = EvaluationContext::default();
    let edges = [edge(0, 1, 1), edge(1, 2, 1), edge(2, 0, 1), edge(0, 1, -2)];
    let p = Problem {
        vertices: 3,
        edges: &edges,
        start: 1,
    };
    let mut t = p.solve(&ctx).unwrap().unwrap();
    assert_eq!(t.cost, zero());
    assert_eq!(t.edges, [1, 2, 3]);
    assert!(p.verify(&ctx, None).is_err());
    t.edges[2] = 0;
    t.cost = edge(0, 0, 3).weight;
    assert!(p.verify(&ctx, Some(&t)).is_err());
    let sparse = Problem {
        edges: &edges[..2],
        ..p
    };
    assert_eq!(sparse.solve(&ctx), Ok(None));
}

#[test]
fn singleton_and_return_arc() {
    let ctx = EvaluationContext::default();
    let edges = [edge(0, 0, -7), edge(0, 1, 3), edge(1, 0, -1)];
    let p = Problem {
        vertices: 1,
        edges: &edges[..1],
        start: 0,
    };
    assert_eq!(p.solve(&ctx).unwrap().unwrap().cost, zero());
    let pair = Problem {
        vertices: 2,
        edges: &edges,
        start: 0,
    };
    let t = pair.solve(&ctx).unwrap().unwrap();
    assert_eq!(t.cost, edge(0, 0, 2).weight);
    let mut limits = ctx.limits();
    limits.max_work_units = 4;
    assert!(pair.solve(&EvaluationContext::new(limits)).is_err());
}
