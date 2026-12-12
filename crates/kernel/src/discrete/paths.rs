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
