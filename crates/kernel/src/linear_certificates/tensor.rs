//! Row-major tensors. Rank zero is one scalar; a zero extent means
//! empty storage. Empty contractions yield zero in every output slot.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tensor {
    pub shape: Vec<usize>,
    pub values: Vec<Rational>,
}

fn size(shape: &[usize]) -> Result<usize, Error> {
    if shape.len() > 4 {
        return Err(Error::UnsupportedSize);
    }
    let mut n = 1usize;
    for &extent in shape {
        if extent > 4096 {
            return Err(Error::UnsupportedSize);
        }
        n = n.checked_mul(extent).ok_or(Error::UnsupportedSize)?;
    }
    if n > 4096 {
        return Err(Error::UnsupportedSize);
    }
    Ok(n)
}

fn unpack(mut i: usize, shape: &[usize]) -> [usize; 4] {
    let mut indices = [0; 4];
    for (j, &n) in shape.iter().enumerate().rev() {
        indices[j] = i % n;
        i /= n;
    }
    indices
}

fn pack(shape: &[usize], indices: &[usize; 4]) -> usize {
    shape.iter().zip(indices).fold(0, |i, (n, x)| i * n + x)
}

impl Tensor {
    fn validate(&self, ctx: &EvaluationContext, b: &mut WorkBudget) -> Result<(), Error> {
        if self.values.len() != size(&self.shape)? {
            return Err(Error::InvalidInput);
        }
        b.charge(1)?;
        admit(ctx, b, &self.values)
    }

    /// Axis j of the output corresponds to axis permutation[j] of self.
    pub fn permute(&self, ctx: &EvaluationContext, permutation: &[usize]) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.validate(ctx, &mut b)?;
        if permutation.len() != self.shape.len() {
            return Err(Error::InvalidInput);
        }
        let mut shape = Vec::new();
        for (i, &axis) in permutation.iter().enumerate() {
            if axis >= self.shape.len() || permutation[..i].contains(&axis) {
                return Err(Error::InvalidInput);
            }
            shape.push(self.shape[axis]);
        }
        let n = size(&shape)?;
        b.charge((2 * n) as u64)?;
        let mut values = Vec::with_capacity(n);
        for i in 0..n {
            let out = unpack(i, &shape);
            let mut input = [0; 4];
            for (j, &axis) in permutation.iter().enumerate() {
                input[axis] = out[j];
            }
            values.push(self.values[pack(&self.shape, &input)].clone());
        }
        for (i, x) in self.values.iter().enumerate() {
            let input = unpack(i, &self.shape);
            let mut out = [0; 4];
            for (j, &axis) in permutation.iter().enumerate() {
                out[j] = input[axis];
            }
            require(values[pack(&shape, &out)] == *x)?;
        }
        Ok(Self { shape, values })
    }

    /// Free axes from the left operand precede free axes from the right.
    pub fn contract(
        &self,
        ctx: &EvaluationContext,
        right: &Self,
        pairs: &[(usize, usize)],
    ) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.validate(ctx, &mut b)?;
        right.validate(ctx, &mut b)?;
        if pairs.len() > 4 {
            return Err(Error::InvalidInput);
        }
        let mut used = [[false; 4]; 2];
        let mut shared = Vec::new();
        for &(i, j) in pairs {
            if i >= self.shape.len()
                || j >= right.shape.len()
                || self.shape[i] != right.shape[j]
                || used[0][i]
                || used[1][j]
            {
                return Err(Error::InvalidInput);
            }
            used[0][i] = true;
            used[1][j] = true;
            shared.push(self.shape[i]);
        }
        let mut shape = Vec::new();
        let mut free = Vec::new();
        for (side, t) in [self, right].iter().enumerate() {
            for (axis, &extent) in t.shape.iter().enumerate() {
                if !used[side][axis] {
                    shape.push(extent);
                    free.push((side, axis));
                }
            }
        }
        let n = size(&shape)?;
        let terms = size(&shared)?;
        b.charge((n * (terms + 1)) as u64)?;
        let mut values = Vec::with_capacity(n);
        for i in 0..n {
            let out = unpack(i, &shape);
            let mut coords = [[0; 4]; 2];
            for (k, &(side, axis)) in free.iter().enumerate() {
                coords[side][axis] = out[k];
            }
            let mut sum = q(0);
            for j in 0..terms {
                let indices = unpack(j, &shared);
                for (k, &(x, y)) in pairs.iter().enumerate() {
                    coords[0][x] = indices[k];
                    coords[1][y] = indices[k];
                }
                let x = &self.values[pack(&self.shape, &coords[0])];
                let y = &right.values[pack(&right.shape, &coords[1])];
                let term = b.multiply_scalar(x, y)?;
                sum = b.add_scalar(&sum, &term)?;
            }
            values.push(sum);
        }
        // Independent scatter: bucket right entries by contracted
        // coordinates, then accumulate matching pairs by output index.
        b.charge((self.values.len() + right.values.len() + n * terms) as u64)?;
        let mut buckets = vec![Vec::new(); terms];
        for (j, y) in right.values.iter().enumerate() {
            let d = unpack(j, &right.shape);
            let key = pairs.iter().fold(0, |s, &(_, v)| s * right.shape[v] + d[v]);
            buckets[key].push((d, y));
        }
        let mut check = vec![q(0); n];
        for (i, x) in self.values.iter().enumerate() {
            let a = unpack(i, &self.shape);
            let key = pairs.iter().fold(0, |s, &(u, _)| s * self.shape[u] + a[u]);
            for &(d, y) in &buckets[key] {
                let mut out = [0; 4];
                for (k, &(side, axis)) in free.iter().enumerate() {
                    out[k] = [a, d][side][axis];
                }
                let slot = &mut check[pack(&shape, &out)];
                let term = b.multiply_scalar(x, y)?;
                *slot = b.add_scalar(slot, &term)?;
            }
        }
        require(check == values)?;
        Ok(Self { shape, values })
    }

    pub fn kronecker(&self, ctx: &EvaluationContext, right: &Self) -> Result<Self, Error> {
        let mut b = WorkBudget::new(ctx.limits());
        self.validate(ctx, &mut b)?;
        right.validate(ctx, &mut b)?;
        if self.shape.len() != 2 || right.shape.len() != 2 {
            return Err(Error::InvalidInput);
        }
        let (m, n) = (right.shape[0], right.shape[1]);
        let shape = vec![self.shape[0] * m, self.shape[1] * n];
        let len = size(&shape)?;
        b.charge(len as u64)?;
        let mut values = Vec::with_capacity(len);
        for k in 0..len {
            let (i, j) = (k / shape[1], k % shape[1]);
            let a = &self.values[(i / m) * self.shape[1] + j / n];
            let d = &right.values[(i % m) * n + j % n];
            values.push(b.multiply_scalar(a, d)?);
        }
        Ok(Self { shape, values })
    }
}

#[test]
fn axes() {
    let c = EvaluationContext::default();
    let a = Tensor {
        shape: vec![2, 2],
        values: (1..=4).map(q).collect(),
    };
    let t = a.permute(&c, &[1, 0]).unwrap();
    assert_eq!(t.values, [1, 3, 2, 4].map(q));
    assert!(a.permute(&c, &[1, 1]).is_err());
    let gram = a.contract(&c, &a, &[(1, 1)]).unwrap();
    assert_eq!(gram.values, [5, 11, 11, 25].map(q));
    let scalar = a.contract(&c, &a, &[(0, 0), (1, 1)]).unwrap();
    assert_eq!(scalar.values, [q(30)]);
    assert!(scalar.shape.is_empty());
    let empty = Tensor {
        shape: vec![2, 0],
        values: vec![],
    };
    let zeros = empty.contract(&c, &empty, &[(1, 1)]).unwrap();
    assert_eq!(zeros.values, vec![q(0); 4]);
    assert!(a.contract(&c, &t, &[(0, 0), (0, 1)]).is_err());
    assert_eq!(a.kronecker(&c, &a).unwrap().values[15], q(16));
}
