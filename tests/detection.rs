use std::{collections::HashSet, fs, path::Path};

use serde_json::{Value, json};
use termina_tracker::catalog::{Field, RULES, Reward, Rule};
use termina_tracker::{HealthStatus, Issue, Slot, State, Summary, analyze};

const ORIGINAL: &str = "tests/fixtures/owl.json";
const UPDATED: &str = "tests/fixtures/new-cycle.json";
const BACKUP: &str = "tests/fixtures/new-cycle-backup.json";
const STILL_MISSING: &[&str] = &[
    "Beneath The Graveyard Piece Of Heart",
    "Clock Town East Honey Darling All Days",
    "Deku Playground All Days",
    "Termina Field Bio Baba Grotto",
    "Zora Hall Evans Piece Of Heart",
];
const ADDITIONAL_MISSING: &[&str] = &[
    "Swamp Shooting Gallery Perfect Score",
    "Tourist Information Good Photo",
    "Beaver Brothers race",
];
const GAINED_IN_UPDATED: &[&str] = &[
    "Great Bay Coast Fisherman Minigame",
    "Great Bay Coast Marine Lab Fish Piece Of Heart",
    "Great Bay Coast Piece Of Heart",
    "Mountain Village Frog Choir",
    "Path To Snowhead Piece Of Heart",
    "Pirate Fortress Interior Sewers Piece Of Heart",
    "Secret Shrine Piece Of Heart Chest",
    "Termina Field Dodongo Grotto Chest",
    "Termina Field Gossip Stone Grotto",
    "Termina Field Grotto Scrub",
    "Twin Islands Underwater Chest Heart Piece",
];

fn read(path: &str) -> Vec<u8> {
    fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join(path)).unwrap()
}

fn updated() -> Value {
    serde_json::from_slice(&read(UPDATED)).unwrap()
}

fn report(value: &Value) -> termina_tracker::Report {
    analyze(&serde_json::to_vec(value).unwrap()).unwrap()
}

fn flag<'a>(doc: &'a mut Value, slot: Slot, rule: &Rule) -> &'a mut Value {
    let info = &mut doc[slot.key()]["save"]["saveInfo"];
    match rule.field {
        Field::Week => &mut info["weekEventReg"][rule.index],
        Field::Collectible => &mut info["permanentSceneFlags"][rule.index]["collectible"],
        Field::Switch0 => &mut info["permanentSceneFlags"][rule.index]["switch0"],
    }
}

fn assert_checks(
    summary: &Summary,
    missing: &HashSet<&str>,
    collected: usize,
    capacity: i16,
    remainder: u32,
) {
    assert_eq!(summary.pieces.collected, collected);
    assert_eq!(summary.pieces.missing, missing.len());
    assert_eq!(summary.pieces.unknown, 0);
    assert_eq!(summary.containers.collected, 4);
    assert_eq!(summary.health.status, HealthStatus::Matches);
    assert_eq!(summary.health.observed_capacity_units, Some(capacity));
    assert_eq!(summary.health.observed_piece_remainder, Some(remainder));
    assert_eq!(summary.checks.len(), 56);
    for check in &summary.checks {
        let expected = if missing.contains(check.rule.name) {
            State::Missing
        } else {
            State::Collected
        };
        assert_eq!(check.state, expected, "{}", check.rule.name);
    }
}

#[test]
fn original_updated_and_backup_reproduce_all_56_results() {
    let original = read(ORIGINAL);
    let updated = read(UPDATED);
    let backup = read(BACKUP);
    assert_eq!(updated, backup);
    let updated_missing: HashSet<_> = STILL_MISSING
        .iter()
        .chain(ADDITIONAL_MISSING)
        .copied()
        .collect();
    let original_missing: HashSet<_> = updated_missing
        .iter()
        .chain(GAINED_IN_UPDATED)
        .copied()
        .collect();

    let first = analyze(&original).unwrap();
    assert_eq!(first.effective.slot, Slot::Owl);
    for summary in [&first.new_cycle, &first.owl, &first.effective] {
        assert_checks(summary, &original_missing, 33, 240, 1);
    }

    for input in [&updated, &backup] {
        let recent = analyze(input).unwrap();
        assert_eq!(recent.effective.slot, Slot::NewCycle);
        assert_eq!(recent.owl.issue, Some(Issue::MissingSnapshot));
        assert_checks(&recent.new_cycle, &updated_missing, 44, 288, 0);
        assert_checks(&recent.effective, &updated_missing, 44, 288, 0);
        let gained: HashSet<_> = first
            .effective
            .checks
            .iter()
            .zip(&recent.effective.checks)
            .filter(|(older, newer)| {
                older.state == State::Missing && newer.state == State::Collected
            })
            .map(|(_, newer)| newer.rule.name)
            .collect();
        assert_eq!(gained, GAINED_IN_UPDATED.iter().copied().collect());
    }

    assert_eq!(read(ORIGINAL), original);
    assert_eq!(read(UPDATED), updated);
    assert_eq!(read(BACKUP), backup);
}

#[test]
fn each_rule_handles_set_clear_adjacent_and_invalid_values() {
    let mut keys = HashSet::new();
    let mut ids = HashSet::new();
    assert_eq!(
        RULES
            .iter()
            .filter(|rule| rule.reward == Reward::Piece)
            .count(),
        52
    );
    assert_eq!(
        RULES
            .iter()
            .filter(|rule| rule.reward == Reward::Container)
            .count(),
        4
    );

    for (index, rule) in RULES.iter().enumerate() {
        assert!(
            keys.insert((rule.field, rule.index, rule.mask)),
            "{}",
            rule.name
        );
        assert!(ids.insert(rule.id), "{}", rule.name);
        assert!(rule.mask.is_power_of_two());
        let valid_max = if rule.field == Field::Week {
            u8::MAX.into()
        } else {
            u32::MAX
        };
        let mut save = updated();
        for (value, expected) in [
            (json!(rule.mask), State::Collected),
            (json!(0), State::Missing),
            (json!(valid_max ^ rule.mask), State::Missing),
            (Value::Null, State::Unknown),
            (json!("0"), State::Unknown),
            (json!(-1), State::Unknown),
            (json!(u64::from(valid_max) + 1), State::Unknown),
        ] {
            *flag(&mut save, Slot::NewCycle, rule) = value;
            assert_eq!(
                report(&save).effective.checks[index].state,
                expected,
                "{}",
                rule.name
            );
        }
    }
}

#[test]
fn mayor_uses_reward_bit_even_with_cycle_local_meeting_flag() {
    let index = RULES
        .iter()
        .position(|rule| rule.id == "mayors-office-piece-of-heart")
        .unwrap();
    let mut save = updated();
    let raw = flag(&mut save, Slot::NewCycle, &RULES[index]);
    assert_eq!(raw.as_u64().unwrap() & 0x10, 0x10);
    assert_eq!(
        report(&save).effective.checks[index].state,
        State::Collected
    );
    // RESOLVED_MAYOR_MEETING is weekEventReg[63], 0x80.
    save["newCycleSave"]["save"]["saveInfo"]["weekEventReg"][63] = json!(0x80);
    *flag(&mut save, Slot::NewCycle, &RULES[index]) = json!(0);
    assert_eq!(report(&save).effective.checks[index].state, State::Missing);
}

#[test]
fn owl_additions_are_current_and_regressions_are_unknown() {
    let mut save = updated();
    let original: Value = serde_json::from_slice(&read(ORIGINAL)).unwrap();
    save["owlSave"] = original["owlSave"].clone();
    save["owlSave"]["save"] = save["newCycleSave"]["save"].clone();
    save["owlSave"]["save"]["isOwlSave"] = json!(1);
    let missing_index = RULES
        .iter()
        .position(|rule| rule.id == "beaver-brothers-race")
        .unwrap();
    let collected_index = RULES
        .iter()
        .position(|rule| rule.id == "woodfall-temple-boss-container")
        .unwrap();
    *flag(&mut save, Slot::Owl, &RULES[missing_index]) = json!(1);
    *flag(&mut save, Slot::Owl, &RULES[collected_index]) = json!(0);

    let result = report(&save);
    assert_eq!(result.effective.slot, Slot::Owl);
    assert_eq!(result.new_cycle.checks[missing_index].state, State::Missing);
    assert_eq!(
        result.effective.checks[missing_index].state,
        State::Collected
    );
    assert_eq!(
        result.new_cycle.checks[collected_index].state,
        State::Collected
    );
    assert_eq!(result.owl.checks[collected_index].state, State::Missing);
    let effective = &result.effective.checks[collected_index];
    assert_eq!(effective.state, State::Unknown);
    assert_eq!(effective.issue, Some(Issue::PersistentFlagRegression));

    save["owlSave"]["save"]["saveInfo"]["playerData"]["threeDayResetCount"] = json!(19);
    let result = report(&save);
    assert_eq!(result.effective.issue, Some(Issue::CycleConflict));
    assert_eq!(
        result.effective.pieces.unknown + result.effective.containers.unknown,
        56
    );
}

#[test]
fn malformed_unsupported_and_partial_data_are_explicit() {
    assert!(analyze(b"{").is_err());
    assert!(analyze(br#"{"type":"2S2H_SAVE","version":8,"version":7}"#).is_err());
    assert!(analyze(br#"{"permanentSceneFlags":[{"collectible":1024,"collectible":0}]}"#).is_err());

    let mut save = updated();
    save["version"] = json!(8);
    let result = report(&save);
    assert!(!result.format_supported);
    assert_eq!(result.effective.issue, Some(Issue::UnsupportedFormat));
    assert_eq!(result.effective.pieces.unknown, 52);

    let mut save = updated();
    save["newCycleSave"]["save"]["shipSaveInfo"]["saveType"] = json!(1);
    assert_eq!(
        report(&save).effective.issue,
        Some(Issue::UnsupportedSaveType)
    );

    let mut save = updated();
    save["owlSave"] = Value::Null;
    assert_eq!(
        report(&save).effective.issue,
        Some(Issue::UnconfirmedAuthority)
    );
    assert_eq!(report(&save).new_cycle.pieces.collected, 44);

    let mut save: Value = serde_json::from_slice(&read(ORIGINAL)).unwrap();
    save.as_object_mut().unwrap().remove("newCycleSave");
    let result = report(&save);
    assert_eq!(result.effective.issue, Some(Issue::UnconfirmedAuthority));
    assert_eq!(result.owl.pieces.collected, 33);

    let mut save = updated();
    save["newCycleSave"]["save"]["saveInfo"]
        .as_object_mut()
        .unwrap()
        .remove("weekEventReg");
    let result = report(&save);
    assert_eq!(
        result.effective.pieces.unknown,
        RULES
            .iter()
            .filter(|rule| rule.field == Field::Week)
            .count()
    );
    assert_eq!(result.effective.containers.collected, 4);
    assert_eq!(result.effective.health.status, HealthStatus::Indeterminate);
}

#[test]
fn owl_requires_context_and_consistent_slot_metadata() {
    let original: Value = serde_json::from_slice(&read(ORIGINAL)).unwrap();
    for path in [
        "/owlSave/eventInf",
        "/owlSave/save/saveInfo/playerData/threeDayResetCount",
    ] {
        let mut broken = original.clone();
        *broken.pointer_mut(path).unwrap() = Value::Null;
        let result = report(&broken);
        assert_eq!(result.effective.issue, Some(Issue::UnconfirmedAuthority));
        assert_eq!(result.effective.pieces.unknown, 52);
        assert_eq!(result.new_cycle.pieces.collected, 33);
    }

    let mut mixed = original;
    let created = mixed["newCycleSave"]["save"]["shipSaveInfo"]["fileCreatedAt"]
        .as_u64()
        .unwrap();
    mixed["owlSave"]["save"]["shipSaveInfo"]["fileCreatedAt"] = json!(created + 1);
    assert_eq!(
        report(&mixed).effective.issue,
        Some(Issue::SnapshotIdentityConflict)
    );

    mixed["newCycleSave"]["save"]["shipSaveInfo"]["fileCreatedAt"] = json!(0);
    let result = report(&mixed);
    assert_eq!(result.effective.issue, None);
    assert_eq!(result.effective.slot, Slot::Owl);
}

#[test]
fn health_discrepancies_never_reassign_checks() {
    let mut save = updated();
    let info = &mut save["newCycleSave"]["save"]["saveInfo"];
    info["playerData"]["healthCapacity"] = json!(272);
    info["inventory"]["questItems"] = Value::Null;
    let result = report(&save);
    assert_eq!(result.effective.health.status, HealthStatus::Disagrees);
    assert_eq!(result.effective.health.expected_capacity_units, Some(288));
    assert_eq!(result.effective.pieces.collected, 44);
    assert_eq!(result.effective.pieces.missing, 8);

    let boss = RULES
        .iter()
        .find(|rule| rule.id == "woodfall-temple-boss-container")
        .unwrap();
    *flag(&mut save, Slot::NewCycle, boss) = Value::Null;
    save["newCycleSave"]["save"]["saveInfo"]["playerData"]["healthCapacity"] = json!(48);
    let result = report(&save);
    assert_eq!(result.effective.containers.unknown, 1);
    assert_eq!(result.effective.health.expected_capacity_units, None);
    assert_eq!(result.effective.health.status, HealthStatus::Disagrees);
}
