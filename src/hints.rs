use crate::{State, Summary};
use serde::Serialize;

const HINTS: &str = include_str!("hints.txt");

#[derive(Serialize)]
pub struct Spoiler<'a> {
    pub id: &'a str,
    pub name: &'a str,
    pub instructions: &'static str,
}

pub fn pending(summary: &Summary) -> Vec<Spoiler<'_>> {
    summary
        .checks
        .iter()
        .map(|check| (check.rule.id, check.rule.name, check.state))
        .chain(
            summary
                .progress
                .checks
                .iter()
                .map(|check| (check.rule.id, check.rule.name, check.state)),
        )
        .filter(|(_, _, state)| *state == State::Missing)
        .filter_map(|(id, name, _)| {
            let instructions = hint(id)?;
            Some(Spoiler {
                id,
                name,
                instructions,
            })
        })
        .collect()
}

pub fn hint(id: &str) -> Option<&'static str> {
    HINTS
        .lines()
        .filter_map(|line| line.split_once('|'))
        .find_map(|(key, text)| (key == id).then_some(text))
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::HINTS;

    #[test]
    fn every_catalog_rule_has_exactly_one_hint() {
        let report = crate::analyze(br#"{"type":"2S2H_SAVE","version":7}"#).unwrap();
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
        let mut hint_ids = HashSet::new();
        for line in HINTS.lines() {
            let (id, text) = line.split_once('|').unwrap();
            assert!(!text.trim().is_empty(), "{id}");
            assert!(hint_ids.insert(id), "{id}");
        }
        assert_eq!(hint_ids, ids);
    }
}
