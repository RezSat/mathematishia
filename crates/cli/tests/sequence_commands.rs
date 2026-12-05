use std::process::Command;

use mathematishia_cli::{CliErrorKind, run};

#[test]
fn compiled_sequence_command_returns_exact_versioned_results() {
    let output = Command::new(env!("CARGO_BIN_EXE_mathematishia"))
        .args(["sequence", "geometric", "8", "-1/2", "5"])
        .output()
        .unwrap();
    assert!(output.status.success(), "{:?}", output.stderr);
    assert_eq!(
        String::from_utf8(output.stdout).unwrap().trim(),
        r#"{"schema_version":1,"kind":"geometric","terms":5,"last_term":"1/2","sum":"11/2"}"#
    );

    assert_eq!(
        run(&["sequence", "difference", "3", "10", "21"]).unwrap(),
        r#"{"schema_version":1,"kind":"difference","status":"unique","value":"2"}"#
    );
    assert_eq!(
        run(&["sequence", "ratio", "0", "1"]).unwrap(),
        r#"{"schema_version":1,"kind":"ratio","status":"no_solution","value":null}"#
    );
    assert_eq!(
        run(&["sequence", "arithmetic", "3", "2", "0", "--json"]).unwrap(),
        r#"{"schema_version":1,"kind":"arithmetic","terms":0,"last_term":null,"sum":"0"}"#
    );
}

#[test]
fn sequence_command_distinguishes_invalid_and_unsupported_inputs() {
    for count in ["-1", "1/2", "++2"] {
        assert_eq!(
            run(&["sequence", "arithmetic", "3", "2", count])
                .unwrap_err()
                .kind(),
            CliErrorKind::InvalidInput
        );
    }
    assert_eq!(
        run(&["sequence", "geometric", "3", "2", "129"])
            .unwrap_err()
            .kind(),
        CliErrorKind::Unsupported
    );
}
