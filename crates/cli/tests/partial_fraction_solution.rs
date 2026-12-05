use std::process::Command;

#[test]
fn compiled_solution_projects_verified_simple_poles() {
    let output = Command::new(env!("CARGO_BIN_EXE_mathematishia"))
        .args(["solution", "integrate", "1/((x-1)*(x+1))", "x"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let result = String::from_utf8(output.stdout).unwrap();
    assert!(
        result.contains(r#""method":"calculus.integrate_real_partial_fractions""#),
        "{result}"
    );
    assert!(
        result.contains(r#""terms":[{"pole":{"numerator":"-1","denominator":"1"},"residue":{"numerator":"-1","denominator":"2"}},{"pole":{"numerator":"1","denominator":"1"},"residue":{"numerator":"1","denominator":"2"}}]"#),
        "{result}"
    );
}

#[test]
fn compiled_solution_projects_verified_double_pole() {
    let output = Command::new(env!("CARGO_BIN_EXE_mathematishia"))
        .args(["solution", "integrate", "1/(x-2)^2", "x"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let result = String::from_utf8(output.stdout).unwrap();
    assert!(
        result.contains(r#""method":"calculus.integrate_real_repeated_pole""#),
        "{result}"
    );
    assert!(
        result.contains(r#""pole":{"numerator":"2","denominator":"1"}"#),
        "{result}"
    );
    assert!(
        result.contains(r#""double_residue":{"numerator":"1","denominator":"1"}"#),
        "{result}"
    );
    assert!(
        result.contains(r#""coverage":"complete_trace""#),
        "{result}"
    );
    assert!(
        result.contains(r#""rule_id":"calculus.repeated_pole_decomposition""#),
        "{result}"
    );
    assert!(
        result.contains(r#""rule_id":"calculus.repeated_pole_primitive""#),
        "{result}"
    );
}
