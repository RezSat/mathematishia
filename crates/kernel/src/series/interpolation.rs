//! Balanced subproduct and remainder trees over Q. Node order is retained.
use super::*;

struct Tree {
    product: Poly,
    children: Option<Box<(Tree, Tree)>>,
}

impl Tree {
    fn build(b: &mut WorkBudget, nodes: &[Rational]) -> Result<Self, Error> {
        if nodes.len() == 1 {
            return Ok(Self {
                product: Poly::new(vec![-&nodes[0], q(1)]),
                children: None,
            });
        }
        let (l, r) = nodes.split_at(nodes.len() / 2);
        let left = Self::build(b, l)?;
        let right = Self::build(b, r)?;
        let product = b.multiply(&left.product, &right.product)?;
        require(product.degree() == Some(nodes.len()))?;
        Ok(Self {
            product,
            children: Some(Box::new((left, right))),
        })
    }

    fn descend(
        &self,
        b: &mut WorkBudget,
        p: &Poly,
        values: &mut Vec<Rational>,
    ) -> Result<(), Error> {
        let (quotient, remainder) = b.divide(p, &self.product)?;
        let multiple = b.multiply(&quotient, &self.product)?;
        require(b.add(&multiple, &remainder)? == *p)?;
        require(remainder.degree() < self.product.degree())?;
        if let Some(pair) = &self.children {
            pair.0.descend(b, &remainder, values)?;
            pair.1.descend(b, &remainder, values)?;
        } else {
            let leaf = remainder.coefficients().first();
            values.push(leaf.cloned().unwrap_or_else(|| q(0)));
        }
        Ok(())
    }

    fn combine(&self, b: &mut WorkBudget, weights: &[Rational]) -> Result<Poly, Error> {
        let Some(pair) = &self.children else {
            return Ok(Poly::new(weights.to_vec()));
        };
        let (l, r) = weights.split_at(weights.len() / 2);
        let left = pair.0.combine(b, l)?;
        let right = pair.1.combine(b, r)?;
        let first = b.multiply(&left, &pair.1.product)?;
        let second = b.multiply(&right, &pair.0.product)?;
        Ok(b.add(&first, &second)?)
    }
}

fn prepare(ctx: &EvaluationContext, nodes: &[Rational]) -> Result<(WorkBudget, Tree), Error> {
    if nodes.is_empty() {
        return Err(Error::InvalidInput);
    }
    if nodes.len() > 64 || nodes.len() > ctx.limits().max_polynomial_degree {
        return Err(Error::UnsupportedSize);
    }
    let mut b = WorkBudget::new(ctx.limits());
    for (i, x) in nodes.iter().enumerate() {
        admit(ctx, &mut b, x)?;
        b.charge(i as u64)?;
        if nodes[..i].contains(x) {
            return Err(Error::InvalidInput);
        }
    }
    let tree = Tree::build(&mut b, nodes)?;
    for x in nodes {
        require(b.evaluate(&tree.product, x)? == q(0))?;
    }
    Ok((b, tree))
}

pub fn evaluate(
    ctx: &EvaluationContext,
    p: &Poly,
    nodes: &[Rational],
) -> Result<Vec<Rational>, Error> {
    let (mut b, tree) = prepare(ctx, nodes)?;
    polynomial(ctx, &mut b, p, 128)?;
    let mut result = Vec::new();
    tree.descend(&mut b, p, &mut result)?;
    require(result.len() == nodes.len())?;
    for (x, y) in nodes.iter().zip(&result) {
        require(b.evaluate(p, x)? == *y)?;
    }
    Ok(result)
}

pub fn interpolate(
    ctx: &EvaluationContext,
    nodes: &[Rational],
    values: &[Rational],
) -> Result<Poly, Error> {
    if nodes.len() != values.len() {
        return Err(Error::InvalidInput);
    }
    let (mut b, tree) = prepare(ctx, nodes)?;
    let derivative = b.differentiate(&tree.product)?;
    let mut weights = Vec::new();
    tree.descend(&mut b, &derivative, &mut weights)?;
    require(weights.len() == nodes.len())?;
    for (weight, y) in weights.iter_mut().zip(values) {
        admit(ctx, &mut b, y)?;
        require(*weight != q(0))?;
        *weight = b.quotient(y, weight)?;
    }
    let result = tree.combine(&mut b, &weights)?;
    require(result.coefficients().len() <= nodes.len())?;
    for (x, y) in nodes.iter().zip(values) {
        require(b.evaluate(&result, x)? == *y)?;
    }
    Ok(result)
}

#[test]
fn uneven_tree_and_duplicates() {
    let ctx = EvaluationContext::default();
    let nodes = [-q(1), q(0), q(2)];
    let p = Poly::new(vec![q(1), q(0), q(1)]);
    let y = evaluate(&ctx, &p, &nodes).unwrap();
    assert_eq!(y, [q(2), q(1), q(5)]);
    assert_eq!(interpolate(&ctx, &nodes, &y), Ok(p));
    let repeated = [q(0), q(0)];
    assert_eq!(
        interpolate(&ctx, &repeated, &repeated),
        Err(Error::InvalidInput)
    );
    assert_eq!(interpolate(&ctx, &[q(3)], &[q(0)]), Ok(Poly::zero()));
}
