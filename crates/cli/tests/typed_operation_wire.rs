use std::io::Write as _;
use std::process::{Command, Stdio};

#[test]
fn shared_operation_fixtures_match_native_and_cli() {
    let inputs = include_str!("../../../tests/problem_corpus/operation_v1.jsonl");
    let expected = include_str!("../../../tests/problem_corpus/operation_v1_expected.jsonl");
    assert_eq!(inputs.lines().count(), expected.lines().count());
    for (i, (input, expected)) in inputs.lines().zip(expected.lines()).enumerate() {
        assert_eq!(
            mathematishia_cli::operation_json(input.as_bytes()),
            expected,
            "native case {i}"
        );
        let mut child = Command::new(env!("CARGO_BIN_EXE_mathematishia"))
            .args(["operation", "--json"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(input.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "CLI case {i}");
        assert_eq!(
            String::from_utf8(output.stdout).unwrap().trim_end(),
            expected,
            "CLI case {i}"
        );
    }
}
