//! Linear convolution with zero padding, exact root checks and a full
//! schoolbook cross-check. No change to the default polynomial multiplier.
use super::*;

fn transform(a: &mut [u32], root: u32, p: u32) -> Result<(), Error> {
    let n = a.len();
    require(power(root, n as u32, p) == 1)?;
    require(n == 1 || power(root, (n / 2) as u32, p) != 1)?;
    for i in 1..n {
        let j = i.reverse_bits() >> (usize::BITS - n.trailing_zeros());
        if i < j {
            a.swap(i, j);
        }
    }
    let mut width = 2;
    while width <= n {
        let step = power(root, (n / width) as u32, p);
        for chunk in a.chunks_exact_mut(width) {
            let (left, right) = chunk.split_at_mut(width / 2);
            let mut w = 1;
            for (x, y) in left.iter_mut().zip(right) {
                let t = *y * w % p;
                *y = (*x + p - t) % p;
                *x = (*x + t) % p;
                w = w * step % p;
            }
        }
        width *= 2;
    }
    Ok(())
}

fn image(a: &[i16], b: &[i16], n: usize, p: u32) -> Result<Vec<u32>, Error> {
    let order = n as u32;
    let root = (1..p)
        .find(|&w| power(w, order, p) == 1 && (n == 1 || power(w, order / 2, p) != 1))
        .ok_or(Error::InvalidCertificate)?;
    let forward = |input: &[i16]| {
        let mut v = vec![0; n];
        for (x, &y) in v.iter_mut().zip(input) {
            *x = i32::from(y).rem_euclid(p as i32) as u32;
        }
        transform(&mut v, root, p)?;
        Ok::<_, Error>(v)
    };
    let mut x = forward(a)?;
    for (u, v) in x.iter_mut().zip(forward(b)?) {
        *u = *u * v % p;
    }
    transform(&mut x, power(root, p - 2, p), p)?;
    let scale = power(order, p - 2, p);
    for v in &mut x {
        *v = *v * scale % p;
    }
    Ok(x)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Product {
    pub coefficients: Vec<i64>,
    /// None when the available primes cannot certify centered lifting.
    pub lifting_modulus: Option<u64>,
}

fn peak(input: &[i16]) -> u64 {
    input
        .iter()
        .map(|x| u64::from(x.unsigned_abs()))
        .max()
        .unwrap_or(0)
}

/// Nonempty coefficient vectors, in increasing powers. Every reference
/// coefficient is a sum of at most 32 products bounded by 2^30.
pub fn multiply(ctx: &EvaluationContext, a: &[i16], b: &[i16]) -> Result<Product, Error> {
    if a.is_empty() || b.is_empty() {
        return Err(Error::InvalidInput);
    }
    if a.len().max(b.len()) > 32 {
        return Err(Error::UnsupportedSize);
    }
    let mut work = WorkBudget::new(ctx.limits());
    let len = a.len() + b.len() - 1;
    let n = len.next_power_of_two();
    work.charge((len + a.len() * b.len()) as u64)?;
    let bound = a.len().min(b.len()) as u64 * peak(a) * peak(b);
    let mut reference = vec![0_i64; len];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            reference[i + j] += i64::from(x) * i64::from(y);
        }
    }
    let mut residues = vec![0; n];
    let mut modulus = 1;
    for p in [17_u32, 97, 193, 241, 113, 41, 73] {
        if !(p - 1).is_multiple_of(n as u32) {
            continue;
        }
        work.charge(32 * u64::from(p) + 64 * n as u64)?;
        require(crate::is_small_prime(p))?;
        let values = image(a, b, n, p)?;
        require(values[len..].iter().all(|&x| x == 0))?;
        lift(&mut residues, &mut modulus, &values, p)?;
        if modulus > 2 * bound {
            let mut coefficients = Vec::with_capacity(len);
            for &r in &residues[..len] {
                let mut x = r as i64;
                if r > modulus / 2 {
                    x -= modulus as i64;
                }
                require(x.unsigned_abs() <= bound)?;
                coefficients.push(x);
            }
            require(coefficients == reference)?;
            return Ok(Product {
                coefficients,
                lifting_modulus: Some(modulus),
            });
        }
    }
    Ok(Product {
        coefficients: reference,
        lifting_modulus: None,
    })
}

#[test]
fn signed_products_and_fallback() {
    let c = EvaluationContext::default();
    let answer = multiply(&c, &[1, 2], &[3, 4]).unwrap();
    assert_eq!(answer.coefficients, [3, 10, 8]);
    assert_eq!(answer.lifting_modulus, Some(17 * 97));
    let signed = multiply(&c, &[1, -1], &[1, 1]).unwrap();
    assert_eq!(signed.coefficients, [1, 0, -1]);
    assert_eq!(multiply(&c, &[-2], &[3]).unwrap().coefficients, [-6]);
    assert!(transform(&mut [0; 4], 1, 17).is_err());
    let high = multiply(&c, &[i16::MIN; 32], &[i16::MIN; 32]).unwrap();
    assert_eq!(high.lifting_modulus, None);
    assert_eq!(high.coefficients[31], 1_i64 << 35);
    assert!(multiply(&c, &[0; 33], &[1]).is_err());
}
