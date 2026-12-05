use std::collections::{BTreeMap, BTreeSet};
use std::io::{Read, Write as _};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use mathema::ScalarDomain;
use mathema_frontend::{parse_bound_domain_expression, problem};
use mathematishia_cli::{CliErrorKind, run};
use mathematishia_kernel::{EvaluationContext, ProblemOperation, ProblemRequest, ProblemStatement};

const FIXTURES: &str = include_str!("../../../tests/problem_corpus/school_routed.tsv");
const OLD: &str = include_str!("../../../tests/problem_corpus/user_questions.tsv");
const BREADTH: &str = include_str!("../../../tests/problem_corpus/school_breadth.tsv");

fn rows(input: &str) -> impl Iterator<Item = Vec<&str>> {
    input
        .lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#') && !line.starts_with("id\t"))
        .map(|line| line.split('\t').collect())
}

// Split canonical wire objects/arrays only at their own level, not inside
// quoted strings or child nodes. Reject duplicate object fields.
fn members(input: &str) -> Option<Vec<&str>> {
    let input = input.trim();
    let close = match input.as_bytes().first()? {
        b'{' => b'}',
        b'[' => b']',
        _ => return None,
    };
    if *input.as_bytes().last()? != close {
        return None;
    }
    let inner = &input[1..input.len() - 1];
    if inner.is_empty() {
        return Some(Vec::new());
    }
    let mut stack = Vec::new();
    let mut quoted = false;
    let mut escaped = false;
    let mut start = 0;
    let mut result = Vec::new();
    for (i, b) in inner.bytes().enumerate() {
        if quoted {
            if escaped {
                escaped = false;
            } else if b == b'\\' {
                escaped = true;
            } else if b == b'"' {
                quoted = false;
            }
        } else {
            match b {
                b'"' => quoted = true,
                b'{' => stack.push(b'}'),
                b'[' => stack.push(b']'),
                b'}' | b']' if stack.pop() != Some(b) => return None,
                b',' if stack.is_empty() => {
                    result.push(inner[start..i].trim());
                    start = i + 1;
                }
                _ => {}
            }
        }
    }
    if quoted || !stack.is_empty() {
        return None;
    }
    result.push(inner[start..].trim());
    if result.iter().any(|part| part.is_empty()) {
        return None;
    }
    Some(result)
}

fn object(input: &str) -> Option<BTreeMap<&str, &str>> {
    if !input.starts_with('{') {
        return None;
    }
    let mut result = BTreeMap::new();
    for member in members(input)? {
        let (key, value) = member.split_once(':')?;
        let key = key.trim().strip_prefix('"')?.strip_suffix('"')?;
        let value = value.trim();
        if value.is_empty() || result.insert(key, value).is_some() {
            return None;
        }
    }
    Some(result)
}

fn field<'a>(input: &'a str, path: &str) -> Option<&'a str> {
    let mut value = input;
    for segment in path.split('/') {
        value = if value.starts_with('[') {
            members(value)?
                .get(segment.parse::<usize>().ok()?)
                .copied()?
        } else {
            *object(value)?.get(segment)?
        };
    }
    Some(value)
}

fn answer<'a>(input: &'a str, route: &str, status: &str) -> Option<&'a str> {
    if let Some(value) = field(input, "answer") {
        return Some(value);
    }
    if status == "\"no_solutions\"" {
        return field(input, "outcome/answer").is_none().then_some("[]");
    }
    if status == "\"all_admissible\"" {
        return field(input, "outcome/answer").is_none().then_some("null");
    }
    let value = field(input, "outcome/answer")?;
    let name = match route {
        "solve" => "roots",
        "inequality" => "intervals",
        "limit" => "value",
        "differentiate" | "integrate" => "expression",
        _ => return Some(value),
    };
    field(value, name)
}

fn projected_key(text: &str, key: &str) -> Option<String> {
    let context = EvaluationContext::default();
    let request = ProblemRequest {
        operation: ProblemOperation::Differentiate,
        statement: ProblemStatement::Expression(
            parse_bound_domain_expression(text, ScalarDomain::Real).ok()?,
        ),
        variables: vec![problem::variable(&context, "x").ok()?],
        domain: ScalarDomain::Real,
    };
    let json = request.to_json().ok()?;
    field(&json, key).map(str::to_owned)
}

fn equal_set(actual: &str, expected: &str) -> bool {
    if !actual.starts_with('[') || !expected.starts_with('[') {
        return false;
    }
    let Some(mut a) = members(actual) else {
        return false;
    };
    let Some(mut b) = members(expected) else {
        return false;
    };
    a.sort_unstable();
    b.sort_unstable();
    a == b
}

fn matches_key(actual: &str, expected: &str, route: &str, path: &str) -> bool {
    if let Some(expr) = expected.strip_prefix("@expr:") {
        let actual = field(actual, "expression").unwrap_or(actual);
        return expr.split('~').any(|form| {
            projected_key(form, "request/statement/source/expression")
                .is_some_and(|key| key == actual)
        });
    }
    if let Some(expr) = expected.strip_prefix("@conditions:") {
        return projected_key(expr, "request/statement/source/conditions")
            .is_some_and(|key| key == actual);
    }
    if expected.starts_with("@manual:") {
        return false;
    }
    if path == "answer" && route == "solve" && expected.starts_with('[') {
        return equal_set(actual, expected);
    }
    actual == expected
}

fn envelope(input: &str) -> Option<(&str, &str)> {
    let fields = object(input)?;
    if fields.get("schema_version") != Some(&"1") || !fields.contains_key("evidence") {
        return None;
    }
    let request = *fields.get("request")?;
    let evidence = *fields.get("evidence")?;
    if evidence != "null" && object(evidence).is_none() && !evidence.starts_with('[') {
        return None;
    }
    if fields.get("kind") == Some(&"\"checked_school_result\"") {
        let method = *fields.get("method")?;
        if !method.starts_with('"')
            || method.len() < 3
            || !fields.contains_key("answer")
            || !(request.starts_with('{') || request.starts_with('['))
        {
            return None;
        }
        Some((*fields.get("status")?, "school"))
    } else {
        let req = object(request)?;
        if !["operation", "statement", "variables", "domain"]
            .iter()
            .all(|name| req.contains_key(name))
            || !fields.get("restrictions")?.starts_with('[')
            || !fields.contains_key("result_domain")
        {
            return None;
        }
        Some((field(input, "outcome/status")?, "legacy_fallback"))
    }
}

struct Execution {
    code: i32,
    stdout: String,
    stderr: String,
    micros: u128,
}

fn execute(args: &[&str]) -> Result<Execution, String> {
    let start = Instant::now();
    let mut child = Command::new(env!("CARGO_BIN_EXE_mathematishia"))
        .args(args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|err| err.to_string())?;
    let mut stdout = child.stdout.take().ok_or("missing stdout")?;
    let mut stderr = child.stderr.take().ok_or("missing stderr")?;
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        stdout.read_to_end(&mut bytes).map(|_| bytes)
    });
    let errors = thread::spawn(move || {
        let mut bytes = Vec::new();
        stderr.read_to_end(&mut bytes).map(|_| bytes)
    });
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|err| err.to_string())? {
            break status;
        }
        if start.elapsed() >= Duration::from_secs(5) {
            let _ = child.kill();
            let _ = child.wait();
            let _ = reader.join();
            let _ = errors.join();
            return Err("process timeout".into());
        }
        thread::sleep(Duration::from_millis(1));
    };
    let stdout = reader
        .join()
        .map_err(|_| "stdout reader panicked")?
        .map_err(|err| err.to_string())?;
    let stderr = errors
        .join()
        .map_err(|_| "stderr reader panicked")?
        .map_err(|err| err.to_string())?;
    Ok(Execution {
        code: status.code().unwrap_or(-1),
        stdout: String::from_utf8(stdout).map_err(|err| err.to_string())?,
        stderr: String::from_utf8(stderr).map_err(|err| err.to_string())?,
        micros: start.elapsed().as_micros(),
    })
}

fn refusal(args: &[&str], out: &Execution) -> &'static str {
    if out.code != 2 || !out.stdout.is_empty() || !out.stderr.starts_with("error: ") {
        return "process_failure";
    }
    match run(args) {
        Err(error) => match error.kind() {
            CliErrorKind::InvalidInput => "input_refusal",
            CliErrorKind::Unsupported => "unsupported",
            CliErrorKind::Domain => "domain_refusal",
            CliErrorKind::Resource => "resource_refusal",
            CliErrorKind::Verification => "verification_failure",
        },
        Ok(_) => "adapter_mismatch",
    }
}

fn unevaluated_radical(actual: &str, expected: &str) -> bool {
    if field(expected, "kind") != Some("\"rational\"")
        || field(actual, "expression/kind") != Some("\"function\"")
        || field(actual, "expression/name") != Some("\"abs\"")
        || field(actual, "conditions") != Some("[]")
    {
        return false;
    }
    let Some(arg) = field(actual, "expression/argument") else {
        return false;
    };
    let (numerator, denominator) = match field(arg, "kind") {
        Some("\"integer\"") => (field(arg, "value"), Some("\"1\"")),
        Some("\"rational\"") => (
            field(arg, "value/numerator"),
            field(arg, "value/denominator"),
        ),
        _ => return false,
    };
    let Some(n) = numerator.and_then(|n| n.strip_prefix('"')?.strip_suffix('"')) else {
        return false;
    };
    let expected_n =
        field(expected, "value/numerator").and_then(|n| n.strip_prefix('"')?.strip_suffix('"'));
    Some(n.trim_start_matches('-')) == expected_n
        && denominator == field(expected, "value/denominator")
}

fn classify(args: &[&str], out: &Execution, status: &str, checks: &str) -> &'static str {
    if out.code != 0 {
        return refusal(args, out);
    }
    if !out.stderr.is_empty() {
        return "process_failure";
    }
    if status == "formula" {
        return if checks.strip_prefix("text=") == Some(out.stdout.trim()) {
            "formula_only_correct"
        } else {
            "wrong_answer"
        };
    }
    let wire = out.stdout.trim();
    let Some((actual_status, schema)) = envelope(wire) else {
        return "schema_failure";
    };
    match actual_status {
        "\"partial\"" => return "partial_unchecked",
        "\"unsupported\"" => return "unsupported",
        "\"resource_refusal\"" => return "resource_refusal",
        "\"undefined\"" if status == "undefined" => return "expected_undefined",
        "\"undefined\"" => return "domain_refusal",
        "\"complete\"" | "\"conditional\"" | "\"no_solutions\"" | "\"all_admissible\"" => {}
        _ => return "schema_failure",
    }
    if status == "refused" || status == "undefined" {
        return "invalid_accepted";
    }
    if actual_status.trim_matches('"') != status {
        return "wrong_status";
    }
    let route = args[1];
    let mut unevaluated = false;
    for check in checks.split('¦') {
        let (path, key) = check.split_once('=').expect("key path and value");
        if key.starts_with("@manual:") {
            return "unverified_answer";
        }
        let value = if path == "answer" {
            answer(wire, route, actual_status)
        } else {
            field(wire, path)
        };
        let Some(value) = value else {
            return "missing_key_field";
        };
        if !matches_key(value, key, route, path) {
            if route == "sqrt" && path == "answer" && unevaluated_radical(value, key) {
                unevaluated = true;
                continue;
            }
            return if key.starts_with("@expr:") {
                "expression_key_mismatch"
            } else {
                "wrong_answer_or_domain"
            };
        }
    }
    if unevaluated {
        return "partial_unevaluated";
    }
    // Native certificates are not independently replayed teaching traces.
    if schema == "school" && field(wire, "evidence") != Some("null") {
        "complete_with_native_evidence"
    } else {
        "complete_final_answer"
    }
}

fn legacy_result(id: &str, legacy: &BTreeMap<&str, Vec<&str>>) -> (&'static str, u128) {
    let row = legacy.get(id).expect("mapped frozen legacy id");
    let (mode, command, expected) = if id.starts_with("W18-") {
        (row[4], row[5], row[6])
    } else {
        (row[3], row[6], row[7])
    };
    let args: Vec<_> = command.split('¦').collect();
    let out = execute(&args).expect("legacy process");
    let classification = if out.code != 0 {
        refusal(&args, &out)
    } else if matches!(mode, "gap" | "unsupported" | "partial") {
        "partial_or_unsupported"
    } else if expected
        .split('¦')
        .all(|line| out.stdout.lines().any(|actual| actual == line))
        && (id.starts_with("W18-")
            || row[8] == "-"
            || row[8]
                .split('¦')
                .all(|line| out.stdout.lines().any(|actual| actual == line)))
    {
        "complete_legacy_answer"
    } else {
        "legacy_key_mismatch"
    };
    (classification, out.micros)
}

#[test]
fn routed_school_benchmark() {
    let legacy: BTreeMap<_, _> = rows(OLD).chain(rows(BREADTH)).map(|r| (r[0], r)).collect();
    let mut ids = BTreeSet::new();
    let mut commands = BTreeSet::new();
    let mut counts = BTreeMap::<(&str, &str, &str, &str), usize>::new();
    let mut timings = BTreeMap::<(&str, &str), Vec<u128>>::new();
    let mut new_valid = 0;
    let mut mapped = 0;
    let mut failures = Vec::new();
    let mut report = std::io::stdout().lock();
    for row in rows(FIXTURES) {
        let [id, family, kind, legacy_id, command, status, checks] =
            <[&str; 7]>::try_from(row).expect("seven fixture columns");
        assert!(ids.insert(id) && commands.insert(command), "duplicate {id}");
        if kind == "valid" && legacy_id == "-" {
            new_valid += 1;
        }
        let cohort = if legacy_id == "-" { "new" } else { "mapped" };
        if legacy_id != "-" {
            mapped += 1;
            let (result, micros) = legacy_result(legacy_id, &legacy);
            *counts.entry((family, kind, "legacy", result)).or_default() += 1;
            timings.entry((family, "legacy")).or_default().push(micros);
        }
        let args: Vec<_> = command.split('¦').collect();
        let result = match execute(&args) {
            Ok(out) => {
                timings
                    .entry((family, cohort))
                    .or_default()
                    .push(out.micros);
                let result = classify(&args, &out, status, checks);
                if matches!(
                    result,
                    "wrong_answer_or_domain"
                        | "wrong_answer"
                        | "partial_unevaluated"
                        | "wrong_status"
                        | "missing_key_field"
                        | "expression_key_mismatch"
                        | "unverified_answer"
                ) {
                    writeln!(
                        report,
                        "review\t{id}\t{family}\t{result}\t{checks}\t{}",
                        out.stdout.trim()
                    )
                    .unwrap();
                }
                result
            }
            Err(error) => {
                failures.push(format!("{id}: {error}"));
                "process_failure"
            }
        };
        if matches!(
            result,
            "process_failure"
                | "schema_failure"
                | "verification_failure"
                | "adapter_mismatch"
                | "invalid_accepted"
        ) {
            failures.push(format!("{id}: {result}"));
        }
        *counts.entry((family, kind, cohort, result)).or_default() += 1;
    }
    writeln!(
        report,
        "routed_school_total={} new_valid={new_valid} mapped={mapped} full_teaching_verified=0",
        ids.len()
    )
    .unwrap();
    writeln!(report, "family\tkind\tcohort\toutcome\tcount").unwrap();
    for ((family, kind, cohort, outcome), count) in counts {
        writeln!(report, "{family}\t{kind}\t{cohort}\t{outcome}\t{count}").unwrap();
    }
    writeln!(
        report,
        "family\tcohort\tprocesses\tmedian_us\tp95_us\tmax_us"
    )
    .unwrap();
    for ((family, cohort), mut samples) in timings {
        samples.sort_unstable();
        let n = samples.len();
        writeln!(
            report,
            "{family}\t{cohort}\t{n}\t{}\t{}\t{}",
            samples[n / 2],
            samples[(95 * n).div_ceil(100) - 1],
            samples[n - 1]
        )
        .unwrap();
    }
    drop(report);
    assert!(new_valid >= 200);
    assert!(mapped >= 10);
    assert!(
        failures.is_empty(),
        "execution/schema failures: {failures:#?}"
    );
}

#[test]
fn wire_comparator_rejects_forged_answers_and_missing_fields() {
    let result = r#"{"schema_version":1,"kind":"checked_school_result","status":"complete","method":"example","request":{},"answer":[1,2],"evidence":{"claimed":true}}"#;
    assert_eq!(envelope(result), Some(("\"complete\"", "school")));
    assert_eq!(answer(result, "solve", "\"complete\""), Some("[1,2]"));
    assert!(!equal_set("[1,2,3]", "[1,2]"));
    assert!(!equal_set("[1,1]", "[1,2]"));
    assert!(equal_set("[2,1]", "[1,2]"));
    assert!(object(r#"{"answer":1,"answer":2}"#).is_none());
    assert!(envelope(r#"{"schema_version":1,"verified":true}"#).is_none());
    assert!(!matches_key("[]", "[1]", "inequality", "answer"));
}

#[test]
fn unified_priority_exact_answers_and_teaching_records() {
    let ids = [
        "R046", "R047", "R049", "R050", "R080", "R081", "R090", "R095", "R165", "R168", "R182",
        "R183", "R184",
    ];
    let mut checked = 0;
    for row in rows(FIXTURES).filter(|row| ids.contains(&row[0])) {
        let [id, _, _, _, command, status, checks] = <[&str; 7]>::try_from(row).expect("fixture");
        let mut args: Vec<_> = command.split('¦').collect();
        args[0] = "solution";
        let out = execute(&args).expect("execute solution");
        assert_eq!(out.code, 0, "{id}: {}", out.stderr);
        let wire = out.stdout.trim();
        assert_eq!(field(wire, "schema_version"), Some("2"), "{id}");
        assert_eq!(
            field(wire, "outcome/status"),
            Some(format!("\"{status}\"").as_str()),
            "{id}"
        );
        for check in checks.split('¦') {
            let (path, expected) = check.split_once('=').unwrap();
            let actual = if path == "answer" {
                field(wire, "outcome/answer")
            } else {
                field(wire, path)
            };
            assert!(
                matches_key(actual.unwrap_or(""), expected, args[1], path),
                "{id}: {path}: {actual:?} != {expected}"
            );
        }
        assert_eq!(
            field(wire, "teaching/coverage"),
            Some("\"complete_trace\""),
            "{id}"
        );
        let steps = members(field(wire, "teaching/steps").unwrap()).unwrap();
        assert!(!steps.is_empty(), "{id}");
        for (i, step) in steps.iter().enumerate() {
            assert_eq!(field(step, "index"), Some(i.to_string().as_str()));
            let premise = if i == 0 {
                "[]".to_owned()
            } else {
                format!("[{}]", i - 1)
            };
            assert_eq!(field(step, "premises"), Some(premise.as_str()), "{id}");
            assert!(field(step, "evidence/kind").is_some());
        }
        let claim = match args[1] {
            "solve" => "claim/solutions",
            "inequality" => "claim/intervals",
            "differentiate" => "claim/after",
            _ => unreachable!(),
        };
        assert_eq!(
            field(steps.last().unwrap(), claim),
            field(wire, "outcome/answer"),
            "{id}: last claim"
        );
        checked += 1;
    }
    assert_eq!(checked, ids.len());
    println!("unified_priority_exact_answers_and_checked_teaching_records={checked}");
}

const SOLUTION_PUBLIC: &str = include_str!("../../../tests/problem_corpus/solution_v2_public.tsv");
const SOLUTION_ADVERSARIAL: &str =
    include_str!("../../../tests/independent_qa/solution_v2_adversarial.tsv");
const WAVE2_HELD_OUT: &str = include_str!("../../../tests/independent_qa/wave2_held_out.tsv");
const WAVE3_HELD_OUT: &str = include_str!("../../../tests/independent_qa/wave3_w19_cases.tsv");

fn solution_checks(wire: &str, expected_status: &str, coverage: &str, keys: &str) -> bool {
    if field(wire, "schema_version") != Some("2")
        || field(wire, "kind") != Some("\"checked_solution\"")
        || field(wire, "outcome/status") != Some(format!("\"{expected_status}\"").as_str())
        || field(wire, "teaching/coverage") != Some(format!("\"{coverage}\"").as_str())
    {
        return false;
    }
    let Some(steps) = field(wire, "teaching/steps").and_then(members) else {
        return false;
    };
    if matches!(coverage, "complete_trace" | "partial_trace") == steps.is_empty() {
        return false;
    }
    if coverage == "complete_trace" {
        let claim = match field(wire, "operation") {
            Some("\"equation.source_bound\"") => "claim/solutions",
            Some("\"inequality.rational\"") => "claim/intervals",
            Some("\"calculus.differentiate\"") => "claim/after",
            _ => return false,
        };
        if field(steps.last().unwrap(), claim) != field(wire, "outcome/answer") {
            return false;
        }
    }
    let unordered_answer = matches!(
        field(wire, "operation"),
        Some("\"equation.source_bound\"" | "\"trig.periodic_equation\"")
    );
    keys.split('¦').all(|check| {
        let (path, expected) = check.split_once('=').expect("key path and value");
        let actual_path = if path == "answer" {
            "outcome/answer"
        } else {
            path
        };
        field(wire, actual_path).is_some_and(|actual| {
            matches_key(
                actual,
                expected,
                if unordered_answer { "solve" } else { "" },
                path,
            )
        })
    })
}

fn solution_identity(command: &str) -> Vec<&str> {
    let mut args = command.split('¦').peekable();
    if args
        .peek()
        .is_some_and(|arg| matches!(*arg, "solution" | "school"))
    {
        args.next();
    }
    args.filter(|arg| *arg != "--json").collect()
}

#[test]
fn compiled_solution_v2_independent_benchmark() {
    let previous = rows(FIXTURES)
        .map(|row| solution_identity(row[4]))
        .chain(rows(BREADTH).map(|row| solution_identity(row[5])))
        .chain(rows(OLD).map(|row| solution_identity(row[6])))
        .chain(rows(WAVE2_HELD_OUT).map(|row| solution_identity(row[3])))
        .chain(rows(WAVE3_HELD_OUT).map(|row| solution_identity(row[5])))
        .collect::<BTreeSet<_>>();
    let mut ids = BTreeSet::new();
    let mut commands = BTreeSet::new();
    let mut counts = BTreeMap::<(&str, &str, &str, &str, &str), usize>::new();
    let mut timings = BTreeMap::<(&str, &str), Vec<u128>>::new();
    let mut failures = Vec::new();
    for (cohort, cases) in [
        ("public", SOLUTION_PUBLIC),
        ("adversarial", SOLUTION_ADVERSARIAL),
    ] {
        for row in rows(cases) {
            let [id, topic, kind, command, status, coverage, keys] =
                <[&str; 7]>::try_from(row).expect("seven v2 fixture columns");
            assert!(ids.insert(id), "duplicate case ID {id}");
            let identity = solution_identity(command);
            assert!(
                !previous.contains(&identity),
                "{id} overlaps a previous corpus"
            );
            assert!(commands.insert(identity), "{id} overlaps another v2 case");
            let args: Vec<_> = command.split('¦').collect();
            let first = execute(&args).unwrap_or_else(|error| panic!("{id}: {error}"));
            let second = execute(&args).unwrap_or_else(|error| panic!("{id}: {error}"));
            timings
                .entry((cohort, topic))
                .or_default()
                .push(first.micros);
            let deterministic = first.code == second.code
                && first.stdout == second.stdout
                && first.stderr == second.stderr;
            let accepted = if status == "input_refusal" {
                kind == "invalid" && refusal(&args, &first) == status
            } else {
                first.code == 0
                    && first.stderr.is_empty()
                    && solution_checks(first.stdout.trim(), status, coverage, keys)
            };
            let (outcome, observed_coverage) = if !deterministic || !accepted {
                failures.push(format!(
                    "{id} ({command}): expected {status} {coverage} {keys}; deterministic={deterministic}, exit={}, stdout={}, stderr={}",
                    first.code, first.stdout, first.stderr
                ));
                ("wrong", "-")
            } else {
                (status, coverage)
            };
            *counts
                .entry((cohort, topic, kind, outcome, observed_coverage))
                .or_default() += 1;
        }
    }
    assert_eq!(ids.len(), 203, "every fixture must run");
    assert_eq!(
        rows(SOLUTION_PUBLIC)
            .filter(|row| row[2] == "valid")
            .count(),
        150
    );
    assert_eq!(
        rows(SOLUTION_ADVERSARIAL)
            .filter(|row| row[2] == "valid")
            .count(),
        50
    );
    let mut report = std::io::stdout().lock();
    writeln!(
        report,
        "cohort\ttopic\tdenominator_kind\toutcome\tteaching_coverage\tcount"
    )
    .unwrap();
    for ((cohort, topic, kind, outcome, coverage), count) in counts {
        writeln!(
            report,
            "{cohort}\t{topic}\t{kind}\t{outcome}\t{coverage}\t{count}"
        )
        .unwrap();
    }
    writeln!(report, "cohort\ttopic\tprocesses\tp50_us\tp95_us").unwrap();
    for ((cohort, topic), mut samples) in timings {
        samples.sort_unstable();
        let count = samples.len();
        let p50 = samples[count.div_ceil(2) - 1];
        let p95 = samples[(95 * count).div_ceil(100) - 1];
        writeln!(report, "{cohort}\t{topic}\t{count}\t{p50}\t{p95}").unwrap();
    }
    drop(report);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
