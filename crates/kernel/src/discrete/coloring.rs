//! Exact coloring with a verifiable fallback when search is interrupted.
use super::*;

const LIMIT: usize = 100_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Coloring {
    Loop(usize),
    Bounds {
        colors: Vec<usize>,
        clique: Vec<usize>,
    },
    Exact {
        colors: Vec<usize>,
        clique: Vec<usize>,
        /// Preorder forbidden-color masks for the (k-1)-color refutation.
        /// Empty when the clique alone proves optimality.
        proof: Vec<u32>,
    },
}

struct Graph {
    adj: Vec<u32>,
}

fn input(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[(usize, usize)],
) -> Result<(Graph, WorkBudget), Error> {
    if n > 24 || edges.len() > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    b.charge((1 + edges.len() + n) as u64)?;
    let mut adj = vec![0; n];
    for &(u, v) in edges {
        if u >= n || v >= n {
            return Err(Error::InvalidInput);
        }
        adj[u] |= 1 << v;
        adj[v] |= 1 << u;
    }
    Ok((Graph { adj }, b))
}

impl Graph {
    fn forbidden(&self, v: usize, colors: &[usize]) -> u32 {
        let mut mask = 0;
        for (u, &color) in colors.iter().enumerate() {
            if self.adj[v] & (1 << u) != 0 && color < 24 {
                mask |= 1 << color;
            }
        }
        mask
    }

    fn greedy(&self) -> (Vec<usize>, Vec<usize>) {
        let n = self.adj.len();
        let mut colors = vec![24; n];
        let mut clique = Vec::new();
        let mut members = 0;
        for _ in 0..n {
            let next = (0..n).filter(|&v| colors[v] == 24).max_by_key(|&v| {
                (
                    self.forbidden(v, &colors).count_ones(),
                    self.adj[v].count_ones(),
                    n - v,
                )
            });
            if let Some(v) = next {
                colors[v] = self.forbidden(v, &colors).trailing_ones() as usize;
                if self.adj[v] & members == members {
                    members |= 1 << v;
                    clique.push(v);
                }
            }
        }
        (colors, clique)
    }

    fn bounds(&self, colors: &[usize], clique: &[usize]) -> Result<usize, Error> {
        let n = self.adj.len();
        require(colors.len() == n && clique.len() <= n)?;
        let mut used = 0u32;
        for (v, &c) in colors.iter().enumerate() {
            require(c < n && self.forbidden(v, colors) & (1 << c) == 0)?;
            used |= 1 << c;
        }
        let mut members = 0;
        for &v in clique {
            require(v < n && members & (1 << v) == 0 && self.adj[v] & members == members)?;
            members |= 1 << v;
        }
        let k = used.count_ones() as usize;
        require(used == (1 << k) - 1)?;
        Ok(k)
    }

    // Vertex order is fixed. An unused color can always be renamed to
    // the next fresh color without changing any previous assignment.
    fn search(
        &self,
        s: &mut Search,
        colors: &mut Vec<usize>,
        used: usize,
    ) -> Result<bool, Error> {
        if colors.len() == self.adj.len() {
            return Ok(true);
        }
        if s.nodes == LIMIT {
            return Err(Error::UnsupportedSize);
        }
        s.nodes += 1;
        s.budget.charge(1 + colors.len() as u64)?;
        let mask = self.forbidden(colors.len(), colors);
        s.proof.push(mask);
        for c in 0..s.k.min(used + 1) {
            if mask & (1 << c) == 0 {
                colors.push(c);
                if self.search(s, colors, used.max(c + 1))? {
                    return Ok(true);
                }
                colors.pop();
            }
        }
        Ok(false)
    }

    fn replay(
        &self,
        b: &mut WorkBudget,
        k: usize,
        proof: &mut std::slice::Iter<'_, u32>,
        prefix: &mut Vec<usize>,
    ) -> Result<(), Error> {
        let v = prefix.len();
        require(v < self.adj.len())?;
        b.charge(1 + v as u64)?;
        let &mask = proof.next().ok_or(Error::InvalidCertificate)?;
        let mut conflicts = 0;
        let mut fresh = 0;
        for (u, &c) in prefix.iter().enumerate() {
            if self.adj[u] & (1 << v) != 0 {
                conflicts |= 1 << c;
            }
            fresh = fresh.max(c + 1);
        }
        require(mask == conflicts)?;
        let mut open = ((1u32 << k.min(fresh + 1)) - 1) & !conflicts;
        while open != 0 {
            prefix.push(open.trailing_zeros() as usize);
            open &= open - 1;
            self.replay(b, k, proof, prefix)?;
            prefix.pop();
        }
        Ok(())
    }

    fn verify_exact(
        &self,
        b: &mut WorkBudget,
        k: usize,
        lower: usize,
        proof: &[u32],
    ) -> Result<(), Error> {
        require(proof.len() <= LIMIT)?;
        if k == lower {
            return require(proof.is_empty());
        }
        require(k > lower)?;
        let mut iter = proof.iter();
        self.replay(b, k - 1, &mut iter, &mut Vec::new())?;
        require(iter.next().is_none())
    }
}

struct Search {
    budget: WorkBudget,
    k: usize,
    nodes: usize,
    proof: Vec<u32>,
}

pub fn solve(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[(usize, usize)],
) -> Result<Coloring, Error> {
    let (g, mut b) = input(ctx, n, edges)?;
    if let Some(v) = (0..n).find(|&v| g.adj[v] & (1 << v) != 0) {
        return Ok(Coloring::Loop(v));
    }
    b.charge((n * n * (n + 5)) as u64)?;
    let (mut colors, clique) = g.greedy();
    let upper = g.bounds(&colors, &clique)?;
    let mut s = Search {
        budget: b,
        k: clique.len(),
        nodes: 0,
        proof: Vec::new(),
    };
    let mut last = Vec::new();
    while s.k < upper {
        let mut trial = Vec::new();
        match g.search(&mut s, &mut trial, 0) {
            Ok(true) => {
                colors = trial;
                break;
            }
            Ok(false) => {
                last = std::mem::take(&mut s.proof);
                s.k += 1;
            }
            Err(Error::Evaluation(_) | Error::UnsupportedSize) => {
                return Ok(Coloring::Bounds { colors, clique });
            }
            Err(e) => return Err(e),
        }
    }
    let k = g.bounds(&colors, &clique)?;
    match g.verify_exact(&mut s.budget, k, clique.len(), &last) {
        Ok(()) => Ok(Coloring::Exact {
            colors,
            clique,
            proof: last,
        }),
        Err(Error::Evaluation(_)) => Ok(Coloring::Bounds { colors, clique }),
        Err(e) => Err(e),
    }
}

pub fn verify(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[(usize, usize)],
    result: &Coloring,
) -> Result<(), Error> {
    let (g, mut b) = input(ctx, n, edges)?;
    b.charge((n * n + n) as u64)?;
    match result {
        Coloring::Loop(v) => require(*v < n && g.adj[*v] & (1 << *v) != 0),
        Coloring::Bounds { colors, clique } => g.bounds(colors, clique).map(|_| ()),
        Coloring::Exact {
            colors,
            clique,
            proof,
        } => {
            let k = g.bounds(colors, clique)?;
            g.verify_exact(&mut b, k, clique.len(), proof)
        }
    }
}

#[test]
fn odd_cycle() {
    let ctx = EvaluationContext::default();
    let e = [(0, 1), (1, 2), (2, 3), (3, 4), (4, 0)];
    let mut result = solve(&ctx, 5, &e).unwrap();
    verify(&ctx, 5, &e, &result).unwrap();
    if let Coloring::Exact { colors, proof, .. } = &mut result {
        assert_eq!(colors.iter().max(), Some(&2));
        assert!(proof.pop().is_some());
    } else {
        panic!("expected a certified odd cycle");
    }
    assert!(verify(&ctx, 5, &e, &result).is_err());
    assert_eq!(solve(&ctx, 1, &[(0, 0)]), Ok(Coloring::Loop(0)));
    let mut limits = ctx.limits();
    limits.max_work_units = 261;
    let bounded = solve(&EvaluationContext::new(limits), 5, &e).unwrap();
    assert!(matches!(bounded, Coloring::Bounds { .. }));
    verify(&ctx, 5, &e, &bounded).unwrap();
}
