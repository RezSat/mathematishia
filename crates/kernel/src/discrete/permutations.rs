//! Complete bounded enumeration by right multiplication. Composition
//! p after q sends i to p[q[i]]. Parent links certify generator words
//! without allocating a separate long word for every group element.
use super::*;
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Element {
    pub image: Vec<usize>,
    /// Earlier element index and generator index. Only identity has None.
    pub parent: Option<(usize, usize)>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Orbit {
    pub points: Vec<usize>,
    pub stabilizer: Vec<usize>,
    /// Element indices carrying the base point to the corresponding image.
    pub representatives: Vec<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Enumeration {
    pub elements: Vec<Element>,
    /// None at the size cap. The table then gives a lower bound only.
    pub complete_orbit: Option<Orbit>,
}

fn compose(left: &[usize], right: &[usize]) -> Vec<usize> {
    right.iter().map(|&i| left[i]).collect()
}

pub fn enumerate(
    ctx: &EvaluationContext,
    degree: usize,
    generators: &[Vec<usize>],
    base: usize,
    cap: usize,
) -> Result<Enumeration, Error> {
    if degree > 8 || cap > 4096 || generators.len() > 32 {
        return Err(Error::UnsupportedSize);
    }
    if base >= degree || cap == 0 {
        return Err(Error::InvalidInput);
    }
    let mut b = WorkBudget::new(ctx.limits());
    b.charge((1 + generators.len() * degree) as u64)?;
    let identity: Vec<_> = (0..degree).collect();
    for g in generators {
        if g.len() != degree {
            return Err(Error::InvalidInput);
        }
        let mut sorted = g.clone();
        sorted.sort_unstable();
        if sorted != identity {
            return Err(Error::InvalidInput);
        }
    }
    let mut elements = vec![Element {
        image: identity.clone(),
        parent: None,
    }];
    let mut ids = BTreeMap::from([(identity, 0)]);
    let mut i = 0;
    while i < elements.len() {
        for (j, generator) in generators.iter().enumerate() {
            b.charge((degree + 1) as u64)?;
            let image = compose(&elements[i].image, generator);
            if ids.contains_key(&image) {
                continue;
            }
            if elements.len() == cap {
                return Ok(Enumeration {
                    elements,
                    complete_orbit: None,
                });
            }
            ids.insert(image.clone(), elements.len());
            elements.push(Element {
                image,
                parent: Some((i, j)),
            });
        }
        i += 1;
    }
    // A finite monoid of permutations contains each inverse. Verify
    // generator closure and replay every word edge before claiming order.
    let mut transversal = BTreeMap::new();
    let mut stabilizer = Vec::new();
    for (i, element) in elements.iter().enumerate() {
        b.charge(((generators.len() + 1) * degree) as u64)?;
        if let Some((parent, generator)) = element.parent {
            require(parent < i)?;
            let replay = compose(&elements[parent].image, &generators[generator]);
            require(replay == element.image)?;
        }
        for generator in generators {
            require(ids.contains_key(&compose(&element.image, generator)))?;
        }
        let point = element.image[base];
        transversal.entry(point).or_insert(i);
        if point == base {
            stabilizer.push(i);
        }
    }
    require(stabilizer.len() * transversal.len() == elements.len())?;
    let (points, representatives) = transversal.into_iter().unzip();
    Ok(Enumeration {
        elements,
        complete_orbit: Some(Orbit {
            points,
            stabilizer,
            representatives,
        }),
    })
}

#[test]
fn symmetric_group_and_truncated_frontier() {
    let ctx = EvaluationContext::default();
    let g = [vec![1, 0, 2], vec![0, 2, 1]];
    let result = enumerate(&ctx, 3, &g, 0, 6).unwrap();
    assert_eq!(result.elements.len(), 6);
    let orbit = result.complete_orbit.unwrap();
    assert_eq!(orbit.points, [0, 1, 2]);
    assert_eq!(orbit.stabilizer.len(), 2);
    let partial = enumerate(&ctx, 3, &g, 0, 5).unwrap();
    assert_eq!(partial.complete_orbit, None);
    assert_eq!(enumerate(&ctx, 3, &[], 0, 1).unwrap().elements.len(), 1);
    assert!(enumerate(&ctx, 2, &[vec![0, 0]], 1, 2).is_err());
}
