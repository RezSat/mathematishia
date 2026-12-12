//! Minimum spanning forests of undirected rational multigraphs.
//! Edge directions are ignored. Loops cannot contribute to a tree.
use super::*;
use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Forest {
    pub edges: Vec<usize>,
    pub weight: Rational,
    /// Minimum vertex of the component, including isolated vertices.
    pub roots: Vec<usize>,
    /// Edge to the parent on the path to the component root.
    pub parent: Vec<Option<usize>>,
}

fn root(ids: &mut [usize], mut u: usize) -> usize {
    while ids[u] != u {
        ids[u] = ids[ids[u]];
        u = ids[u];
    }
    u
}

// Stable fallible merge sort preserves edge IDs on equal weights.
fn sort(
    b: &mut WorkBudget,
    edges: &[Edge],
    ids: &mut [usize],
    temp: &mut [usize],
) -> Result<(), Error> {
    if ids.len() < 2 {
        return Ok(());
    }
    let mid = ids.len() / 2;
    let (a, z) = ids.split_at_mut(mid);
    sort(b, edges, a, temp)?;
    sort(b, edges, z, temp)?;
    let (mut i, mut j) = (0, 0);
    for slot in &mut temp[..a.len() + z.len()] {
        if i == a.len() || (j < z.len() && less(b, &edges[z[j]].weight, &edges[a[i]].weight)?) {
            *slot = z[j];
            j += 1;
        } else {
            *slot = a[i];
            i += 1;
        }
    }
    ids.copy_from_slice(&temp[..ids.len()]);
    Ok(())
}

pub fn kruskal(ctx: &EvaluationContext, n: usize, edges: &[Edge]) -> Result<Forest, Error> {
    let mut b = weighted(ctx, n, edges, (256, 4096), true)?;
    b.charge((16 * edges.len() + 4 * n) as u64)?;
    let mut ids: Vec<_> = (0..edges.len()).collect();
    sort(&mut b, edges, &mut ids, &mut vec![0; edges.len()])?;
    let mut sets: Vec<_> = (0..n).collect();
    let mut size = vec![1usize; n];
    let mut adj = vec![Vec::new(); n];
    let mut f = Forest {
        edges: Vec::new(),
        weight: zero(),
        roots: vec![n; n],
        parent: vec![None; n],
    };
    for i in ids {
        let e = &edges[i];
        let mut u = root(&mut sets, e.from);
        let mut v = root(&mut sets, e.to);
        if u != v {
            if size[u] < size[v] {
                std::mem::swap(&mut u, &mut v);
            }
            sets[v] = u;
            size[u] += size[v];
            f.weight = b.add_scalar(&f.weight, &e.weight)?;
            f.edges.push(i);
            adj[e.from].push((e.to, i));
            adj[e.to].push((e.from, i));
        }
    }
    for r in 0..n {
        if f.roots[r] == n {
            f.roots[r] = r;
            let mut queue = VecDeque::from([r]);
            while let Some(u) = queue.pop_front() {
                for &(v, i) in &adj[u] {
                    if f.roots[v] == n {
                        f.parent[v] = Some(i);
                        f.roots[v] = r;
                        queue.push_back(v);
                    }
                }
            }
        }
    }
    check(&mut b, n, edges, &f)?;
    Ok(f)
}

pub fn verify(
    ctx: &EvaluationContext,
    n: usize,
    edges: &[Edge],
    f: &Forest,
) -> Result<(), Error> {
    let mut b = weighted(ctx, n, edges, (256, 4096), true)?;
    check(&mut b, n, edges, f)
}

fn check(b: &mut WorkBudget, n: usize, edges: &[Edge], f: &Forest) -> Result<(), Error> {
    require(f.edges.len() <= n && f.roots.len() == n && f.parent.len() == n)?;
    b.charge((n * n + 4 * n + edges.len()) as u64)?;
    b.add_scalar(&zero(), &f.weight)?;
    let mut selected = vec![false; edges.len()];
    let mut weight = zero();
    for &i in &f.edges {
        require(i < edges.len() && !selected[i])?;
        selected[i] = true;
        weight = b.add_scalar(&weight, &edges[i].weight)?;
    }
    require(weight == f.weight)?;
    let mut adj = vec![Vec::new(); n];
    let mut depth = vec![0usize; n];
    let mut queue = VecDeque::new();
    let mut up = vec![0; n];
    for (u, &r) in f.roots.iter().enumerate() {
        require(r <= u)?;
        if r == u {
            require(f.parent[u].is_none())?;
            queue.push_back(u);
        } else {
            let i = f.parent[u].ok_or(Error::InvalidCertificate)?;
            require(i < edges.len() && selected[i])?;
            selected[i] = false;
            let e = &edges[i];
            require(e.from == u || e.to == u)?;
            let v = if e.from == u { e.to } else { e.from };
            require(f.roots[v] == r)?;
            adj[v].push(u);
            up[u] = v;
        }
    }
    require(!selected.contains(&true))?;
    let mut reached = 0;
    while let Some(u) = queue.pop_front() {
        reached += 1;
        for &v in &adj[u] {
            depth[v] = depth[u] + 1;
            queue.push_back(v);
        }
    }
    require(reached == n)?;
    // Each edge must stay within one component. Replacing any tree
    // edge on its fundamental cycle must never lower the weight.
    for e in edges {
        let (mut u, mut v) = (e.from, e.to);
        require(f.roots[u] == f.roots[v])?;
        while u != v {
            if depth[u] < depth[v] {
                std::mem::swap(&mut u, &mut v);
            }
            let i = f.parent[u].ok_or(Error::InvalidCertificate)?;
            require(!less(b, &e.weight, &edges[i].weight)?)?;
            u = up[u];
        }
    }
    Ok(())
}

#[test]
fn exchange() {
    let ctx = EvaluationContext::default();
    let e = [edge(0, 1, 1), edge(1, 2, 2), edge(0, 2, 3), edge(1, 1, -5)];
    let mut f = kruskal(&ctx, 4, &e).unwrap();
    assert_eq!(f.roots, [0, 0, 0, 3]);
    assert_eq!(f.weight, e[2].weight);
    f.edges[1] = 2;
    f.parent[2] = Some(2);
    f.weight = edge(0, 0, 4).weight;
    assert!(verify(&ctx, 4, &e, &f).is_err());
}
