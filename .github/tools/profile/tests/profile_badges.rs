//! The profile status row and flagship release badges point to their live sources.

#[test]
fn profile_badges_link_to_their_sources() {
    let readme = include_str!("../../../../README.md");
    let expected = concat!(
        "[![Profile checks](",
        "https://github.com/yungSNAT/yungSNAT/actions/workflows/",
        "check.yml/badge.svg?branch=main)](",
        "https://github.com/yungSNAT/yungSNAT/actions/workflows/check.yml?query=branch%3Amain)",
        " [![Codecov](https://codecov.io/gh/yungSNAT/yungSNAT/branch/main/graph/badge.svg)](",
        "https://app.codecov.io/gh/yungSNAT/yungSNAT/tree/main)",
        " [![Mutation score (profile anchors)](",
        "https://img.shields.io/endpoint?url=",
        "https%3A%2F%2Fraw.githubusercontent.com%2FyungSNAT%2FyungSNAT%2Fmain%2F",
        ".github%2Fmutation-score%2Fbadge.json)](.github/mutation-score/report.md)",
        " [![SonarCloud](https://sonarcloud.io/api/project_badges/measure?",
        "project=EquityBot_EquityBot3&metric=alert_status)](",
        "https://sonarcloud.io/summary/new_code?id=EquityBot_EquityBot3)",
        " [![Codacy code quality](",
        "https://app.codacy.com/project/badge/Grade/4129fef9b4a74cdcad002414727c1854)](",
        "https://app.codacy.com/gh/yungSNAT/yungSNAT/dashboard)",
    );
    let rows: Vec<_> = readme
        .lines()
        .filter(|line| line.contains("[![Profile checks]"))
        .collect();
    assert_eq!(rows, [expected]);
    let releases: Vec<_> = readme
        .split(" latest release](")
        .skip(1)
        .map(|rest| {
            let after_img = rest
                .split_once(")](")
                .expect("closed release badge image")
                .1;
            after_img.split_once(')').expect("closed release link").0
        })
        .collect();
    assert_eq!(
        releases,
        [
            "https://github.com/yungSNAT/reformed-agent/releases/latest",
            "https://github.com/yungSNAT/BigSister/releases/latest",
            "https://github.com/yungSNAT/Puritanical/releases/latest",
            "https://github.com/yungSNAT/DiogenesLamp/releases/latest",
            "https://github.com/yungSNAT/Laconic/releases/latest",
            "https://github.com/yungSNAT/HadesHelm/releases/latest",
            "https://github.com/yungSNAT/PlutarchPages/releases/latest",
            "https://github.com/yungSNAT/ApollinaireASCII/releases/latest",
        ]
    );
    let report = include_str!("../../../../.github/mutation-score/report.md");
    assert_eq!(
        report.lines().next(),
        Some("# Mutation score (profile anchors)")
    );
}

#[test]
fn mutation_badge_json_uses_expected_endpoint_schema() {
    use profile::json::{Value, parse};

    let raw = include_bytes!("../../../../.github/mutation-score/badge.json");
    let badge = parse(raw).expect("valid badge JSON");
    assert_eq!(badge.get("schemaVersion"), &Value::Num(1.0));
    assert_eq!(
        badge.get("label").as_str(),
        Some("Mutation score (profile anchors)")
    );
    assert_eq!(badge.get("color").as_str(), Some("005EB8"));
    assert_eq!(badge.get("labelColor").as_str(), Some("000000"));
    assert_eq!(badge.get("style").as_str(), Some("flat"));
}
