use mathema::{Integer, Rational, ScalarDomain};
use mathematishia_kernel::{
    ExactQuadraticRoot, PiMultiple, QuadraticBranch, RationalPolynomial, SpecialAngleCertificate,
    SpecialAngleOutcome, TrigError, TrigFunction, TrigLimits, evaluate_special_angle,
    verify_special_angle,
};

fn q(numerator: i64, denominator: i64) -> Rational {
    Rational::new(Integer::from(numerator), Integer::from(denominator)).unwrap()
}

fn angle(numerator: i64, denominator: i64) -> PiMultiple {
    PiMultiple::new(q(numerator, denominator))
}

fn root(linear: i64, branch: QuadraticBranch) -> ExactQuadraticRoot {
    ExactQuadraticRoot::Algebraic {
        minimal_polynomial: RationalPolynomial::new(vec![q(1, 1), q(linear, 1), q(1, 1)]),
        branch,
    }
}

#[test]
fn tangent_twelfths_have_exact_quadratic_values_at_translated_phases() {
    use QuadraticBranch::{LowerReal, UpperReal};

    // tan(15 degrees) = 2 - sqrt(3), tan(75 degrees) = 2 + sqrt(3).
    // Oddness and periodicity give the negative-angle and translated cases.
    for (tick, linear, branch) in [
        (1, -4, LowerReal),
        (5, -4, UpperReal),
        (-5, 4, LowerReal),
        (-1, 4, UpperReal),
    ] {
        for period in [-101, -1, 0, 1, 101] {
            let source = angle(tick + 12 * period, 12);
            let proof = evaluate_special_angle(
                &source,
                TrigFunction::Tan,
                ScalarDomain::Real,
                TrigLimits::default(),
            )
            .unwrap();
            assert_eq!(proof.angle, source);
            assert_eq!(
                proof.outcome,
                SpecialAngleOutcome::Exact(root(linear, branch))
            );
            assert!(
                verify_special_angle(
                    &source,
                    TrigFunction::Tan,
                    ScalarDomain::Real,
                    &proof,
                    TrigLimits::default(),
                )
                .unwrap()
            );
        }
    }
}

#[test]
fn tangent_twelfths_reject_wrong_polynomial_branch_source_and_large_evidence() {
    use QuadraticBranch::{LowerReal, UpperReal};

    let source = angle(1, 12);
    let limits = TrigLimits::default();
    let proof =
        evaluate_special_angle(&source, TrigFunction::Tan, ScalarDomain::Real, limits).unwrap();
    let verify = |source: &PiMultiple, proof: &SpecialAngleCertificate| {
        verify_special_angle(source, TrigFunction::Tan, ScalarDomain::Real, proof, limits)
    };
    assert!(!verify(&angle(13, 12), &proof).unwrap());
    for outcome in [
        SpecialAngleOutcome::Exact(root(-4, UpperReal)),
        SpecialAngleOutcome::Exact(root(4, LowerReal)),
        SpecialAngleOutcome::Exact(ExactQuadraticRoot::Rational(q(-1, 1))),
        SpecialAngleOutcome::UndefinedTangentPole,
    ] {
        let mut forged = proof.clone();
        forged.outcome = outcome;
        assert!(!verify(&source, &forged).unwrap());
    }
    let mut forged = proof;
    forged.outcome = SpecialAngleOutcome::Exact(root(1_000_000, LowerReal));
    assert_eq!(verify(&source, &forged), Err(TrigError::ScalarLimit));
}

#[test]
fn affine_tangent_twelfths_are_complete_and_keep_pole_exclusions() {
    use QuadraticBranch::{LowerReal, UpperReal};

    let limits = TrigLimits::default();
    for (linear, branch, expected_offset) in [
        (-4, LowerReal, angle(1, 8)),
        (-4, UpperReal, angle(-3, 8)),
        (4, LowerReal, angle(7, 8)),
        (4, UpperReal, angle(3, 8)),
    ] {
        let equation = TrigFunction::Tan.periodic_equation(
            q(-2, 3),
            angle(1, 6),
            root(linear, branch),
            ScalarDomain::Real,
        );
        let proof = equation.solve(limits).unwrap();
        assert!(equation.verify(&proof, limits).unwrap());
        assert_eq!(proof.argument_period, Some(angle(1, 1)));
        assert_eq!(proof.families.len(), 1);
        assert_eq!(proof.families[0].offset, expected_offset);
        assert_eq!(proof.families[0].period, angle(3, 2));
        let poles = proof.excluded_poles.as_ref().unwrap();
        assert_eq!(poles.offset, angle(-1, 2));
        assert_eq!(poles.period, angle(3, 2));

        let mut forged = proof.clone();
        forged.families[0].period = angle(3, 1);
        assert!(!equation.verify(&forged, limits).unwrap());
        forged = proof;
        forged.excluded_poles = None;
        assert!(!equation.verify(&forged, limits).unwrap());
    }
}

#[test]
fn quartic_values_other_angles_and_general_tangent_targets_still_refuse() {
    let limits = TrigLimits::default();
    for (function, source) in [
        (TrigFunction::Sin, angle(1, 12)),
        (TrigFunction::Cos, angle(5, 12)),
        (TrigFunction::Tan, angle(1, 8)),
    ] {
        assert_eq!(
            evaluate_special_angle(&source, function, ScalarDomain::Real, limits),
            Err(TrigError::UnsupportedAngle)
        );
    }
    let equation = TrigFunction::Tan.periodic_equation(
        q(1, 1),
        angle(0, 1),
        ExactQuadraticRoot::Rational(q(2, 1)),
        ScalarDomain::Real,
    );
    assert_eq!(equation.solve(limits), Err(TrigError::UnsupportedEquation));
}
