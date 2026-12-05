use std::fmt::Write;

use serde_json::Value;
use termina_tracker::{Category, State, Summary};

use crate::state_code;

const UNKNOWN: &str = "—";
const NAME_CODES: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz -.";

// SaveEditor::z2ASCII and SavePlayerData.playerName[8].
fn player_name(field: &Value) -> String {
    let Some(bytes) = field.as_array().filter(|bytes| bytes.len() == 8) else {
        return String::new();
    };
    let display: String = bytes
        .iter()
        .map(|byte| {
            byte.as_u64()
                .filter(|code| *code < NAME_CODES.len() as u64)
                .map_or('?', |code| char::from(NAME_CODES[code as usize]))
        })
        .collect();
    display.trim_end().to_owned()
}

fn day_label(day: &Value, english: bool) -> &'static str {
    let tr = |es, en| if english { en } else { es };
    match day.as_u64() {
        Some(0 | 1) => tr("Día 1", "Day 1"),
        Some(2) => tr("Día 2", "Day 2"),
        Some(3) => tr("Día final", "Final day"),
        Some(4) => tr("Día 4", "Day 4"),
        Some(_) => tr("Día extendido", "Extended day"),
        None => tr("Día indeterminado", "Day undetermined"),
    }
}

fn count(collected: usize, missing: usize, unknown: usize) -> String {
    if unknown > 0 {
        format!("{collected} +{unknown}?")
    } else {
        format!("{collected}/{}", collected + missing)
    }
}

pub fn effective_save(bytes: &[u8], summary: &Summary) -> Option<Value> {
    if summary.issue.is_some() {
        return None;
    }
    let mut root = serde_json::from_slice::<Value>(bytes).ok()?;
    let save = root.get_mut(summary.slot.key())?.get_mut("save")?;
    Some(save.take())
}

pub fn wallet_rupees(save: &Value) -> Option<u16> {
    save["saveInfo"]["playerData"]["rupees"]
        .as_i64()
        .and_then(|value| i16::try_from(value).ok())
        .and_then(|value| u16::try_from(value).ok())
}

pub fn render(out: &mut String, save: &Value, summary: &Summary, english: bool) {
    let info = &save["saveInfo"];
    let player = &info["playerData"];
    let inventory = &info["inventory"];
    let name = player_name(&player["playerName"]);
    let day = day_label(&save["day"], english);
    let hearts = summary
        .health
        .observed_capacity_units
        .filter(|units| (48..=320).contains(units) && units % 16 == 0)
        .map_or(0, |units| units / 16);
    let remainder = summary
        .health
        .observed_piece_remainder
        .filter(|value| *value <= 3)
        .map_or('?', |value| char::from(b'0' + value as u8));
    let remains: String = inventory["questItems"]
        .as_u64()
        .and_then(|bits| u32::try_from(bits).ok())
        .map_or_else(
            || "????".into(),
            |bits| {
                (0..4)
                    .map(|bit| if bits & (1 << bit) != 0 { '+' } else { '-' })
                    .collect()
            },
        );
    let rupees = wallet_rupees(save).map_or_else(|| UNKNOWN.into(), |n| n.to_string());
    let pieces = count(
        summary.pieces.collected,
        summary.pieces.missing,
        summary.pieces.unknown,
    );
    let stat = |category| {
        let counts = summary.progress.counts(category);
        count(counts.collected, counts.missing, counts.unknown)
    };
    let fairy_rewards: String = [
        "woodfall-fairy-spin",
        "snowhead-fairy-magic",
        "great-bay-fairy-defense",
        "ikana-fairy-sword",
    ]
    .into_iter()
    .map(|id| {
        state_code(
            summary
                .progress
                .checks
                .iter()
                .find(|check| check.rule.id == id)
                .map_or(State::Unknown, |check| check.state),
        )
    })
    .collect();
    let _ = writeln!(
        out,
        "PROFILE\t{name}\t{day}\t{hearts}\t{remainder}\t{rupees}\t{pieces}\t{}\t{}\t{remains}\t{fairy_rewards}",
        stat(Category::Mask),
        stat(Category::Bottle)
    );
}

#[cfg(test)]
mod tests {
    use super::{day_label, effective_save, player_name, render};
    use serde_json::{Value, json};
    use termina_tracker::analyze;

    #[test]
    fn profile_decodes_glyphs_and_day() {
        assert_eq!(
            player_name(&json!([35, 50, 40, 62, 0, 63, 64, 62])),
            "Zoe 0-."
        );
        assert_eq!(player_name(&json!(vec![62; 8])), "");
        assert_eq!(day_label(&json!(0), false), "Día 1");
        assert_eq!(day_label(&json!(2), false), "Día 2");
        assert_eq!(day_label(&json!(3), false), "Día final");
        assert_eq!(day_label(&Value::Null, false), "Día indeterminado");
    }

    #[test]
    fn temple_rewards_keep_their_states_when_cycle_counts_change() {
        let mut events = vec![0; 24];
        events[23] = 0x02;
        let mut items = vec![0xff; 17];
        items[16] = 0x10;
        let mut fixture = json!({
            "type": "2S2H_SAVE",
            "version": 7,
            "newCycleSave": {"save": {
                "isOwlSave": 0,
                "shipSaveInfo": {"fileCreatedAt": 1, "saveType": 0},
                "saveInfo": {
                    "playerData": {"newf": b"ZELDA3", "threeDayResetCount": 0, "doubleDefense": 0},
                    "weekEventReg": events,
                    "inventory": {"items": items}
                }
            }}
        });

        for count in [0, 15] {
            fixture["newCycleSave"]["save"]["saveInfo"]["inventory"]["strayFairies"] =
                json!(vec![count; 4]);
            let input = serde_json::to_vec(&fixture).unwrap();
            let report = analyze(&input).unwrap();
            let mut profile = String::new();
            let save = effective_save(&input, &report.effective).unwrap();
            render(&mut profile, &save, &report.effective, false);
            assert!(profile.ends_with("\t+?-+\n"), "{profile}");
        }
    }
}
