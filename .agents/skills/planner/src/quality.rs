use std::fmt::{self, Display, Formatter};

use serde_json::Value;

#[derive(Debug)]
pub(crate) struct Review {
    pub(crate) score: i32,
    contract: Section,
    tests: Section,
    adversarial: Section,
}

#[derive(Debug)]
struct Section {
    score: i32,
    grade: &'static str,
    issue_heading: &'static str,
    issue_marker: &'static str,
    issues: Vec<String>,
    recommendation_heading: &'static str,
    recommendation_marker: &'static str,
    recommendations: Vec<String>,
}

impl Display for Review {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        writeln!(formatter, "┌─ Contract Review (Design by Contract) ────┐")?;
        render_section(formatter, &self.contract)?;
        writeln!(formatter, "└────────────────────────────────────────────┘")?;
        writeln!(formatter)?;
        writeln!(formatter, "┌─ Test Design Review (Martin Fowler) ──────┐")?;
        render_section(formatter, &self.tests)?;
        writeln!(formatter, "└────────────────────────────────────────────┘")?;
        writeln!(formatter)?;
        writeln!(formatter, "┌─ Adversarial Review (Red Queen) ───────────┐")?;
        render_section(formatter, &self.adversarial)?;
        writeln!(formatter, "└────────────────────────────────────────────┘")?;
        writeln!(formatter)?;
        write!(formatter, "OVERALL QUALITY SCORE: {}/100", self.score)
    }
}

fn render_section(formatter: &mut Formatter<'_>, section: &Section) -> fmt::Result {
    writeln!(
        formatter,
        "│ Score: {}/100 (Grade: {})",
        section.score, section.grade
    )?;
    render_items(
        formatter,
        section.issue_heading,
        section.issue_marker,
        &section.issues,
    )?;
    render_items(
        formatter,
        section.recommendation_heading,
        section.recommendation_marker,
        &section.recommendations,
    )
}

fn render_items(
    formatter: &mut Formatter<'_>,
    heading: &str,
    marker: &str,
    items: &[String],
) -> fmt::Result {
    if items.is_empty() {
        return Ok(());
    }
    writeln!(formatter, "│                                            │")?;
    writeln!(formatter, "│ {heading}:")?;
    items
        .iter()
        .try_for_each(|item| writeln!(formatter, "│   {marker} {item}"))
}

pub(crate) fn review(task: &Value) -> Review {
    let contract = review_contracts(task);
    let tests = review_test_design(task);
    let adversarial = review_adversarial(task);
    let score = rounded_average(contract.score, tests.score, adversarial.score);
    Review {
        score,
        contract,
        tests,
        adversarial,
    }
}

fn rounded_average(first: i32, second: i32, third: i32) -> i32 {
    let sum = first.saturating_add(second).saturating_add(third);
    let floor = sum.div_euclid(3);
    if sum.rem_euclid(3) == 2 {
        floor.saturating_add(1)
    } else {
        floor
    }
}

fn section(
    score: i32,
    issue_heading: &'static str,
    issue_marker: &'static str,
    recommendation_heading: &'static str,
    recommendation_marker: &'static str,
    issues: Vec<String>,
    recommendations: Vec<String>,
) -> Section {
    Section {
        score,
        grade: grade(score),
        issue_heading,
        issue_marker,
        issues,
        recommendation_heading,
        recommendation_marker,
        recommendations,
    }
}

fn grade(score: i32) -> &'static str {
    match score {
        90.. => "A",
        80..=89 => "B",
        70..=79 => "C",
        60..=69 => "D",
        _ => "F",
    }
}

struct Findings {
    score: i32,
    issues: Vec<String>,
    recommendations: Vec<String>,
}

impl Findings {
    fn new() -> Self {
        Self {
            score: 100,
            issues: Vec::new(),
            recommendations: Vec::new(),
        }
    }
    fn deduct(&mut self, penalty: i32) {
        self.score = self.score.saturating_sub(penalty);
    }
}

fn review_contracts(task: &Value) -> Section {
    let mut findings = Findings::new();
    let Some(contracts) = field(task, "contracts") else {
        return section(
            0,
            "Issues",
            "•",
            "Recommendations",
            "→",
            vec!["No contracts defined - violates Design by Contract principle".into()],
            vec!["Define contracts: preconditions (what must be true before), postconditions (what must be true after), invariants (always true)".into()],
        );
    };

    review_contract_list(
        contracts,
        ContractRule {
            key: "preconditions",
            missing_penalty: 30,
            missing_issue: "Missing preconditions - what must be true before this runs?",
            missing_recommendation: "Define preconditions: required inputs, system state, environment assumptions",
            vague_words: &["valid", "correct"],
            vague_label: "Vague precondition",
            vague_recommendation: "Be specific: 'File exists at ~/.config/app.toml' not 'Config is valid'",
        },
        &mut findings,
    );
    review_contract_list(
        contracts,
        ContractRule {
            key: "postconditions",
            missing_penalty: 30,
            missing_issue: "Missing postconditions - what is guaranteed after execution?",
            missing_recommendation: "Define postconditions: state changes, return guarantees, side effects",
            vague_words: &["success", "works"],
            vague_label: "Vague postcondition",
            vague_recommendation: "Be measurable: 'Exit code is 0 and token exists in keyring' not 'Operation succeeds'",
        },
        &mut findings,
    );
    review_invariants(contracts, &mut findings);
    review_contract_tests(task, &mut findings);
    review_precondition_failure_tests(task, &mut findings);
    section(
        findings.score,
        "Issues",
        "•",
        "Recommendations",
        "→",
        findings.issues,
        findings.recommendations,
    )
}

#[derive(Clone, Copy)]
struct ContractRule {
    key: &'static str,
    missing_penalty: i32,
    missing_issue: &'static str,
    missing_recommendation: &'static str,
    vague_words: &'static [&'static str],
    vague_label: &'static str,
    vague_recommendation: &'static str,
}

fn review_contract_list(contracts: &Value, rule: ContractRule, findings: &mut Findings) {
    let ContractRule {
        key,
        missing_penalty,
        missing_issue,
        missing_recommendation,
        vague_words,
        vague_label,
        vague_recommendation,
    } = rule;
    let Some(values) = field(contracts, key).and_then(Value::as_array) else {
        findings.deduct(missing_penalty);
        findings.issues.push(missing_issue.to_owned());
        findings
            .recommendations
            .push(missing_recommendation.to_owned());
        return;
    };
    if values.is_empty() {
        findings.deduct(missing_penalty);
        findings.issues.push(missing_issue.to_owned());
        findings
            .recommendations
            .push(missing_recommendation.to_owned());
        return;
    }
    values
        .iter()
        .filter(|value| contains_any(value, vague_words))
        .for_each(|value| {
            findings.deduct(5);
            findings
                .issues
                .push(format!("{vague_label}: '{}'", value_text(value)));
            findings
                .recommendations
                .push(vague_recommendation.to_owned());
        });
}

fn review_invariants(contracts: &Value, findings: &mut Findings) {
    let Some(invariants) = field(contracts, "invariants").and_then(Value::as_array) else {
        findings.deduct(30);
        findings
            .issues
            .push("Missing invariants - what must always be true?".into());
        findings.recommendations.push(
            "Define invariants: security properties, data integrity, consistency guarantees".into(),
        );
        return;
    };
    if invariants.is_empty() {
        findings.deduct(30);
        findings
            .issues
            .push("Missing invariants - what must always be true?".into());
        findings.recommendations.push(
            "Define invariants: security properties, data integrity, consistency guarantees".into(),
        );
    } else if invariants.len() < 2 {
        findings.deduct(10);
        findings
            .issues
            .push("Only one invariant defined - usually need 2-3 critical properties".into());
        findings.recommendations.push("Add invariants like: 'Passwords never in logs', 'All timestamps ISO8601', 'Exit codes follow AGENTS.md'".into());
    }
}

fn review_contract_tests(task: &Value, findings: &mut Findings) {
    if let Some(tests) = field(task, "tests") {
        if field(tests, "contract").is_none() {
            findings.deduct(15);
            findings
                .issues
                .push("Contracts defined but no contract tests to verify them".into());
            findings.recommendations.push(
                "Add contract tests: test_precondition_X, test_postcondition_Y, test_invariant_Z"
                    .into(),
            );
        }
    } else {
        findings.deduct(20);
        findings
            .issues
            .push("No tests at all - contracts are not verified".into());
        findings
            .recommendations
            .push("Add contract verification tests".into());
    }
}

fn review_precondition_failure_tests(task: &Value, findings: &mut Findings) {
    let Some(error_tests) = field(task, "tests")
        .and_then(|tests| field(tests, "error"))
        .and_then(Value::as_array)
    else {
        return;
    };
    if error_tests
        .iter()
        .any(|test| contains_any(test, &["precondition", "invalid input", "missing"]))
    {
        return;
    }
    findings.deduct(10);
    findings
        .issues
        .push("No tests for precondition violations - what happens when assumptions break?".into());
    findings.recommendations.push("Test precondition failures: 'When file missing returns exit 4', 'When invalid input returns exit 3'".into());
}

fn review_test_design(task: &Value) -> Section {
    let mut findings = Findings::new();
    let Some(tests) = field(task, "tests") else {
        return section(
            0,
            "Issues",
            "•",
            "Recommendations",
            "→",
            vec!["No test strategy defined at all".into()],
            vec!["Define comprehensive test strategy with happy, error, and edge cases".into()],
        );
    };

    review_test_paths(tests, &mut findings);
    review_vague_tests(tests, &mut findings);
    review_test_doubles(tests, &mut findings);
    review_test_contracts(task, &mut findings);
    review_test_pyramid(task, tests, &mut findings);
    review_test_data(tests, &mut findings);
    section(
        findings.score,
        "Issues",
        "•",
        "Recommendations",
        "→",
        findings.issues,
        findings.recommendations,
    )
}

fn review_test_paths(tests: &Value, findings: &mut Findings) {
    check_test_count(
        tests,
        CoverageRule {
            key: "happy",
            minimum: 2,
            insufficient_penalty: 10,
            missing_penalty: 30,
            insufficient_issue: "Insufficient happy path coverage - need at least 2 scenarios",
            insufficient_recommendation: "Add more happy path tests covering different input variations",
            missing_issue: "Missing happy path tests",
            missing_recommendation: "Define at least 2 happy path test scenarios",
        },
        findings,
    );
    check_test_count(
        tests,
        CoverageRule {
            key: "error",
            minimum: 2,
            insufficient_penalty: 10,
            missing_penalty: 30,
            insufficient_issue: "Insufficient error path coverage",
            insufficient_recommendation: "Add tests for different error conditions (invalid input, missing resources, network failures)",
            missing_issue: "Missing error path tests - violates 'Design for Failure' principle",
            missing_recommendation: "Add error path tests: test how system fails, not just how it succeeds",
        },
        findings,
    );
    if field(tests, "edge")
        .and_then(value_len)
        .map_or(0, |count| count)
        < 1
    {
        findings.deduct(15);
        findings.issues.push("Missing edge case tests".into());
        findings.recommendations.push(
            "Add edge cases: empty input, very large input, boundary values, concurrent access"
                .into(),
        );
    }
}

#[derive(Clone, Copy)]
struct CoverageRule {
    key: &'static str,
    minimum: usize,
    insufficient_penalty: i32,
    missing_penalty: i32,
    insufficient_issue: &'static str,
    insufficient_recommendation: &'static str,
    missing_issue: &'static str,
    missing_recommendation: &'static str,
}

fn check_test_count(tests: &Value, rule: CoverageRule, findings: &mut Findings) {
    let CoverageRule {
        key,
        minimum,
        insufficient_penalty,
        missing_penalty,
        insufficient_issue,
        insufficient_recommendation,
        missing_issue,
        missing_recommendation,
    } = rule;
    let Some(count) = field(tests, key).and_then(value_len) else {
        findings.deduct(missing_penalty);
        findings.issues.push(missing_issue.to_owned());
        findings
            .recommendations
            .push(missing_recommendation.to_owned());
        return;
    };
    if count < minimum {
        findings.deduct(insufficient_penalty);
        findings.issues.push(insufficient_issue.to_owned());
        findings
            .recommendations
            .push(insufficient_recommendation.to_owned());
    }
}

fn review_vague_tests(tests: &Value, findings: &mut Findings) {
    field(tests, "happy")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|test| contains_any(test, &["works", "succeeds"]))
        .for_each(|test| {
            findings.deduct(5);
            findings.issues.push(format!("Vague test description: '{}'", value_text(test)));
            findings.recommendations.push("Make tests specific: 'User with valid credentials receives 200 OK and JWT token' not 'login works'".into());
        });
}

fn review_test_doubles(tests: &Value, findings: &mut Findings) {
    let serialized = tests.to_string();
    if ["mock", "stub"]
        .iter()
        .any(|needle| serialized.contains(needle))
    {
        findings.deduct(20);
        findings
            .issues
            .push("Tests use mocks/stubs - reduces confidence".into());
        findings
            .recommendations
            .push("Replace mocks with real test data and real command execution".into());
    }
}

fn review_test_contracts(task: &Value, findings: &mut Findings) {
    if field(task, "contracts").is_some()
        && field(task, "tests")
            .and_then(|tests| field(tests, "contract"))
            .is_none()
    {
        findings.deduct(10);
        findings
            .issues
            .push("Contracts defined but no contract tests".into());
        findings
            .recommendations
            .push("Add contract tests that verify preconditions and postconditions".into());
    }
}

fn review_test_pyramid(task: &Value, tests: &Value, findings: &mut Findings) {
    let has_unit_tests = field(tests, "happy").is_some() || field(tests, "error").is_some();
    let has_e2e = field(task, "e2e").is_some() || field(task, "integration").is_some();
    if has_e2e && !has_unit_tests {
        findings.deduct(15);
        findings
            .issues
            .push("Only E2E tests defined - violates test pyramid".into());
        findings
            .recommendations
            .push("Add unit tests for fast feedback, use E2E for integration validation".into());
    }
}

fn review_test_data(tests: &Value, findings: &mut Findings) {
    let serialized = tests.to_string();
    if ["example.com", "test@test.com", "foo"]
        .iter()
        .any(|needle| serialized.contains(needle))
    {
        findings.deduct(10);
        findings
            .issues
            .push("Generic test data (example.com, foo) reduces realism".into());
        findings
            .recommendations
            .push("Use realistic test data from actual domain".into());
    }
}

fn review_adversarial(task: &Value) -> Section {
    let mut findings = Findings::new();
    review_vague_requirements(task, &mut findings);
    review_unwanted_behaviors(task, &mut findings);
    review_inversions(task, &mut findings);
    review_placeholder_tests(task, &mut findings);
    review_research(task, &mut findings);
    review_implementation_phases(task, &mut findings);
    review_anti_hallucination(task, &mut findings);
    review_test_coverage(task, &mut findings);
    section(
        findings.score,
        "Attacks (What's Wrong)",
        "⚔️",
        "Improvements",
        "💡",
        findings.issues,
        findings.recommendations,
    )
}

fn review_vague_requirements(task: &Value, findings: &mut Findings) {
    field(task, "ears")
        .and_then(|ears| field(ears, "ubiquitous"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter(|requirement| contains_any(requirement, &["correctly", "properly", "successfully"]))
        .for_each(|requirement| {
            findings.deduct(10);
            findings.issues.push(format!("Weasel word in requirement: '{}' - what does 'correctly' mean?", value_text(requirement)));
            findings.recommendations.push("Replace vague adverbs with measurable criteria: 'returns exit 0' not 'works correctly'".into());
        });
}

fn review_unwanted_behaviors(task: &Value, findings: &mut Findings) {
    let unwanted = field(task, "ears").and_then(|ears| field(ears, "unwanted"));
    if unwanted.and_then(value_len).is_some_and(|count| count >= 2) {
        return;
    }
    if unwanted.is_some() {
        findings.deduct(15);
        findings
            .issues
            .push("Insufficient unwanted behaviors - only considering happy paths".into());
        findings.recommendations.push("Think like an attacker: What breaks? What crashes? What leaks data? Add 3-5 unwanted behaviors".into());
    } else {
        findings.deduct(30);
        findings
            .issues
            .push("No unwanted behaviors defined - NOT thinking about failure modes".into());
        findings.recommendations.push(
            "Add UNWANTED section: 'IF X SHALL NOT Y BECAUSE Z' - define what must NEVER happen"
                .into(),
        );
    }
}

fn review_inversions(task: &Value, findings: &mut Findings) {
    if field(task, "inversions")
        .and_then(value_len)
        .is_some_and(|count| count > 0)
    {
        return;
    }
    findings.deduct(25);
    findings
        .issues
        .push("No inversion analysis - not thinking about what could go wrong".into());
    findings.recommendations.push("Invert: What causes security failures? Usability failures? Data corruption? Integration breakage?".into());
}

fn review_placeholder_tests(task: &Value, findings: &mut Findings) {
    if field(task, "tests").is_some_and(|tests| {
        ["example", "placeholder", "TODO"]
            .iter()
            .any(|needle| tests.to_string().contains(needle))
    }) {
        findings.deduct(20);
        findings
            .issues
            .push("Tests use placeholder data - won't catch real bugs".into());
        findings.recommendations.push(
            "Use REAL data: actual commands, actual error messages, actual file paths".into(),
        );
    }
}

fn review_research(task: &Value, findings: &mut Findings) {
    if field(task, "research")
        .and_then(value_len)
        .is_some_and(|count| count > 0)
    {
        return;
    }
    findings.deduct(15);
    findings.issues.push(
        "No research requirements - will hallucinate instead of reading existing code".into(),
    );
    findings.recommendations.push(
        "Add research: files to read, patterns to find, prior art to examine - READ before WRITE"
            .into(),
    );
}

fn review_implementation_phases(task: &Value, findings: &mut Findings) {
    let Some(implementation) = field(task, "implementation") else {
        return;
    };
    if field(implementation, "phase_1").is_some() && field(implementation, "phase_2").is_some() {
        return;
    }
    findings.deduct(10);
    findings
        .issues
        .push("Implementation phases don't enforce TDD - tests might come after code".into());
    findings.recommendations.push(
        "Enforce TDD: Phase 1 = write failing tests, Phase 2 = implement to pass tests".into(),
    );
}

fn review_anti_hallucination(task: &Value, findings: &mut Findings) {
    if field(task, "anti_hallucination").is_some() {
        return;
    }
    findings.deduct(15);
    findings
        .issues
        .push("No anti-hallucination rules - AI will invent APIs that don't exist".into());
    findings.recommendations.push(
        "Add read-before-write rules, list APIs that exist, forbid placeholder values".into(),
    );
}

fn review_test_coverage(task: &Value, findings: &mut Findings) {
    let Some(tests) = field(task, "tests") else {
        return;
    };
    let count = ["happy", "error", "edge"]
        .iter()
        .filter_map(|key| field(tests, key).and_then(value_len))
        .fold(0_usize, usize::saturating_add);
    if count >= 5 {
        return;
    }
    findings.deduct(15);
    findings.issues.push(format!(
        "Only {count} tests defined - likely incomplete coverage"
    ));
    findings.recommendations.push(
        "Add more tests: aim for 2-3 happy paths, 2-3 error paths, 2-3 edge cases minimum".into(),
    );
}

fn field<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    value.as_object().and_then(|object| object.get(key))
}

fn value_len(value: &Value) -> Option<usize> {
    match value {
        Value::Array(values) => Some(values.len()),
        Value::Object(values) => Some(values.len()),
        Value::String(value) => Some(value.chars().count()),
        _ => None,
    }
}

fn contains_any(value: &Value, needles: &[&str]) -> bool {
    let text = value_text(value);
    needles.iter().any(|needle| text.contains(needle))
}

fn value_text(value: &Value) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::{Review, review};
    use serde_json::json;
    use std::fmt::Write as FmtWrite;

    #[test]
    fn missing_sections_are_reported_and_grade_f() {
        let result = review(&json!({}));
        assert_eq!(result.contract.score, 0);
        assert_eq!(result.contract.grade, "F");
        assert_eq!(result.tests.score, 0);
        assert_eq!(result.tests.grade, "F");
        assert_eq!(result.score, 5);
        assert!(
            result
                .to_string()
                .contains("No test strategy defined at all")
        );
        assert!(result.to_string().contains("OVERALL QUALITY SCORE: 5/100"));
    }

    #[test]
    fn review_preserves_scoring_and_per_item_findings() {
        let task = json!({
            "contracts": {
                "preconditions": ["input is valid"],
                "postconditions": ["operation works"],
                "invariants": ["Passwords never in logs", "Timestamps are ISO8601"]
            },
            "tests": {
                "happy": ["login works", "valid user receives token"],
                "error": ["missing file returns exit 4", "invalid input returns exit 3"],
                "edge": ["empty input"],
                "contract": ["precondition is enforced"]
            },
            "ears": {"unwanted": ["never leak secrets", "never corrupt data"], "ubiquitous": ["must work correctly"]},
            "inversions": {"security": "credential leak"},
            "research": {"files": ["src/main.rs"]},
            "anti_hallucination": ["read before write"]
        });
        let result = review(&task);
        assert_eq!(result.contract.score, 90);
        assert_eq!(result.tests.score, 95);
        assert_eq!(result.adversarial.score, 90);
        assert_eq!(result.score, 92);
        let rendered = result.to_string();
        assert!(rendered.contains("Vague precondition: 'input is valid'"));
        assert!(rendered.contains("Weasel word in requirement: 'must work correctly'"));
        assert!(rendered.contains("Grade: A"));
    }

    #[test]
    fn malformed_shapes_do_not_panic() {
        let task =
            json!({"contracts": [], "tests": {"happy": null, "error": "x", "edge": 1}, "ears": []});
        let result = review(&task);
        assert!(result.score <= 100);
        assert!(result.to_string().contains("Missing preconditions"));
        assert!(result.to_string().contains("Missing edge case tests"));
    }

    #[test]
    fn display_handles_formatter_errors() {
        struct FailedFormatter;
        impl std::fmt::Write for FailedFormatter {
            fn write_str(&mut self, _value: &str) -> std::fmt::Result {
                Err(std::fmt::Error)
            }
        }
        let result: Review = review(&json!({}));
        let mut formatter = FailedFormatter;
        assert!(write!(&mut formatter, "{result}").is_err());
    }
}
