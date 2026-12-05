use mathema::{Integer, Rational};
use mathematishia_kernel::{
    EvaluationContext, EvaluationError, ExactVector, ResourceLimitKind, ResourceLimits, VectorError,
};

fn q(numerator: i64, denominator: i64) -> Rational {
    Rational::new(Integer::from(numerator), Integer::from(denominator)).unwrap()
}

fn vector(coordinates: &[(i64, i64)]) -> ExactVector {
    ExactVector::new(
        &EvaluationContext::default(),
        coordinates
            .iter()
            .map(|&(numerator, denominator)| q(numerator, denominator))
            .collect(),
    )
    .unwrap()
}

#[test]
fn dot_and_squared_norm_match_independent_exact_keys() {
    let ctx = EvaluationContext::default();
    let left = vector(&[(1, 2), (-2, 3), (3, 1)]);
    let right = vector(&[(4, 1), (3, 2), (-1, 6)]);

    // Dot is 2 - 1 - 1/2. Squared norm is 1/4 + 4/9 + 9.
    assert_eq!(left.dot(&right, &ctx).unwrap(), q(1, 2));
    assert_eq!(right.dot(&left, &ctx).unwrap(), q(1, 2));
    assert_eq!(left.squared_norm(&ctx).unwrap(), q(349, 36));
    assert!(left.verify_dot(&right, &q(1, 2), &ctx).unwrap());
    assert!(!left.verify_dot(&right, &q(-1, 2), &ctx).unwrap());
    assert!(!left.verify_dot(&right, &q(1, 1), &ctx).unwrap());
}

#[test]
fn orthogonality_includes_the_zero_vector() {
    let ctx = EvaluationContext::default();
    let left = vector(&[(3, 1), (4, 1)]);
    let perpendicular = vector(&[(-4, 1), (3, 1)]);
    let zero = vector(&[(0, 1), (0, 1)]);

    assert!(left.is_orthogonal_to(&perpendicular, &ctx).unwrap());
    assert!(left.is_orthogonal_to(&zero, &ctx).unwrap());
    assert!(!left.is_orthogonal_to(&left, &ctx).unwrap());
    assert_eq!(zero.squared_norm(&ctx).unwrap(), q(0, 1));
}

#[test]
fn dimensions_are_checked_by_construction_and_operation() {
    let ctx = EvaluationContext::default();
    assert_eq!(ExactVector::new(&ctx, vec![]), Err(VectorError::Empty));
    assert_eq!(
        ExactVector::new(&ctx, vec![q(1, 1); 17]),
        Err(VectorError::DimensionLimit)
    );
    let boundary = ExactVector::new(&ctx, vec![q(1, 1); 16]).unwrap();
    assert_eq!(boundary.squared_norm(&ctx).unwrap(), q(16, 1));

    let scalar = vector(&[(1, 1)]);
    assert_eq!(scalar.squared_norm(&ctx).unwrap(), q(1, 1));
    assert_eq!(
        scalar.dot(&boundary, &ctx),
        Err(VectorError::DimensionMismatch)
    );
    assert_eq!(
        scalar.verify_dot(&boundary, &q(0, 1), &ctx),
        Err(VectorError::DimensionMismatch)
    );
}

#[test]
fn coordinate_product_and_work_limits_are_enforced() {
    let tight_scalars = EvaluationContext::new(ResourceLimits {
        max_scalar_bits: 3,
        ..ResourceLimits::default()
    });
    let scalar_error =
        VectorError::Evaluation(EvaluationError::Limit(ResourceLimitKind::ScalarBits));
    let large = vector(&[(8, 1)]);
    let zero = vector(&[(0, 1)]);
    let four = vector(&[(4, 1)]);
    let two = vector(&[(2, 1)]);

    assert_eq!(large.dot(&zero, &tight_scalars), Err(scalar_error));
    assert_eq!(four.dot(&two, &tight_scalars), Err(scalar_error));
    assert_eq!(
        zero.verify_dot(&zero, &q(8, 1), &tight_scalars),
        Err(scalar_error)
    );

    let tight_work = EvaluationContext::new(ResourceLimits {
        max_work_units: 1,
        ..ResourceLimits::default()
    });
    let work_error = VectorError::Evaluation(EvaluationError::Limit(ResourceLimitKind::WorkUnits));
    assert_eq!(four.dot(&two, &tight_work), Err(work_error));
    assert_eq!(
        four.verify_dot(&two, &q(8, 1), &tight_work),
        Err(work_error)
    );

    let tight_intermediates = EvaluationContext::new(ResourceLimits {
        max_intermediate_scalar_bits: 4,
        ..ResourceLimits::default()
    });
    let intermediate_error = VectorError::Evaluation(EvaluationError::Limit(
        ResourceLimitKind::IntermediateScalarBits,
    ));
    assert_eq!(
        four.dot(&two, &tight_intermediates),
        Err(intermediate_error)
    );
    let three = vector(&[(3, 1)]);
    let nine = three.dot(&three, &tight_intermediates).unwrap();
    assert_eq!(nine, q(9, 1));
    assert_eq!(
        three.verify_dot(&three, &nine, &tight_intermediates),
        Err(intermediate_error)
    );
}

#[test]
fn rational_coordinate_geometry_and_oriented_cross_products() {
    let ctx = EvaluationContext::default();
    let a = vector(&[(1, 1), (2, 1), (3, 1)]);
    let b = vector(&[(4, 1), (-1, 1), (2, 1)]);
    assert_eq!(a.dot(&b, &ctx).unwrap(), q(8, 1));
    // (-3, 3, 1) has squared length 19.
    assert_eq!(a.squared_distance(&b, &ctx).unwrap(), q(19, 1));
    assert!(a.verify_squared_distance(&b, &q(19, 1), &ctx).unwrap());
    assert!(!a.verify_squared_distance(&b, &q(18, 1), &ctx).unwrap());
    assert_eq!(a.squared_distance(&a, &ctx).unwrap(), q(0, 1));

    let cross = vector(&[(7, 1), (10, 1), (-9, 1)]);
    assert_eq!(a.cross(&b, &ctx).unwrap(), cross);
    assert!(a.verify_cross(&b, &cross, &ctx).unwrap());
    assert!(
        !a.verify_cross(&b, &vector(&[(0, 1), (0, 1), (0, 1)]), &ctx)
            .unwrap()
    );
    let ex = vector(&[(1, 1), (0, 1), (0, 1)]);
    let ey = vector(&[(0, 1), (1, 1), (0, 1)]);
    assert_eq!(
        ex.cross(&ey, &ctx).unwrap(),
        vector(&[(0, 1), (0, 1), (1, 1)])
    );
    assert_eq!(
        ey.cross(&ex, &ctx).unwrap(),
        vector(&[(0, 1), (0, 1), (-1, 1)])
    );
    assert_eq!(
        a.cross(&a, &ctx).unwrap(),
        vector(&[(0, 1), (0, 1), (0, 1)])
    );
}

#[test]
fn projection_and_parallel_directions_have_explicit_degenerate_cases() {
    let ctx = EvaluationContext::default();
    let point = vector(&[(3, 1), (1, 1)]);
    let direction = vector(&[(2, 1), (1, 1)]);
    // (point·direction)/(direction·direction)=7/5.
    let projection = vector(&[(14, 5), (7, 5)]);
    assert_eq!(
        point.projection_onto(&direction, &ctx).unwrap(),
        Some(projection.clone())
    );
    assert!(
        point
            .verify_projection(&direction, &projection, &ctx)
            .unwrap()
    );
    assert!(
        !point
            .verify_projection(&direction, &direction, &ctx)
            .unwrap()
    );
    assert!(!point.verify_projection(&direction, &point, &ctx).unwrap());
    let zero = vector(&[(0, 1), (0, 1)]);
    assert_eq!(point.projection_onto(&zero, &ctx).unwrap(), None);
    assert!(!point.verify_projection(&zero, &zero, &ctx).unwrap());
    assert_eq!(
        zero.projection_onto(&direction, &ctx).unwrap(),
        Some(zero.clone())
    );
    assert_eq!(
        direction
            .parallel_directions(&vector(&[(-4, 1), (-2, 1)]), &ctx)
            .unwrap(),
        Some(true)
    );
    assert_eq!(
        direction.parallel_directions(&point, &ctx).unwrap(),
        Some(false)
    );
    assert_eq!(direction.parallel_directions(&zero, &ctx).unwrap(), None);
    assert_eq!(
        direction.cross(&point, &ctx),
        Err(VectorError::DimensionMismatch)
    );

    let short = vector(&[(1, 1)]);
    assert_eq!(
        point.squared_distance(&short, &ctx),
        Err(VectorError::DimensionMismatch)
    );
    assert_eq!(
        point.projection_onto(&short, &ctx),
        Err(VectorError::DimensionMismatch)
    );
    let tight = EvaluationContext::new(ResourceLimits {
        max_work_units: 0,
        ..ResourceLimits::default()
    });
    let err = VectorError::Evaluation(EvaluationError::Limit(ResourceLimitKind::WorkUnits));
    assert_eq!(point.squared_distance(&direction, &tight), Err(err));
    assert_eq!(point.projection_onto(&direction, &tight), Err(err));
}

#[test]
fn geometry_rejects_forged_orientation_and_enforces_scalar_limits() {
    let ctx = EvaluationContext::default();
    let a = vector(&[(1, 1), (2, 1), (3, 1)]);
    let b = vector(&[(4, 1), (-1, 1), (2, 1)]);
    let reversed = vector(&[(-7, 1), (-10, 1), (9, 1)]);
    assert!(!a.verify_cross(&b, &reversed, &ctx).unwrap());

    let tight = EvaluationContext::new(ResourceLimits {
        max_scalar_bits: 3,
        ..ResourceLimits::default()
    });
    let four = vector(&[(4, 1), (4, 1), (0, 1)]);
    let two = vector(&[(2, 1), (2, 1), (0, 1)]);
    let zero = vector(&[(0, 1), (0, 1), (0, 1)]);
    let err = VectorError::Evaluation(EvaluationError::Limit(ResourceLimitKind::ScalarBits));
    // Equal oversized products must not escape the scalar bound by canceling.
    assert_eq!(four.cross(&two, &tight), Err(err));
    assert_eq!(four.verify_cross(&two, &zero, &tight), Err(err));
    assert_eq!(four.parallel_directions(&two, &tight), Err(err));

    let tight_work = EvaluationContext::new(ResourceLimits {
        max_work_units: 0,
        ..ResourceLimits::default()
    });
    let err = VectorError::Evaluation(EvaluationError::Limit(ResourceLimitKind::WorkUnits));
    assert_eq!(a.cross(&b, &tight_work), Err(err));
    assert_eq!(a.verify_cross(&b, &zero, &tight_work), Err(err));
    assert_eq!(
        a.verify_squared_distance(&b, &q(19, 1), &tight_work),
        Err(err)
    );
    assert_eq!(a.verify_projection(&b, &zero, &tight_work), Err(err));
    assert_eq!(a.parallel_directions(&b, &tight_work), Err(err));
}
