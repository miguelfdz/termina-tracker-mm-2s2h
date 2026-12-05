use std::{
    io::Write,
    process::{Command, Stdio},
};

#[test]
fn cli_reproduces_updated_fixture() {
    let run = Command::new(env!("CARGO_BIN_EXE_termina-tracker"))
        .args(["tests/fixtures/new-cycle.json", "--json"])
        .output()
        .unwrap();
    assert!(run.status.success());
    let report: serde_json::Value = serde_json::from_slice(&run.stdout).unwrap();
    assert!(report.get("spoilers").is_none());
    assert_eq!(report["effective"]["pieces"]["collected"], 44);
    assert_eq!(report["effective"]["containers"]["collected"], 4);
    assert_eq!(report["effective"]["health"]["status"], "matches");
    let checks = report["effective"]["progress"]["checks"]
        .as_array()
        .unwrap();
    assert_eq!(checks.len(), 57);
    let pending: Vec<_> = checks
        .iter()
        .filter(|check| check["state"] != "collected")
        .collect();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0]["rule"]["id"], "bomb-bag-40");
    assert_eq!(pending[0]["state"], "missing");
}

#[test]
fn opening_without_arguments_prompts_for_a_path_and_pauses() {
    let mut tracker = Command::new(env!("CARGO_BIN_EXE_termina-tracker"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    tracker
        .stdin
        .take()
        .unwrap()
        .write_all(b"\"tests/fixtures/new-cycle.json\"\r\n\r\n")
        .unwrap();
    let result = tracker.wait_with_output().unwrap();
    let stdout = String::from_utf8(result.stdout).unwrap();
    assert!(result.status.success());
    assert!(stdout.contains("ruta"));
    assert!(stdout.contains("44/52 recolectadas"));
    assert!(stdout.contains("Enter para cerrar"));
    assert!(!stdout.contains("Iron Knuckle"));
}

#[test]
fn spoilers_are_opt_in_and_explain_the_pending_checks() {
    let command = |flag: Option<&str>| {
        Command::new(env!("CARGO_BIN_EXE_termina-tracker"))
            .arg("tests/fixtures/new-cycle.json")
            .args(flag)
            .output()
            .unwrap()
    };
    let plain = command(None);
    assert!(plain.status.success());
    assert!(
        !String::from_utf8(plain.stdout)
            .unwrap()
            .contains("Iron Knuckle")
    );

    let revealed = command(Some("--spoilers"));
    assert!(revealed.status.success());
    let text = String::from_utf8(revealed.stdout).unwrap();
    assert!(text.contains("segunda noche") && text.contains("Iron Knuckle"));
    assert!(text.contains("200 rupias") && text.contains("Goron Village"));
}

#[test]
fn json_spoilers_include_only_pending_rules() {
    let run = Command::new(env!("CARGO_BIN_EXE_termina-tracker"))
        .args(["tests/fixtures/new-cycle.json", "--spoilers", "--json"])
        .output()
        .unwrap();
    assert!(run.status.success());
    let report: serde_json::Value = serde_json::from_slice(&run.stdout).unwrap();
    let spoilers = report["spoilers"].as_array().unwrap();
    assert_eq!(report["effective"]["pieces"]["collected"], 44);
    assert_eq!(spoilers.len(), 9);
    assert!(
        spoilers
            .iter()
            .any(|entry| entry["id"] == "beneath-the-graveyard-piece-of-heart")
    );
    assert!(
        spoilers
            .iter()
            .all(|entry| entry["id"] != "mayors-office-piece-of-heart")
    );
}
