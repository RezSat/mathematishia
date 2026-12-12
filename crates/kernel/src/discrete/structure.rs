//! Directed and undirected certificates over dense vertex IDs.
use super::*;
use std::collections::VecDeque;

type Adj = Vec<Vec<usize>>;

fn graph(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[(usize, usize)],
) -> Result<(WorkBudget, Adj, Adj), Error> {
    if n > 256 || edges.len() > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    b.charge((1 + n + edges.len()) as u64)?;
    let mut out = vec![Vec::new(); n];
    let mut rev = vec![Vec::new(); n];
    for &(u, v) in edges {
        if u >= n || v >= n {
            return Err(Error::InvalidInput);
        }
        out[u].push(v);
        rev[v].push(u);
    }
    Ok((b, out, rev))
}

// Stack depth is bounded by the vertex cap. Postorder is needed only
// for the first pass of Kosaraju.
fn visit(u: usize, adj: &Adj, label: usize, ids: &mut [usize], order: &mut Vec<usize>) {
    if ids[u] == usize::MAX {
        ids[u] = label;
        for &v in &adj[u] {
            visit(v, adj, label, ids, order);
        }
        order.push(u);
    }
}

/// IDs are contiguous in topological order of the condensation.
pub fn scc(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[(usize, usize)],
) -> Result<Vec<usize>, Error> {
    let (mut b, out, rev) = graph(ctx, n, edges)?;
    b.charge((2 * (n + edges.len())) as u64)?;
    let mut ids = vec![usize::MAX; n];
    let mut order = Vec::new();
    for u in 0..n {
        visit(u, &out, 0, &mut ids, &mut order);
    }
    ids.fill(usize::MAX);
    let mut label = 0;
    let mut done = Vec::new();
    for u in order.into_iter().rev() {
        if ids[u] == usize::MAX {
            visit(u, &rev, label, &mut ids, &mut done);
            label += 1;
        }
    }
    check_scc(&mut b, &out, &rev, &ids)?;
    Ok(ids)
}

pub fn verify_scc(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[(usize, usize)],
    ids: &[usize],
) -> Result<(), Error> {
    let (mut b, out, rev) = graph(ctx, n, edges)?;
    check_scc(&mut b, &out, &rev, ids)
}

fn check_scc(b: &mut WorkBudget, out: &Adj, rev: &Adj, ids: &[usize]) -> Result<(), Error> {
    let n = out.len();
    require(ids.len() == n)?;
    b.charge((4 * n + 2 * out.iter().map(Vec::len).sum::<usize>()) as u64)?;
    let mut roots = vec![None; n];
    for (v, &id) in ids.iter().enumerate() {
        require(id < n)?;
        roots[id] = Some(v);
    }
    let k = roots.iter().take_while(|x| x.is_some()).count();
    require(roots[k..].iter().all(Option::is_none))?;
    for (adj, forward) in [(out, true), (rev, false)] {
        let mut seen = vec![false; n];
        let mut stack: Vec<_> = roots.iter().flatten().copied().collect();
        while let Some(u) = stack.pop() {
            if !seen[u] {
                seen[u] = true;
                for &v in &adj[u] {
                    if forward {
                        require(ids[u] <= ids[v])?;
                    }
                    if ids[u] == ids[v] {
                        stack.push(v);
                    }
                }
            }
        }
        require(seen.into_iter().all(|x| x))?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Topology {
    Order(Vec<usize>),
    /// Distinct vertices with implicit final edge back to the first.
    Cycle(Vec<usize>),
}

pub fn topology(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[(usize, usize)],
) -> Result<Topology, Error> {
    let (mut b, out, rev) = graph(ctx, n, edges)?;
    b.charge((4 * n + 2 * edges.len()) as u64)?;
    let mut degree: Vec<_> = rev.iter().map(Vec::len).collect();
    let mut queue: VecDeque<_> = (0..n).filter(|&v| degree[v] == 0).collect();
    let mut order = Vec::new();
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &out[u] {
            degree[v] -= 1;
            if degree[v] == 0 {
                queue.push_back(v);
            }
        }
    }
    let result = if let Some(mut u) = degree.iter().position(|&d| d > 0) {
        // Every remaining vertex has an incoming residual edge. Following
        // one per vertex until repetition isolates a cycle, excluding tails.
        let mut pos = vec![n; n];
        let mut walk = Vec::new();
        while pos[u] == n {
            pos[u] = walk.len();
            walk.push(u);
            u = *rev[u]
                .iter()
                .find(|&&v| degree[v] > 0)
                .ok_or(Error::InvalidCertificate)?;
        }
        Topology::Cycle(walk[pos[u]..].iter().rev().copied().collect())
    } else {
        Topology::Order(order)
    };
    check_order(&mut b, &out, &result)?;
    Ok(result)
}

pub fn verify_topology(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[(usize, usize)],
    result: &Topology,
) -> Result<(), Error> {
    let (mut b, out, _) = graph(ctx, n, edges)?;
    check_order(&mut b, &out, result)
}

fn check_order(b: &mut WorkBudget, out: &Adj, result: &Topology) -> Result<(), Error> {
    let n = out.len();
    b.charge((2 * n + out.iter().map(Vec::len).sum::<usize>()) as u64)?;
    let mut rank = vec![n; n];
    let (Topology::Cycle(list) | Topology::Order(list)) = result;
    require(list.len() <= n)?;
    for (i, &v) in list.iter().enumerate() {
        require(v < n && rank[v] == n)?;
        rank[v] = i;
    }
    match result {
        Topology::Order(_) => {
            require(list.len() == n)?;
            for (u, row) in out.iter().enumerate() {
                require(row.iter().all(|&v| rank[u] < rank[v]))?;
            }
        }
        Topology::Cycle(_) => {
            require(!list.is_empty())?;
            for (i, &u) in list.iter().enumerate() {
                require(out[u].contains(&list[(i + 1) % list.len()]))?;
            }
        }
    }
    Ok(())
}

#[test]
fn directed() {
    let ctx = EvaluationContext::default();
    let e = [(0, 1), (1, 0), (1, 2)];
    let ids = scc(&ctx, 4, &e).unwrap();
    assert_eq!(ids[0], ids[1]);
    assert!(ids[1] < ids[2]);
    assert_ne!(ids[2], ids[3]);
    assert!(verify_scc(&ctx, 4, &e, &[0, 1, 2, 3]).is_err());
    assert!(verify_scc(&ctx, 4, &e, &[0, 0, 0, 1]).is_err());
    assert!(matches!(topology(&ctx, 4, &e), Ok(Topology::Cycle(_))));
    let dag = [(0, 1), (1, 2)];
    assert_eq!(topology(&ctx, 3, &dag), Ok(Topology::Order(vec![0, 1, 2])));
    assert!(verify_topology(&ctx, 3, &dag, &Topology::Cycle(vec![0, 1])).is_err());
}

/// The first 'left' vertices are the left part. Pairs index input edges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matching {
    pub pairs: Vec<usize>,
    pub cover: Vec<bool>,
}

fn bipartite(
    ctx: &EvaluationContext,
    n: usize,
    left: usize,
    edges: &[(usize, usize)],
) -> Result<(WorkBudget, Adj), Error> {
    let (b, mut out, _) = graph(ctx, n, edges)?;
    if left > n {
        return Err(Error::InvalidInput);
    }
    for row in &mut out {
        row.clear();
    }
    for (i, &(u, v)) in edges.iter().enumerate() {
        if u >= left || v < left {
            return Err(Error::InvalidInput);
        }
        out[u].push(i);
    }
    Ok((b, out))
}

pub fn matching(
    ctx: &EvaluationContext,
    n: usize,
    left: usize,
    edges: &[(usize, usize)],
) -> Result<Matching, Error> {
    let (mut b, adj) = bipartite(ctx, n, left, edges)?;
    // Unit-flow residual BFS with implicit source and sink. Only matched
    // edges can be traversed from right to left.
    let mut mate: Vec<Option<usize>> = vec![None; n];
    loop {
        b.charge((3 * n + edges.len() + 1) as u64)?;
        let mut seen = vec![false; n];
        let mut parent = vec![None; n];
        let mut queue = VecDeque::new();
        for u in 0..left {
            if mate[u].is_none() {
                seen[u] = true;
                queue.push_back(u);
            }
        }
        let mut end = None;
        'search: while let Some(u) = queue.pop_front() {
            for &i in &adj[u] {
                let v = edges[i].1;
                if seen[v] || mate[u] == Some(i) {
                    continue;
                }
                seen[v] = true;
                parent[v] = Some(i);
                if let Some(j) = mate[v] {
                    let w = edges[j].0;
                    seen[w] = true;
                    queue.push_back(w);
                } else {
                    end = Some(v);
                    break 'search;
                }
            }
        }
        let Some(mut v) = end else {
            let result = Matching {
                pairs: mate[..left].iter().flatten().copied().collect(),
                cover: (0..n).map(|u| seen[u] != (u < left)).collect(),
            };
            check_matching(&mut b, n, edges, &result)?;
            return Ok(result);
        };
        loop {
            let i = parent[v].ok_or(Error::InvalidCertificate)?;
            let u = edges[i].0;
            mate[v] = Some(i);
            let Some(old) = mate[u].replace(i) else { break };
            v = edges[old].1;
        }
    }
}

pub fn verify_matching(
    ctx: &EvaluationContext,
    n: usize,
    left: usize,
    edges: &[(usize, usize)],
    result: &Matching,
) -> Result<(), Error> {
    let (mut b, _) = bipartite(ctx, n, left, edges)?;
    check_matching(&mut b, n, edges, result)
}

fn check_matching(
    b: &mut WorkBudget,
    n: usize,
    edges: &[(usize, usize)],
    result: &Matching,
) -> Result<(), Error> {
    require(result.cover.len() == n && result.pairs.len() <= n / 2)?;
    b.charge((2 * n + edges.len()) as u64)?;
    let mut used = vec![false; n];
    for &i in &result.pairs {
        let &(u, v) = edges.get(i).ok_or(Error::InvalidCertificate)?;
        require(!used[u] && !used[v])?;
        used[u] = true;
        used[v] = true;
    }
    require(result.cover.iter().filter(|&&x| x).count() == result.pairs.len())?;
    require(
        edges
            .iter()
            .all(|&(u, v)| result.cover[u] || result.cover[v]),
    )
}

#[test]
fn rerouting() {
    let ctx = EvaluationContext::default();
    let edges = [(0, 2), (0, 3), (1, 2)];
    let mut result = matching(&ctx, 4, 2, &edges).unwrap();
    assert_eq!(result.pairs, [1, 2]);
    result.cover.fill(false);
    assert!(verify_matching(&ctx, 4, 2, &edges, &result).is_err());
    assert!(matching(&ctx, 4, 1, &edges).is_err());
    assert!(matching(&ctx, 4, 2, &[]).unwrap().pairs.is_empty());
}
