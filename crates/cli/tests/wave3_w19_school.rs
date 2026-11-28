use std::collections::{BTreeMap, BTreeSet};
use std::process::Command;

const CASES: &str = include_str!("../../../tests/independent_qa/wave3_w19_cases.tsv");
const PUBLIC: &str = include_str!("../../../tests/problem_corpus/school_breadth.tsv");

fn members(array: &str) -> BTreeSet<&str> {
    let body = array.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
    let mut result = BTreeSet::new();
    let mut depth = 0;
    let mut start = 0;
    for (i, c) in body.char_indices() {
        match c {
            '{' | '[' => depth += 1,
            '}' | ']' => depth -= 1,
            ',' if depth == 0 => {
                assert!(result.insert(&body[start..i]));
                start = i + 1;
            }
            _ => {}
        }
    }
    if !body.is_empty() {
        assert!(result.insert(&body[start..]));
    }
    assert_eq!(depth, 0);
    result
}

#[test]
fn wave3_independent_school_answers() {
    let public: BTreeSet<_> = PUBLIC
        .lines()
        .filter_map(|line| line.split('\t').nth(5))
        .collect();
    let mut commands = BTreeSet::new();
    let mut ids = BTreeSet::new();
    let mut counts = BTreeMap::new();
    let mut failures = Vec::new();
    for line in CASES.lines().skip(2) {
        let columns: Vec<_> = line.split('\t').collect();
        let [id, route, domain, status, mode, args, answer, evidence] = columns.as_slice() else {
            panic!("invalid fixture: {line}");
        };
        assert!(ids.insert(*id));
        assert!(commands.insert(*args));
        assert!(!public.contains(args), "{id} overlaps W18");
        let invoke = || {
            Command::new(env!("CARGO_BIN_EXE_mathematishia"))
                .args(args.split('¦'))
                .output()
                .expect("compiled CLI")
        };
        let first = invoke();
        let second = invoke();
        let stdout = String::from_utf8(first.stdout.clone()).unwrap();
        let stderr = String::from_utf8_lossy(&first.stderr);
        let deterministic = first.status == second.status
            && first.stdout == second.stdout
            && first.stderr == second.stderr;
        let correct = if *mode == "refused" {
            first.status.code() == Some(2)
                && stdout.is_empty()
                && stderr.starts_with("error: ")
                && (*evidence == "-" || stderr.contains(*evidence))
        } else if first.status.success() && stderr.is_empty() {
            let expected_status = format!("\"status\":\"{status}\"");
            let domain_key = format!("\"domain\":\"{domain}\"");
            let construction = format!("\"construction_domain\":\"{domain}\"");
            let parts = stdout
                .split_once("\"answer\":")
                .and_then(|(_, rest)| rest.split_once(",\"evidence\":"));
            stdout.contains("\"kind\":\"checked_school_result\"")
                && stdout.contains(&expected_status)
                && (*route == "trig_identity"
                    || stdout.contains(&domain_key)
                    || stdout.contains(&construction))
                && parts.is_some_and(|(actual, proof)| {
                    let answer_correct = match *mode {
                        "unordered" => {
                            actual.starts_with('[')
                                && actual.ends_with(']')
                                && members(actual) == members(answer)
                        }
                        "derivative" => {
                            actual.starts_with(&format!("{{\"expression\":{answer},"))
                                && actual.contains("\"kind\":\"nonzero\"")
                                && actual.contains("\"construction_domain\":\"R\"")
                        }
                        _ => actual == *answer,
                    };
                    answer_correct
                        && (*evidence == "-"
                            || evidence.split('¦').all(|fragment| proof.contains(fragment)))
                })
        } else {
            false
        };
        let outcome = if !deterministic || !correct {
            failures.push(format!(
                "{id} {args}: deterministic={deterministic}; expected {status} {answer}; stdout={stdout}; stderr={stderr}"
            ));
            "wrong"
        } else {
            match *status {
                "complete" | "conditional" | "no_solutions" => "solved",
                "partial" => "partial",
                "undefined" => "undefined",
                "refused" if *evidence != "-" => "resource_refused",
                "refused" | "unsupported" => "refused",
                _ => panic!("unrecognized status {status}"),
            }
        };
        *counts.entry(outcome).or_insert(0) += 1;
    }
    assert!(commands.len() >= 100);
    eprintln!("W19 Wave 3: {counts:?}; full verified teaching traces: 0 (not claimed)");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
