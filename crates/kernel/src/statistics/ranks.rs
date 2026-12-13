//! Exact two-sided randomization tests. Pooled labels must be exchangeable.
//! Equal observations retain their index multiplicity in the null law.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tail {
    pub extreme: usize,
    pub assignments: usize,
    pub probability: Rational,
}

fn tail(b: &mut WorkBudget, extreme: usize, assignments: usize) -> Result<Tail, Error> {
    require(extreme > 0 && extreme <= assignments)?;
    let probability = b.quotient(&q(extreme), &q(assignments))?;
    Ok(Tail {
        extreme,
        assignments,
        probability,
    })
}

// Twice the midrank, in source order. Group ends are also ECDF jump indices.
fn ranks(b: &mut WorkBudget, data: &[Rational]) -> Result<(Vec<usize>, Vec<usize>), Error> {
    let order = sorted(b, data)?;
    let mut scores = vec![0; data.len()];
    let mut ends = Vec::new();
    let mut start = 0;
    for end in 1..=data.len() {
        if end == data.len() || data[order[end - 1]] != data[order[end]] {
            for &i in &order[start..end] {
                scores[i] = start + end + 1;
            }
            ends.push(end);
            start = end;
        }
    }
    require(scores.iter().sum::<usize>() == data.len() * (data.len() + 1))?;
    Ok((scores, ends))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TwoSample {
    pub u_first: Rational,
    pub u_second: Rational,
    pub mann_whitney: Tail,
    pub distance: Rational,
    pub kolmogorov_smirnov: Tail,
}

/// Joint indexed permutation reference for Mann–Whitney and two-sample KS.
/// At most 20 pooled observations and 100000 label assignments.
pub fn exchangeable_samples(
    ctx: &EvaluationContext,
    x: &[Rational],
    y: &[Rational],
) -> Result<TwoSample, Error> {
    let (n, m) = (x.len(), y.len());
    if n == 0 || m == 0 {
        return Err(Error::InvalidInput);
    }
    if n.saturating_add(m) > 20 {
        return Err(Error::UnsupportedSize);
    }
    let size = n + m;
    let count = (1..=n).fold(1, |v, i| v * (m + i) / i);
    if count > 100_000 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for value in x.iter().chain(y) {
        admit(ctx, &mut b, value)?;
    }
    b.charge((count * size * 2) as u64)?;
    let data = [x, y].concat();
    let order = sorted(&mut b, &data)?;
    let (scores, ends) = ranks(&mut b, &data)?;
    let statistics = |labels: usize| {
        let mut sum = 0;
        let mut first = 0;
        let mut distance = 0;
        let mut start = 0;
        for &end in &ends {
            for &i in &order[start..end] {
                if labels & (1 << i) != 0 {
                    sum += scores[i];
                    first += 1;
                }
            }
            distance = distance.max((first * size).abs_diff(end * n));
            start = end;
        }
        (sum - n * (n + 1), distance)
    };
    let mut mask = (1usize << n) - 1;
    let (u, d) = statistics(mask);
    let product = n * m;
    let mut rank_tail = 0;
    let mut ks_tail = 0;
    let mut seen = 0;
    while mask < 1 << size {
        let (a, z) = statistics(mask);
        rank_tail += usize::from(a.abs_diff(product) >= u.abs_diff(product));
        ks_tail += usize::from(z >= d);
        seen += 1;
        // Next bit set of the same cardinality (Gosper's successor).
        let low = mask & mask.wrapping_neg();
        let next = mask + low;
        mask = next | (((next ^ mask) >> 2) / low);
    }
    require(seen == count && d <= product && u <= 2 * product)?;
    Ok(TwoSample {
        u_first: b.quotient(&q(u), &q(2))?,
        u_second: b.quotient(&q(2 * product - u), &q(2))?,
        mann_whitney: tail(&mut b, rank_tail, count)?,
        distance: b.quotient(&q(d), &q(product))?,
        kolmogorov_smirnov: tail(&mut b, ks_tail, count)?,
    })
}

/// Wilcox convention drops zeros. Nonzero differences must admit independent
/// sign flips under the null. Returns W+ and its inclusive two-sided tail.
pub fn wilcox_sign_flips(
    ctx: &EvaluationContext,
    differences: &[Rational],
) -> Result<(Rational, Tail), Error> {
    if differences.len() > 4096 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let mut positive = 0usize;
    let mut magnitudes = Vec::new();
    for x in differences {
        admit(ctx, &mut b, x)?;
        if *x == q(0) {
            continue;
        }
        if magnitudes.len() == 16 {
            return Err(Error::UnsupportedSize);
        }
        if x.numerator() > &Integer::zero() {
            positive |= 1 << magnitudes.len();
            magnitudes.push(x.clone());
        } else {
            magnitudes.push(b.subtract_scalar(&q(0), x)?);
        }
    }
    let n = magnitudes.len();
    if n == 0 {
        return Err(Error::Undefined);
    }
    let (scores, _) = ranks(&mut b, &magnitudes)?;
    let total = n * (n + 1);
    b.charge((total * n) as u64)?;
    let mut frequencies = vec![0usize; total + 1];
    frequencies[0] = 1;
    let mut observed = 0;
    for (i, score) in scores.into_iter().enumerate() {
        if positive & (1 << i) != 0 {
            observed += score;
        }
        for j in (score..=total).rev() {
            frequencies[j] += frequencies[j - score];
        }
    }
    require(frequencies.iter().sum::<usize>() == 1 << n)?;
    let mut extreme = 0;
    for (i, frequency) in frequencies.into_iter().enumerate() {
        if (2 * i).abs_diff(total) >= (2 * observed).abs_diff(total) {
            extreme += frequency;
        }
    }
    let w = b.quotient(&q(observed), &q(2))?;
    Ok((w, tail(&mut b, extreme, 1 << n)?))
}

/// Spearman rho is sign times the nonnegative square root of squared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spearman {
    pub sign: i8,
    pub squared: Rational,
    pub two_sided: Tail,
}

fn permutations(x: &[usize], y: &mut [usize], start: usize, threshold: usize) -> usize {
    if start == x.len() {
        return usize::from(cross(x, y).unsigned_abs() >= threshold);
    }
    let mut hits = 0;
    for i in start..x.len() {
        y.swap(start, i);
        hits += permutations(x, y, start + 1, threshold);
        y.swap(start, i);
    }
    hits
}

// Scores sum to n(n+1). Centering therefore subtracts a fixed offset.
// n <= 8 keeps even the squared cross product within 32 bits.
fn cross(x: &[usize], y: &[usize]) -> isize {
    let dot: usize = x.iter().zip(y).map(|(a, b)| a * b).sum();
    let n = x.len();
    dot as isize - (n * (n + 1) * (n + 1)) as isize
}

/// Permute indexed y values under exchangeability, preserving tied ranks.
pub fn spearman(
    ctx: &EvaluationContext,
    x: &[Rational],
    y: &[Rational],
) -> Result<Spearman, Error> {
    let n = x.len();
    if n != y.len() || n == 0 {
        return Err(Error::InvalidInput);
    }
    if n > 8 {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for value in x.iter().chain(y) {
        admit(ctx, &mut b, value)?;
    }
    let (a, _) = ranks(&mut b, x)?;
    let (mut c, _) = ranks(&mut b, y)?;
    let denominator = cross(&a, &a) * cross(&c, &c);
    if denominator == 0 {
        return Err(Error::Undefined);
    }
    let numerator = cross(&a, &c);
    require(numerator * numerator <= denominator)?;
    let count: usize = (1..=n).product();
    b.charge((count * (n + 6)) as u64)?;
    let hits = permutations(&a, &mut c, 0, numerator.unsigned_abs());
    let squared = b.quotient(&q(numerator.pow(2) as usize), &q(denominator as usize))?;
    Ok(Spearman {
        sign: numerator.signum() as i8,
        squared,
        two_sided: tail(&mut b, hits, count)?,
    })
}

#[test]
fn indexed_ties_and_symmetry() {
    let ctx = EvaluationContext::default();
    let a = [q(1), q(1)];
    let b = [q(2), q(3)];
    let test = exchangeable_samples(&ctx, &a, &b).unwrap();
    assert_eq!(test.u_first, q(0));
    assert_eq!(test.distance, q(1));
    assert_eq!(test.mann_whitney.probability, frac(1, 3));
    assert_eq!(test.kolmogorov_smirnov, test.mann_whitney);
    let same = exchangeable_samples(&ctx, &a, &a).unwrap();
    assert_eq!(same.distance, q(0));
    assert_eq!(same.kolmogorov_smirnov.extreme, 6);
    assert_eq!(spearman(&ctx, &a, &b), Err(Error::Undefined));
    let rho = spearman(&ctx, &[q(1), q(1), q(2)], &[q(3), q(3), q(1)]).unwrap();
    assert_eq!((rho.sign, rho.squared), (-1, q(1)));
    assert_eq!(rho.two_sided.extreme, 2);
    let (w, p) = wilcox_sign_flips(&ctx, &[q(0), q(2), q(2), q(3)]).unwrap();
    assert_eq!((w, p.probability), (q(6), frac(1, 4)));
    assert_eq!(wilcox_sign_flips(&ctx, &[q(0)]), Err(Error::Undefined));
    let large = vec![q(0); 10];
    assert_eq!(
        exchangeable_samples(&ctx, &large, &large),
        Err(Error::UnsupportedSize)
    );
}
