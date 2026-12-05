use std::cell::RefCell;
use std::fmt::Write;

use termina_tracker::catalog::Reward;
use termina_tracker::{Category, HealthStatus, Slot, State, Summary, analyze, hints};

mod profile;

const REQUIREMENTS: &str = include_str!("requirements.txt");
const TRACKED_REQUIREMENTS: &str = include_str!("requirement_checks.txt");
const CHECK_TEXT: &str = include_str!("check_text.txt");
// Grouped by location and ordered by suggested access within each location.
const HEART_ROUTE: &str = include_str!("heart_route.txt");

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}

#[unsafe(no_mangle)]
extern "C" fn tracker_input(len: u32) -> u32 {
    if len == 0 || len > 2 * 1024 * 1024 {
        return 0;
    }
    INPUT.with_borrow_mut(|buffer| {
        buffer.resize(len as usize, 0);
        buffer.as_mut_ptr() as u32
    })
}

#[unsafe(no_mangle)]
extern "C" fn tracker_probe() -> u32 {
    INPUT.with_borrow(|buffer| {
        u32::from(
            serde_json::from_slice::<serde_json::Value>(buffer)
                .is_ok_and(|doc| doc["type"].as_str() == Some("2S2H_SAVE")),
        )
    })
}

#[unsafe(no_mangle)]
extern "C" fn tracker_report(language: u32) -> u32 {
    OUTPUT.with_borrow_mut(|output| {
        output.clear();
        INPUT.with_borrow(|input| render_report(output, input, language == 1));
        output.push('\0');
        output.as_ptr() as u32
    })
}

fn render_report(out: &mut String, input: &[u8], english: bool) {
    let tr = |es, en| if english { en } else { es };
    let Ok(report) = analyze(input) else {
        out.push_str(tr(
            "ERROR\tJSON inválido o con claves duplicadas.\n",
            "ERROR\tInvalid JSON or duplicate keys.\n",
        ));
        return;
    };
    if !report.format_supported {
        out.push_str(tr(
            "ERROR\tSe necesita un guardado 2S2H_SAVE v7.\n",
            "ERROR\tA 2S2H_SAVE v7 file is required.\n",
        ));
        return;
    }
    let result = &report.effective;
    let slot = match result.slot {
        Slot::Owl => tr("Búho", "Owl save"),
        Slot::NewCycle => tr("Nuevo ciclo", "New cycle"),
    };
    let health = match result.health.status {
        HealthStatus::Matches => tr("Vida verificada", "Health verified"),
        HealthStatus::Disagrees => tr("La vida y los checks difieren", "Health and checks differ"),
        HealthStatus::Indeterminate => tr("Vida indeterminada", "Health undetermined"),
    };
    let _ = writeln!(
        out,
        "REPORT\t{slot}\t{health}\t{}\t{}",
        result.pieces.collected, result.containers.collected
    );
    let save = profile::effective_save(input, result);
    if let Some(save) = &save {
        profile::render(out, save, result, english);
    }
    let wallet = save.as_ref().and_then(profile::wallet_rupees);
    if let Some(issue) = result.issue {
        let message = tr(
            "Estado del guardado indeterminado",
            "Save state undetermined",
        );
        let _ = writeln!(out, "NOTICE\t{message} ({issue:?}).");
    }
    let mut write_row = |group, region, state, name, id| {
        row(
            out,
            (group, region),
            state,
            (name, id),
            result,
            wallet,
            english,
        );
    };
    for (region, id) in HEART_ROUTE.lines().filter_map(|line| line.split_once('|')) {
        if let Some(check) = result
            .checks
            .iter()
            .find(|check| check.rule.id == id && check.rule.reward == Reward::Piece)
        {
            write_row(0, region, check.state, check.rule.name, id);
        }
    }
    for check in result
        .checks
        .iter()
        .filter(|check| check.rule.reward == Reward::Container)
    {
        write_row(1, "0", check.state, check.rule.name, check.rule.id);
    }
    for check in &result.progress.checks {
        let group = match check.rule.category {
            Category::Song => 2,
            Category::Mask => 3,
            Category::Bottle => 4,
            Category::Equipment => 5,
            Category::Fairy => 6,
            Category::SpiderHouse => 7,
        };
        write_row(group, "0", check.state, check.rule.name, check.rule.id);
    }
}

fn row(
    out: &mut String,
    (group, region): (u8, &str),
    state: State,
    (original_name, id): (&str, &str),
    summary: &Summary,
    wallet: Option<u16>,
    english: bool,
) {
    let (requirements, art) = requirements(id).unwrap_or_default();
    let (name, requirements, hint) = localized_text(id).map_or(
        (original_name, requirements, hints::hint(id).unwrap_or("")),
        |[en, es, en_requirements, en_hint]| {
            if english {
                (
                    if en.is_empty() { original_name } else { en },
                    en_requirements,
                    en_hint,
                )
            } else {
                (es, requirements, hints::hint(id).unwrap_or(""))
            }
        },
    );
    let _ = write!(
        out,
        "{group}\t{}\t{name}\t{hint}\t{id}\t{requirements}\t{art}\t",
        state_code(state)
    );
    if let Some(rules) = tracked_requirements(id) {
        for (index, (rule, label)) in rules.enumerate() {
            if index > 0 {
                out.push('|');
            }
            let state = requirement_state(rule, summary, wallet);
            let label = if english {
                english_requirement(rule, label, summary)
            } else {
                label
            };
            let _ = write!(out, "{}{label}", state_code(state));
            if let Some(balance) = wallet.filter(|_| rule.starts_with("rupees:")) {
                let _ = write!(
                    out,
                    " ({} {balance})",
                    if english { "you have" } else { "llevas" }
                );
            }
        }
    }
    let _ = writeln!(out, "\t{region}");
}

fn localized_text(id: &str) -> Option<[&'static str; 4]> {
    CHECK_TEXT.lines().find_map(|line| {
        let (key, fields) = line.split_once('|')?;
        if key != id {
            return None;
        }
        let mut fields = fields.split('|');
        Some([
            fields.next()?,
            fields.next()?,
            fields.next()?,
            fields.next()?,
        ])
    })
}

fn english_requirement(rule: &str, label: &str, summary: &Summary) -> &'static str {
    if let Some(text) = ENGLISH_REQUIREMENTS.lines().find_map(|line| {
        let (es, en) = line.split_once('|')?;
        (es == label).then_some(en)
    }) {
        return text;
    }
    summary
        .progress
        .checks
        .iter()
        .find(|check| check.rule.id == rule)
        .map_or("Other conditions apply", |check| {
            localized_text(rule)
                .filter(|fields| !fields[0].is_empty())
                .map_or(check.rule.name, |fields| fields[0])
        })
}

const ENGLISH_REQUIREMENTS: &str = include_str!("requirement_labels_en.txt");

fn tracked_requirements(id: &str) -> Option<impl Iterator<Item = (&'static str, &'static str)>> {
    let record = TRACKED_REQUIREMENTS.lines().find_map(|line| {
        let (key, record) = line.split_once('|')?;
        (key == id).then_some(record)
    })?;
    Some(record.split('|').filter_map(|entry| entry.split_once('=')))
}

fn requirement_state(rule: &str, summary: &Summary, wallet: Option<u16>) -> State {
    if rule == "?" || summary.issue.is_some() {
        return State::Unknown;
    }
    if let Some(cost) = rule
        .strip_prefix("rupees:")
        .and_then(|cost| cost.parse().ok())
    {
        return match wallet {
            Some(balance) if balance >= cost => State::Collected,
            Some(_) => State::Missing,
            None => State::Unknown,
        };
    }
    summary
        .progress
        .checks
        .iter()
        .find(|check| check.rule.id == rule)
        .map_or(State::Unknown, |check| check.state)
}

fn requirements(id: &str) -> Option<(&'static str, &'static str)> {
    REQUIREMENTS.lines().find_map(|line| {
        let (key, record) = line.split_once('|')?;
        (key == id).then(|| record.split_once('|')).flatten()
    })
}

fn state_code(state: State) -> char {
    match state {
        State::Collected => '+',
        State::Missing => '-',
        State::Unknown => '?',
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use serde_json::{Value, json};

    use super::*;

    #[test]
    fn spider_house_reports_include_equipment_and_route_conditions_in_both_languages() {
        for english in [false, true] {
            let mut output = String::new();
            render_report(&mut output, br#"{"type":"2S2H_SAVE","version":7}"#, english);
            let requirements_for = |id| {
                output
                    .lines()
                    .find_map(|line| {
                        let fields: Vec<_> = line.split('\t').collect();
                        (fields.get(4) == Some(&id)).then(|| fields[7])
                    })
                    .unwrap()
            };
            let swamp = requirements_for("swamp-spider-house-reward");
            let ocean = requirements_for("ocean-spider-house-wallet");
            assert_eq!(swamp.split('|').count(), 7);
            assert_eq!(ocean.split('|').count(), 5);
            let heart = requirements_for("ocean-spider-house-chest-piece-of-heart");
            assert_eq!(heart.split('|').count(), 1);
            assert!(heart.contains(if english {
                "Hero's Bow"
            } else {
                "Arco del Héroe"
            }));
            for (requirements, expected) in [
                (
                    swamp,
                    if english {
                        "?Sonata of Awakening"
                    } else {
                        "?Sonata del Despertar"
                    },
                ),
                (
                    swamp,
                    if english {
                        "bottle for bugs"
                    } else {
                        "botella para insectos"
                    },
                ),
                (
                    swamp,
                    if english {
                        "2 Magic Beans"
                    } else {
                        "2 judías mágicas"
                    },
                ),
                (
                    swamp,
                    if english {
                        "Deku bubbles"
                    } else {
                        "burbujas Deku"
                    },
                ),
                (
                    swamp,
                    if english {
                        "Blast Mask"
                    } else {
                        "Máscara Explosiva"
                    },
                ),
                (
                    ocean,
                    if english {
                        "Fire Arrows"
                    } else {
                        "Flechas de Fuego"
                    },
                ),
                (
                    ocean,
                    if english {
                        "?Goron Mask"
                    } else {
                        "?Máscara Goron"
                    },
                ),
                (ocean, if english { "First Day" } else { "primer día" }),
            ] {
                assert!(requirements.contains(expected), "{requirements}");
            }
            assert!(swamp.contains("Hookshot") && ocean.contains("Hookshot"));
        }
    }

    #[test]
    fn localized_report_covers_the_same_checks_and_orders_all_heart_pieces() {
        let input = br#"{"type":"2S2H_SAVE","version":7}"#;
        let rows = |english| {
            let mut output = String::new();
            render_report(&mut output, input, english);
            output
                .lines()
                .filter_map(|line| {
                    let fields: Vec<_> = line.split('\t').collect();
                    (fields.len() == 9)
                        .then(|| fields.into_iter().map(str::to_owned).collect::<Vec<_>>())
                })
                .collect::<Vec<_>>()
        };
        let spanish = rows(false);
        let english = rows(true);
        assert_eq!(spanish.len(), 113);
        assert_eq!(english.len(), spanish.len());
        for (es, en) in spanish.iter().zip(&english) {
            assert_eq!((&es[0], &es[1], &es[4]), (&en[0], &en[1], &en[4]));
            assert_ne!(es[3], en[3], "{}", es[4]);
            assert_ne!(es[5], en[5], "{}", es[4]);
            assert_eq!(es[7].split('|').count(), en[7].split('|').count());
        }
        let pieces = spanish
            .iter()
            .filter(|row| row[0] == "0")
            .collect::<Vec<_>>();
        assert_eq!(pieces.len(), 52);
        assert_eq!(pieces[0][4], "clock-town-north-tree-piece-of-heart");
        assert_eq!(
            pieces
                .iter()
                .map(|row| &row[4])
                .collect::<HashSet<_>>()
                .len(),
            52
        );
        assert_eq!(
            pieces
                .iter()
                .map(|row| &row[8])
                .collect::<HashSet<_>>()
                .len(),
            9
        );
    }

    #[test]
    fn all_checks_have_one_requirement_record() {
        let report = analyze(br#"{"type":"2S2H_SAVE","version":7}"#).unwrap();
        let ids: HashSet<_> = report
            .effective
            .checks
            .iter()
            .map(|check| check.rule.id)
            .chain(
                report
                    .effective
                    .progress
                    .checks
                    .iter()
                    .map(|check| check.rule.id),
            )
            .collect();
        let mut seen = HashSet::new();
        for line in REQUIREMENTS.lines() {
            let (id, _) = line.split_once('|').unwrap();
            let (text, art) = requirements(id).unwrap();
            assert!(!text.trim().is_empty() && !line.contains('\t'), "{id}");
            assert!(seen.insert(id), "{id}");
            assert!(art.split(',').count() <= 3, "{id}");
            assert!(
                art.bytes().all(|b| b.is_ascii_lowercase()
                    || b.is_ascii_digit()
                    || b == b'-'
                    || b == b','),
                "{id}"
            );
        }
        assert_eq!(seen, ids);
        let progress_ids: HashSet<_> = report
            .effective
            .progress
            .checks
            .iter()
            .map(|check| check.rule.id)
            .collect();
        seen.clear();
        for line in TRACKED_REQUIREMENTS.lines() {
            let (id, entries) = line.split_once('|').unwrap();
            assert!(ids.contains(id) && seen.insert(id), "{id}");
            assert!((1..=7).contains(&entries.split('|').count()), "{id}");
            for item in entries.split('|') {
                let (rule, label) = item.split_once('=').unwrap();
                assert!(!label.trim().is_empty() && !label.contains('\t'), "{id}");
                assert!(
                    rule == "?"
                        || progress_ids.contains(rule)
                        || rule
                            .strip_prefix("rupees:")
                            .and_then(|n| n.parse::<u16>().ok())
                            .is_some(),
                    "{rule}"
                );
            }
        }
    }

    #[test]
    fn bomb_bag_requirements_use_the_effective_wallet_and_equipment() {
        let mut items = vec![0xff; 36];
        items[35] = 0x33;
        let mut save = json!({"type": "2S2H_SAVE", "version": 7, "newCycleSave": {"save": {
            "isOwlSave": 0,
            "shipSaveInfo": {"fileCreatedAt": 1, "saveType": 0},
            "saveInfo": {
                "playerData": {"newf": b"ZELDA3", "threeDayResetCount": 0, "rupees": 199},
                "inventory": {"items": items, "upgrades": 2 << 3}
            }
        }}});
        let get_requirements = |fixture: &Value| {
            let mut out = String::new();
            render_report(&mut out, &serde_json::to_vec(fixture).unwrap(), false);
            out.lines()
                .find_map(|line| {
                    let fields: Vec<_> = line.split('\t').collect();
                    (fields.get(4) == Some(&"bomb-bag-40")).then(|| fields[7].to_owned())
                })
                .unwrap()
        };
        assert_eq!(
            get_requirements(&save),
            "+Bolsa de 30 bombas|+Máscara Goron|-200 rupias en la cartera (llevas 199)"
        );
        save["newCycleSave"]["save"]["saveInfo"]["playerData"]["rupees"] = json!(200);
        save["newCycleSave"]["save"]["saveInfo"]["inventory"]["upgrades"] = json!(3 << 3);
        assert_eq!(
            get_requirements(&save),
            "+Bolsa de 30 bombas|+Máscara Goron|+200 rupias en la cartera (llevas 200)"
        );
        save["newCycleSave"]["save"]["saveInfo"]["playerData"]["rupees"] = Value::Null;
        save["newCycleSave"]["save"]["saveInfo"]["inventory"]["items"][35] = json!(0xff);
        assert_eq!(
            get_requirements(&save),
            "+Bolsa de 30 bombas|-Máscara Goron|?200 rupias en la cartera"
        );
        save["owlSave"] = json!({});
        assert_eq!(
            get_requirements(&save),
            "?Bolsa de 30 bombas|?Máscara Goron|?200 rupias en la cartera"
        );
    }
}
