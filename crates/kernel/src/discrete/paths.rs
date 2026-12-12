//! Dijkstra with a tight rooted tree and feasible distance potentials.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Paths {
    pub distance: Vec<Option<Rational>>,
    pub predecessor: Vec<Option<usize>>,
}

fn start(n: usize, source: usize) -> Paths {
    let mut p = Paths {
        distance: vec![None; n],
        predecessor: vec![None; n],
    };
    p.distance[source] = Some(zero());
    p
}

fn relax(b: &mut WorkBudget, p: &mut Paths, i: usize, e: &Edge) -> Result<bool, Error> {
    let Some(d) = &p.distance[e.from] else {
        return Ok(false);
    };
    let candidate = b.add_scalar(d, &e.weight)?;
    if let Some(old) = &p.distance[e.to]
        && !less(b, &candidate, old)?
    {
        return Ok(false);
    }
    p.distance[e.to] = Some(candidate);
    p.predecessor[e.to] = Some(i);
    Ok(true)
}

fn input(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[Edge],
    source: usize,
) -> Result<WorkBudget, Error> {
    if source >= n {
        return Err(Error::InvalidInput);
    }
    weighted(ctx, n, edges, (64, 256), false)
}

pub fn dijkstra(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[Edge],
    source: usize,
) -> Result<Paths, Error> {
    let mut b = input(ctx, n, edges, source)?;
    let mut p = start(n, source);
    let mut done = vec![false; n];
    for _ in 0..n {
        b.charge((n + edges.len()) as u64)?;
        let mut best: Option<(usize, &Rational)> = None;
        for (v, d) in p.distance.iter().enumerate() {
            if let Some(value) = d
                && !done[v]
            {
                if let Some((_, prior)) = best
                    && !less(&mut b, value, prior)?
                {
                    continue;
                }
                best = Some((v, value));
            }
        }
        let Some((u, _)) = best else { break };
        done[u] = true;
        for (i, e) in edges.iter().enumerate() {
            if e.from == u && !done[e.to] {
                relax(&mut b, &mut p, i, e)?;
            }
        }
    }
    finite(&mut b, edges, source, &p, &vec![false; n])?;
    Ok(p)
}

pub fn verify(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[Edge],
    source: usize,
    p: &Paths,
) -> Result<(), Error> {
    let mut b = input(ctx, n, edges, source)?;
    finite(&mut b, edges, source, p, &vec![false; n])
}

// Tight predecessor paths give upper bounds. Edge inequalities give lower
// bounds by telescoping, including closure of the reachable set.
fn finite(
    b: &mut WorkBudget,
    edges: &[Edge],
    source: usize,
    p: &Paths,
    excluded: &[bool],
) -> Result<(), Error> {
    let n = excluded.len();
    require(p.distance.len() == n && p.predecessor.len() == n)?;
    if !excluded[source] {
        require(p.distance[source] == Some(zero()))?;
    }
    for (v, d) in p.distance.iter().enumerate() {
        require(!excluded[v] || d.is_none())?;
        if let Some(value) = d {
            b.add_scalar(&zero(), value)?;
        }
        if d.is_none() || v == source {
            require(p.predecessor[v].is_none())?;
            continue;
        }
        let mut u = v;
        for _ in 0..n {
            b.charge(1)?;
            let e = p.predecessor[u]
                .and_then(|i| edges.get(i))
                .ok_or(Error::InvalidCertificate)?;
            require(e.to == u && p.distance[e.from].is_some())?;
            u = e.from;
            if u == source {
                break;
            }
        }
        require(u == source)?;
    }
    for (i, e) in edges.iter().enumerate() {
        if excluded[e.to] {
            continue;
        }
        require(!excluded[e.from])?;
        if let Some(x) = &p.distance[e.from] {
            let y = p.distance[e.to].as_ref().ok_or(Error::InvalidCertificate)?;
            let cost = b.add_scalar(x, &e.weight)?;
            require(!less(b, &cost, y)?)?;
            if p.predecessor[e.to] == Some(i) {
                require(&cost == y)?;
            }
        }
    }
    Ok(())
}

#[test]
fn tight_tree() {
    let c = EvaluationContext::default();
    let edges = [edge(0, 1, 2), edge(0, 2, 5), edge(1, 2, 1), edge(2, 2, 0)];
    let mut p = dijkstra(&c, 4, &edges, 0).unwrap();
    assert_eq!(p.distance[2], Some(edge(0, 0, 3).weight));
    assert_eq!(p.distance[3], None);
    p.predecessor[2] = Some(3);
    assert!(verify(&c, 4, &edges, 0, &p).is_err());
    assert!(dijkstra(&c, 1, &[edge(0, 0, -1)], 0).is_err());
    assert!(dijkstra(&c, 65, &[], 0).is_err());
}

/// A missing distance means unreachable unless marked unbounded.
/// Each cycle is a forward list of original edge IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SignedPaths {
    pub paths: Paths,
    pub unbounded: Vec<bool>,
    pub cycles: Vec<Vec<usize>>,
}

fn signed_input(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[Edge],
    source: usize,
) -> Result<WorkBudget, Error> {
    if source >= n {
        return Err(Error::InvalidInput);
    }
    weighted(ctx, n, edges, (128, 2048), true)
}

fn closure(n: usize, edges: &[Edge], seeds: &[usize]) -> Vec<bool> {
    let mut adj = vec![Vec::new(); n];
    for e in edges {
        adj[e.from].push(e.to);
    }
    let mut stack = seeds.to_vec();
    let mut seen = vec![false; n];
    while let Some(u) = stack.pop() {
        if !seen[u] {
            seen[u] = true;
            stack.extend_from_slice(&adj[u]);
        }
    }
    seen
}

// Strict relaxations leave a functional predecessor graph. Traverse each
// chain once, collecting its cycle only when it closes in the current walk.
fn cycles(p: &Paths, edges: &[Edge]) -> Vec<Vec<usize>> {
    let n = p.distance.len();
    let mut owner = vec![n; n];
    let mut out = Vec::new();
    for start in 0..n {
        let mut u = start;
        let mut walk = Vec::new();
        while owner[u] == n {
            owner[u] = start;
            let Some(i) = p.predecessor[u] else { break };
            walk.push(i);
            u = edges[i].from;
        }
        if owner[u] == start && p.predecessor[u].is_some() {
            let mut cycle = Vec::new();
            while let Some(i) = walk.pop() {
                cycle.push(i);
                if edges[i].to == u {
                    break;
                }
            }
            out.push(cycle);
        }
    }
    out
}

pub fn bellman_ford(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[Edge],
    source: usize,
) -> Result<SignedPaths, Error> {
    let mut b = signed_input(ctx, n, edges, source)?;
    let mut p = start(n, source);
    for _ in 0..n {
        b.charge(edges.len() as u64)?;
        let mut changed = false;
        for (i, e) in edges.iter().enumerate() {
            changed |= relax(&mut b, &mut p, i, e)?;
        }
        if !changed {
            break;
        }
    }
    b.charge((3 * n + edges.len()) as u64)?;
    let cycles = cycles(&p, edges);
    let seeds: Vec<_> = cycles.iter().map(|c| edges[c[0]].from).collect();
    let unbounded = closure(n, edges, &seeds);
    for (v, &affected) in unbounded.iter().enumerate() {
        if affected {
            p.distance[v] = None;
            p.predecessor[v] = None;
        }
    }
    let result = SignedPaths {
        paths: p,
        unbounded,
        cycles,
    };
    validate_signed(&mut b, n, edges, source, &result)?;
    Ok(result)
}

pub fn verify_signed(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[Edge],
    source: usize,
    p: &SignedPaths,
) -> Result<(), Error> {
    let mut b = signed_input(ctx, n, edges, source)?;
    validate_signed(&mut b, n, edges, source, p)
}

fn validate_signed(
    b: &mut WorkBudget,
    n: usize,
    edges: &[Edge],
    source: usize,
    p: &SignedPaths,
) -> Result<(), Error> {
    require(p.unbounded.len() == n && p.cycles.len() <= n)?;
    b.charge((3 * (n + edges.len())) as u64)?;
    let reachable = closure(n, edges, &[source]);
    let mut seeds = Vec::new();
    let mut remaining = n;
    for cycle in &p.cycles {
        require(!cycle.is_empty() && cycle.len() <= remaining)?;
        remaining -= cycle.len();
        let lookup = |i: usize| edges.get(i).ok_or(Error::InvalidCertificate);
        let root = lookup(cycle[0])?.from;
        require(reachable[root])?;
        let mut u = root;
        let mut sum = zero();
        for &i in cycle {
            let e = lookup(i)?;
            require(e.from == u)?;
            sum = b.add_scalar(&sum, &e.weight)?;
            u = e.to;
        }
        require(u == root && sum.numerator() < &Integer::zero())?;
        seeds.push(root);
    }
    // No omitted affected region can have feasible finite potentials:
    // summing its edge inequalities around a negative cycle contradicts 0 <= sum.
    require(closure(n, edges, &seeds) == p.unbounded)?;
    finite(b, edges, source, &p.paths, &p.unbounded)
}

#[test]
fn separate_negative_regions() {
    let ctx = EvaluationContext::default();
    let edges = [
        edge(0, 1, 1),
        edge(1, 2, -2),
        edge(0, 2, 3),
        edge(0, 3, 0),
        edge(3, 4, 1),
        edge(4, 3, -2),
        edge(4, 5, 1),
        edge(6, 6, -1),
        edge(0, 7, 2),
        edge(7, 7, -1),
    ];
    let mut p = bellman_ford(&ctx, 8, &edges, 0).unwrap();
    assert_eq!(p.paths.distance[2], Some(edge(0, 0, -1).weight));
    assert_eq!(
        p.unbounded,
        [false, false, false, true, true, true, false, true]
    );
    assert_eq!(p.cycles.len(), 2);
    p.cycles[0] = vec![7];
    assert!(verify_signed(&ctx, 8, &edges, 0, &p).is_err());
}
