use std::process::Command;

#[test]
fn compiled_school_periodic_checks_a_twelfth_turn_tangent() {
    let output = Command::new(env!("CARGO_BIN_EXE_mathematishia"))
        .args([
            "school",
            "periodic",
            "tan",
            "-2/3",
            "1/6",
            "tan(pi/12)",
            "x",
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    let result = String::from_utf8(output.stdout).unwrap();
    assert!(result.contains(r#""status":"complete""#), "{result}");
    assert!(
        result.contains(r#""offset_pi":{"numerator":"1","denominator":"8"}"#),
        "{result}"
    );
    assert!(
        result.contains(r#""period_pi":{"numerator":"3","denominator":"2"}"#),
        "{result}"
    );
}
