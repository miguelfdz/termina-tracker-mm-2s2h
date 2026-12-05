use std::{fs, path::Path};

use serde_json::{Value, json};
use termina_tracker::{Category, Issue, ProgressCheck, Report, State, analyze};

fn fixture(name: &str) -> Value {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}

fn report(save: &Value) -> Report {
    analyze(&serde_json::to_vec(save).unwrap()).unwrap()
}

fn check<'a>(report: &'a Report, id: &str) -> &'a ProgressCheck {
    report
        .effective
        .progress
        .checks
        .iter()
        .find(|check| check.rule.id == id)
        .unwrap()
}

#[test]
fn every_progress_rule_detects_missing_and_unreadable_reward_data() {
    let baseline = fixture("new-cycle.json");
    for entry in report(&baseline)
        .effective
        .progress
        .checks
        .iter()
        .filter(|entry| {
            matches!(
                entry.rule.category,
                Category::Song | Category::Mask | Category::Bottle
            )
        })
    {
        assert_eq!(entry.state, State::Collected, "{}", entry.rule.id);
        let rule = serde_json::to_value(entry.rule).unwrap();
        let evidence = &rule["evidence"];
        let mut save = baseline.clone();
        let info = &mut save["newCycleSave"]["save"]["saveInfo"];
        let (path, pending_value) = match evidence["field"].as_str().unwrap() {
            "inventory.questItems" => (
                "/inventory/questItems".to_owned(),
                json!(
                    info["inventory"]["questItems"].as_u64().unwrap()
                        & !evidence["mask"].as_u64().unwrap()
                ),
            ),
            "inventory.items" => (format!("/inventory/items/{}", evidence["slot"]), json!(255)),
            "reward_flag" => {
                info["inventory"]["items"][23] = json!(255);
                let index = evidence["index"].as_u64().unwrap() as usize;
                let (path, word) = if evidence["word"] == "weekEventReg" {
                    (
                        format!("/weekEventReg/{index}"),
                        &info["weekEventReg"][index],
                    )
                } else {
                    (
                        format!("/permanentSceneFlags/{index}/collectible"),
                        &info["permanentSceneFlags"][index]["collectible"],
                    )
                };
                (
                    path,
                    json!(word.as_u64().unwrap() & !evidence["mask"].as_u64().unwrap()),
                )
            }
            field => panic!("unexpected evidence field {field}"),
        };
        *info.pointer_mut(&path).unwrap() = pending_value;
        assert_eq!(
            check(&report(&save), entry.rule.id).state,
            State::Missing,
            "{}",
            entry.rule.id
        );
        *save["newCycleSave"]["save"]["saveInfo"]
            .pointer_mut(&path)
            .unwrap() = Value::Null;
        assert_eq!(
            check(&report(&save), entry.rule.id).state,
            State::Unknown,
            "{}",
            entry.rule.id
        );
    }
}

#[test]
fn full_lullaby_and_permanent_fierce_deity_use_separate_evidence() {
    let mut save = fixture("new-cycle.json");
    let info = &mut save["newCycleSave"]["save"]["saveInfo"];
    info["inventory"]["questItems"] = json!(1 << 24);
    info["weekEventReg"][84] = json!(0x20);
    let result = report(&save);
    assert_eq!(check(&result, "goron-lullaby").state, State::Missing);
    assert_eq!(
        check(&result, "fierce-deitys-mask").issue,
        Some(Issue::TemporaryReward)
    );
    assert_eq!(check(&result, "couples-mask").state, State::Collected);
}

#[test]
fn stolen_and_filled_bottles_still_match_reward_flags() {
    let mut save = fixture("new-cycle.json");
    let info = &mut save["newCycleSave"]["save"]["saveInfo"];
    info["inventory"]["items"][18] = json!(0x25);
    info["inventory"]["items"][23] = json!(255);
    info["stolenItems"] = json!(0x12_00_00_00);
    let result = report(&save);
    let progress = result.effective.progress;
    let inventory = progress.bottle_inventory.unwrap();
    assert_eq!((inventory.held, inventory.stolen), (5, 1));
    assert_eq!(progress.counts(Category::Bottle).collected, 6);

    save["newCycleSave"]["save"]["saveInfo"]["stolenItems"] = json!(0);
    let result = report(&save);
    assert_eq!(
        result.effective.progress.counts(Category::Bottle).unknown,
        6
    );
    assert_eq!(
        check(&result, "dampes-bottle").issue,
        Some(Issue::BottleEvidenceConflict)
    );
}

#[test]
fn effective_progress_preserves_owl_additions_and_detects_regressions() {
    let mut save = fixture("owl.json");
    let base = &mut save["newCycleSave"]["save"]["saveInfo"]["inventory"];
    base["questItems"] = json!(base["questItems"].as_u64().unwrap() & !(1 << 12));
    save["owlSave"]["save"]["saveInfo"]["inventory"]["items"][39] = json!(255);
    let result = report(&save);
    assert_eq!(check(&result, "song-of-time").state, State::Collected);
    assert_eq!(
        check(&result, "couples-mask").issue,
        Some(Issue::PersistentFlagRegression)
    );

    save["owlSave"]["eventInf"] = Value::Null;
    let result = report(&save);
    assert!(
        result
            .effective
            .progress
            .checks
            .iter()
            .all(|check| check.issue == Some(Issue::UnconfirmedAuthority))
    );
}

fn mutate_word(info: &mut Value, path: &str, clear: u32, set: u32) {
    let word = info.pointer_mut(path).unwrap();
    let previous = word.as_u64().unwrap() as u32;
    *word = json!((previous & !clear) | set);
}

#[test]
fn equipment_fairies_and_house_rewards_handle_each_pending_and_missing_field() {
    let baseline = fixture("new-cycle.json");
    let cases = [
        ("woodfall-bow", "/inventory/upgrades", 7, 0),
        ("swamp-gallery-quiver", "/weekEventReg/59", 0x10, 0),
        ("town-gallery-quiver", "/weekEventReg/59", 0x20, 0),
        ("bank-wallet", "/weekEventReg/10", 0x08, 0),
        ("bomb-bag-20", "/inventory/upgrades", 0x38, 0),
        ("bomb-bag-30", "/inventory/upgrades", 0x38, 0x08),
        ("bomb-bag-40", "/inventory/upgrades", 0x38, 0x10),
        ("gilded-sword", "/equips/equipment", 0xF, 2),
        ("mirror-shield", "/equips/equipment", 0xF0, 0x10),
        (
            "clock-town-fairy-magic",
            "/playerData/isMagicAcquired",
            0xFF,
            0,
        ),
        ("clock-town-fairy-mask", "/inventory/items/28", 0xFF, 0xFF),
        ("woodfall-fairy-spin", "/weekEventReg/23", 0x02, 0),
        (
            "snowhead-fairy-magic",
            "/playerData/isDoubleMagicAcquired",
            0xFF,
            0,
        ),
        (
            "great-bay-fairy-defense",
            "/playerData/doubleDefense",
            0xFF,
            0,
        ),
        ("ikana-fairy-sword", "/inventory/items/16", 0xFF, 0xFF),
        (
            "swamp-spider-house-reward",
            "/inventory/items/40",
            0xFF,
            0xFF,
        ),
        ("ocean-spider-house-wallet", "/weekEventReg/13", 0x40, 0),
    ];

    for (id, path, clear, set) in cases {
        let mut save = baseline.clone();
        let info = &mut save["newCycleSave"]["save"]["saveInfo"];
        mutate_word(info, path, clear, set);
        match id {
            "swamp-gallery-quiver" | "town-gallery-quiver" => {
                mutate_word(info, "/inventory/upgrades", 7, 2)
            }
            "bank-wallet" | "ocean-spider-house-wallet" => {
                mutate_word(info, "/inventory/upgrades", 0x3000, 0x1000)
            }
            _ => {}
        }
        assert_eq!(check(&report(&save), id).state, State::Missing, "{id}");
        *save["newCycleSave"]["save"]["saveInfo"]
            .pointer_mut(path)
            .unwrap() = Value::Null;
        assert_eq!(check(&report(&save), id).state, State::Unknown, "{id}");
    }
}

#[test]
fn theft_and_cycle_local_skull_tokens_do_not_erase_permanent_acquisition() {
    let mut save = fixture("new-cycle.json");
    let info = &mut save["newCycleSave"]["save"]["saveInfo"];
    mutate_word(info, "/equips/equipment", 0xF, 0);
    info["inventory"]["items"][16] = json!(255);
    info["stolenItems"] = json!(0x4F10_0000);
    info["weekEventReg"][34] = json!(0);
    info["skullTokenCount"] = json!((31 << 16) | 12);

    let result = report(&save);
    assert_eq!(check(&result, "gilded-sword").state, State::Collected);
    assert_eq!(check(&result, "ikana-fairy-sword").state, State::Collected);
    assert_eq!(
        check(&result, "swamp-spider-house-reward").state,
        State::Collected
    );
    assert_eq!(
        check(&result, "ocean-spider-house-wallet").state,
        State::Collected
    );
    assert_eq!(result.effective.progress.spider_tokens.swamp, None);
    assert_eq!(result.effective.progress.spider_tokens.oceanside, Some(12));
}

#[test]
fn tier_conflict_keeps_reward_sources_indeterminate() {
    let mut save = fixture("new-cycle.json");
    let info = &mut save["newCycleSave"]["save"]["saveInfo"];
    mutate_word(info, "/inventory/upgrades", 0x3007, 0x1002);
    let result = report(&save);
    for id in [
        "swamp-gallery-quiver",
        "town-gallery-quiver",
        "bank-wallet",
        "ocean-spider-house-wallet",
    ] {
        assert_eq!(
            check(&result, id).issue,
            Some(Issue::UpgradeEvidenceConflict),
            "{id}"
        );
    }
}
