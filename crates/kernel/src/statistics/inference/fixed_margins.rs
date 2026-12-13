//! Exact independence test conditional on both margins. Under the null,
//! assign distinct column items uniformly to rows of prescribed sizes.
//! The inclusive tail orders tables by probability, not Pearson statistic.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reference {
    pub tables: usize,
    pub observed_mass: Rational,
    pub two_sided: Rational,
}

struct Search {
    rows: Vec<usize>,
    cols: Vec<usize>,
    observed: Rational,
    total: Rational,
    tail: Rational,
    tables: usize,
}

impl Search {
    // Depth <= 16. Each cell selects a subset of the remaining items
    // in its column. The final row and column are forced.
    fn visit(
        &mut self,
        b: &mut WorkBudget,
        i: usize,
        j: usize,
        left: usize,
        weight: &Rational,
    ) -> Result<(), Error> {
        b.charge(1)?;
        if i + 1 == self.rows.len() {
            require(self.cols.iter().sum::<usize>() == left)?;
            if self.tables == 100_000 {
                return Err(Error::UnsupportedSize);
            }
            self.tables += 1;
            self.total = b.add_scalar(&self.total, weight)?;
            if le(b, weight, &self.observed)? {
                self.tail = b.add_scalar(&self.tail, weight)?;
            }
            return Ok(());
        }
        let capacity = self.cols[j + 1..].iter().sum::<usize>();
        let available = self.cols[j];
        for k in left.saturating_sub(capacity)..=left.min(available) {
            let ways = counts::choose(b, available, k)?;
            let next = b.multiply_scalar(weight, &ways)?;
            self.cols[j] -= k;
            if j + 1 == self.cols.len() {
                require(k == left)?;
                self.visit(b, i + 1, 0, self.rows[i + 1], &next)?;
            } else {
                self.visit(b, i, j + 1, left - k, &next)?;
            }
            self.cols[j] += k;
        }
        Ok(())
    }
}

/// Positive margins, 2..=4 rows and columns, at most 32 observations.
/// No asymptotic fallback if the exact enumeration exceeds its budget.
pub fn exact(ctx: &EvaluationContext, table: &[Vec<u32>]) -> Result<Reference, Error> {
    let r = table.len();
    let c = table.first().map_or(0, Vec::len);
    if r > 4 || c > 4 {
        return Err(Error::UnsupportedSize);
    }
    if r < 2 || c < 2 || table.iter().any(|row| row.len() != c) {
        return Err(Error::InvalidInput);
    }
    let mut rows = vec![0; r];
    let mut cols = vec![0; c];
    let mut n = 0;
    for (i, row) in table.iter().enumerate() {
        for (j, &x) in row.iter().enumerate() {
            if x > 32 {
                return Err(Error::UnsupportedSize);
            }
            rows[i] += x as usize;
            cols[j] += x as usize;
            n += x as usize;
        }
    }
    if n > 32 {
        return Err(Error::UnsupportedSize);
    }
    if rows.contains(&0) || cols.contains(&0) {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    let mut denominator = q(1);
    let mut observed = q(1);
    let mut remaining = cols.clone();
    for (row, &size) in table.iter().zip(&rows) {
        let choices = counts::choose(&mut b, n, size)?;
        denominator = b.multiply_scalar(&denominator, &choices)?;
        n -= size;
        for (left, &cell) in remaining.iter_mut().zip(row) {
            let ways = counts::choose(&mut b, *left, cell as usize)?;
            observed = b.multiply_scalar(&observed, &ways)?;
            *left -= cell as usize;
        }
    }
    let mut search = Search {
        rows,
        cols,
        observed,
        total: q(0),
        tail: q(0),
        tables: 0,
    };
    search.visit(&mut b, 0, 0, search.rows[0], &q(1))?;
    require(search.total == denominator && le(&mut b, &search.observed, &search.tail)?)?;
    Ok(Reference {
        tables: search.tables,
        observed_mass: b.quotient(&search.observed, &denominator)?,
        two_sided: b.quotient(&search.tail, &denominator)?,
    })
}

#[test]
fn rectangular_probability_ordering() {
    let ctx = EvaluationContext::default();
    let square = exact(&ctx, &[vec![2, 0], vec![0, 2]]).unwrap();
    assert_eq!(square.observed_mass, frac(1, 6));
    assert_eq!(square.two_sided, frac(1, 3));
    let wide = exact(&ctx, &[vec![2, 0, 0], vec![0, 1, 1]]).unwrap();
    let tall = exact(&ctx, &[vec![2, 0], vec![0, 1], vec![0, 1]]).unwrap();
    assert_eq!(wide, tall);
    assert_eq!(wide.tables, 4);
    assert_eq!(wide.two_sided, frac(1, 3));
    assert_eq!(
        exact(&ctx, &[vec![2, 0], vec![1, 0]]),
        Err(Error::InvalidInput)
    );
}
