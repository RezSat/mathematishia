//! Binary linear codes, with bit j representing coordinate j.
//! Correction is conditional on at most one flipped bit.
use super::*;

fn mask(n: usize) -> u32 {
    u32::MAX >> (32 - n)
}

fn rank(rows: &[u32], n: usize) -> usize {
    let mut basis = [0u32; 32];
    let mut count = 0;
    for &row in rows {
        let mut x = row;
        for (i, pivot) in basis.iter_mut().enumerate().take(n) {
            if x & (1 << i) == 0 {
                continue;
            }
            if *pivot == 0 {
                *pivot = x;
                count += 1;
                break;
            }
            x ^= *pivot;
        }
    }
    count
}

fn syndrome(checks: &[u32], word: u32) -> u32 {
    let mut result = 0;
    for (i, &row) in checks.iter().enumerate() {
        result |= ((row & word).count_ones() & 1) << i;
    }
    result
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Binary {
    n: usize,
    generators: Vec<u32>,
    checks: Vec<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decoding {
    Codeword,
    Corrected { bit: usize, word: u32 },
    Ambiguous,
    OutsideModel,
}

impl Binary {
    /// Full row ranks and G H^T=0 imply row(G) = kernel(H).
    pub fn new(
        ctx: &EvaluationContext,
        n: usize,
        generators: &[u32],
        checks: &[u32],
    ) -> Result<Self, Error> {
        let k = generators.len();
        if n > 32 || k > 16 {
            return Err(Error::UnsupportedSize);
        }
        if k == 0 || k >= n || checks.len() != n - k {
            return Err(Error::InvalidInput);
        }
        let mut b = WorkBudget::new(ctx.limits());
        b.charge((n * n + k * checks.len()) as u64)?;
        if generators.iter().chain(checks).any(|x| *x > mask(n))
            || rank(generators, n) != k
            || rank(checks, n) != n - k
            || generators.iter().any(|&row| syndrome(checks, row) != 0)
        {
            return Err(Error::InvalidInput);
        }
        Ok(Self {
            n,
            generators: generators.to_vec(),
            checks: checks.to_vec(),
        })
    }

    pub fn encode(&self, ctx: &EvaluationContext, message: u32) -> Result<u32, Error> {
        if message > mask(self.generators.len()) {
            return Err(Error::InvalidInput);
        }
        WorkBudget::new(ctx.limits()).charge(self.n as u64)?;
        let mut word = 0;
        for (i, row) in self.generators.iter().enumerate() {
            if message & (1 << i) != 0 {
                word ^= row;
            }
        }
        require(syndrome(&self.checks, word) == 0)?;
        Ok(word)
    }

    /// A zero column makes even a zero syndrome ambiguous under the
    /// single-error model. No assumption is made that a flip occurred.
    pub fn decode(
        &self,
        ctx: &EvaluationContext,
        received: u32,
    ) -> Result<(u32, Decoding), Error> {
        if received > mask(self.n) {
            return Err(Error::InvalidInput);
        }
        let mut b = WorkBudget::new(ctx.limits());
        b.charge(((self.n + 2) * self.checks.len()) as u64)?;
        let s = syndrome(&self.checks, received);
        let mut candidate = (s == 0).then_some(Decoding::Codeword);
        for bit in 0..self.n {
            if syndrome(&self.checks, 1 << bit) == s {
                if candidate.is_some() {
                    return Ok((s, Decoding::Ambiguous));
                }
                let word = received ^ (1 << bit);
                require(syndrome(&self.checks, word) == 0)?;
                candidate = Some(Decoding::Corrected { bit, word });
            }
        }
        Ok((s, candidate.unwrap_or(Decoding::OutsideModel)))
    }
}

#[test]
fn unique_duplicate_and_invisible_errors() {
    let ctx = EvaluationContext::default();
    let code = Binary::new(&ctx, 3, &[7], &[3, 6]).unwrap();
    assert_eq!(code.encode(&ctx, 1), Ok(7));
    assert_eq!(
        code.decode(&ctx, 5),
        Ok((3, Decoding::Corrected { bit: 1, word: 7 }))
    );
    let duplicate = Binary::new(&ctx, 2, &[3], &[3]).unwrap();
    assert_eq!(duplicate.decode(&ctx, 1), Ok((1, Decoding::Ambiguous)));
    let invisible = Binary::new(&ctx, 2, &[1], &[2]).unwrap();
    assert_eq!(invisible.decode(&ctx, 0), Ok((0, Decoding::Ambiguous)));
    assert!(Binary::new(&ctx, 3, &[7], &[3, 3]).is_err());
}
