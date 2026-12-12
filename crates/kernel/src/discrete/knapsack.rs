//! Exact 0/1 selection. Equal alternatives exclude the later item.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub weight: usize,
    pub value: Rational,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Selection {
    pub indices: Vec<usize>,
    pub weight: usize,
    pub value: Rational,
}

fn prepare(ctx: &EvaluationContext, n: usize, cap: usize) -> Result<WorkBudget, Error> {
    if n > 256 || cap > 10000 || (n + 1) * (cap + 1) > 1_000_000 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    b.charge(((n + 1) * (cap + 1)) as u64)?;
    Ok(b)
}

fn input(ctx: &EvaluationContext, items: &[Item], cap: usize) -> Result<WorkBudget, Error> {
    let mut b = prepare(ctx, items.len(), cap)?;
    for item in items {
        ctx.check_rational(&item.value)?;
        b.add_scalar(&zero(), &item.value)?;
    }
    Ok(b)
}

pub fn solve(ctx: &EvaluationContext, items: &[Item], cap: usize) -> Result<Selection, Error> {
    let mut b = input(ctx, items, cap)?;
    let mut row = vec![zero(); cap + 1];
    let mut take = vec![vec![false; cap + 1]; items.len()];
    for (i, item) in items.iter().enumerate() {
        for c in (item.weight..=cap).rev() {
            let candidate = b.add_scalar(&row[c - item.weight], &item.value)?;
            if less(&mut b, &row[c], &candidate)? {
                row[c] = candidate;
                take[i][c] = true;
            }
        }
    }
    let mut c = cap;
    let mut indices = Vec::new();
    for i in (0..items.len()).rev() {
        if take[i][c] {
            indices.push(i);
            c -= items[i].weight;
        }
    }
    indices.reverse();
    let result = Selection {
        indices,
        weight: cap - c,
        value: row[cap].clone(),
    };
    drop(row);
    check(&mut b, items, cap, &result)?;
    Ok(result)
}

pub fn verify(
    ctx: &EvaluationContext,
    items: &[Item],
    cap: usize,
    result: &Selection,
) -> Result<(), Error> {
    let mut b = input(ctx, items, cap)?;
    check(&mut b, items, cap, result)
}

fn check(b: &mut WorkBudget, items: &[Item], cap: usize, result: &Selection) -> Result<(), Error> {
    require(result.indices.len() <= items.len())?;
    b.add_scalar(&zero(), &result.value)?;
    let mut sum = zero();
    let mut weight = 0;
    let mut used = vec![false; items.len()];
    for &i in &result.indices {
        let item = items.get(i).ok_or(Error::InvalidCertificate)?;
        require(!used[i] && item.weight <= cap - weight)?;
        used[i] = true;
        weight += item.weight;
        sum = b.add_scalar(&sum, &item.value)?;
    }
    require(weight == result.weight && sum == result.value)?;
    // Independent upper bound: propagate attainable exact weights from
    // the opposite end using separate rows, then bound every feasible sum.
    b.charge(((items.len() + 1) * (cap + 1)) as u64)?;
    let mut possible = vec![None; cap + 1];
    possible[0] = Some(zero());
    for item in items.iter().rev() {
        let mut next = possible.clone();
        for (w, value) in possible.iter().enumerate() {
            if let Some(v) = value
                && item.weight <= cap - w
            {
                let y = b.add_scalar(v, &item.value)?;
                let slot = &mut next[w + item.weight];
                if let Some(old) = slot
                    && !less(b, old, &y)?
                {
                    continue;
                }
                *slot = Some(y);
            }
        }
        possible = next;
    }
    for value in possible.iter().flatten() {
        require(!less(b, &sum, value)?)?;
    }
    Ok(())
}

pub fn subset_sum(
    ctx: &EvaluationContext,
    weights: &[usize],
    target: usize,
) -> Result<Option<Vec<usize>>, Error> {
    let mut b = prepare(ctx, weights.len(), target)?;
    let mut parent = vec![None; target + 1];
    parent[0] = Some(weights.len());
    for (i, &w) in weights.iter().enumerate() {
        for s in (w..=target).rev() {
            if parent[s].is_none() && parent[s - w].is_some() {
                parent[s] = Some(i);
            }
        }
    }
    let result = parent[target].map(|_| {
        let mut path = Vec::new();
        let mut s = target;
        while s > 0 {
            let Some(i) = parent[s] else { break };
            path.push(i);
            s -= weights[i];
        }
        path.reverse();
        path
    });
    check_subset(&mut b, weights, target, result.as_deref())?;
    Ok(result)
}

pub fn verify_subset(
    ctx: &EvaluationContext,
    weights: &[usize],
    target: usize,
    indices: Option<&[usize]>,
) -> Result<(), Error> {
    let mut b = prepare(ctx, weights.len(), target)?;
    check_subset(&mut b, weights, target, indices)
}

fn check_subset(
    b: &mut WorkBudget,
    weights: &[usize],
    target: usize,
    indices: Option<&[usize]>,
) -> Result<(), Error> {
    if let Some(ids) = indices {
        require(ids.len() <= weights.len())?;
        let mut used = vec![false; weights.len()];
        let mut remaining = target;
        for &i in ids {
            require(i < weights.len() && !used[i] && weights[i] <= remaining)?;
            remaining -= weights[i];
            used[i] = true;
        }
        return require(remaining == 0);
    }
    b.charge(((target + 1) * (weights.len() + 1)) as u64)?;
    let mut residual = vec![false; target + 1];
    residual[target] = true;
    for &w in weights.iter().rev() {
        if w <= target {
            for r in 0..=target - w {
                let reachable = residual[r + w];
                residual[r] |= reachable;
            }
        }
    }
    require(!residual[0])
}

#[test]
fn zero_weight_and_no_reuse() {
    let ctx = EvaluationContext::default();
    let item = |weight, value| Item {
        weight,
        value: edge(0, 0, value).weight,
    };
    let items = [item(2, 3), item(3, 4), item(4, 5), item(0, 1), item(0, -2)];
    let mut s = solve(&ctx, &items, 5).unwrap();
    assert_eq!(s.indices, [0, 1, 3]);
    assert_eq!(s.value, edge(0, 0, 8).weight);
    s.indices.push(3);
    assert!(verify(&ctx, &items, 5, &s).is_err());
    assert_eq!(subset_sum(&ctx, &[2, 3], 4), Ok(None));
    assert_eq!(subset_sum(&ctx, &[0, 2, 3], 5), Ok(Some(vec![1, 2])));
    assert!(verify_subset(&ctx, &[2], 2, None).is_err());
    assert!(verify_subset(&ctx, &[2], 4, Some(&[0, 0])).is_err());
    assert!(subset_sum(&ctx, &[], usize::MAX).is_err());
}
