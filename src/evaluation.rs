use serde::Serialize;
use serde_json::Value;

use crate::catalog::{PC_REVISION, RULES, Reward, Rule, SWITCH_REVISION};
use crate::parser::{Issue, Slot, Snapshot, UniqueJson, inspect, number, raw};
use crate::progress::Progress;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum State {
    Collected,
    Missing,
    Unknown,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            Self::Collected => "recolectado",
            Self::Missing => "pendiente",
            Self::Unknown => "indeterminado",
        }
    }
}

#[derive(Clone, Serialize)]
pub struct Check {
    pub rule: &'static Rule,
    pub state: State,
    pub raw: Option<u32>,
    pub issue: Option<Issue>,
}

impl Check {
    fn evaluate(rule: &'static Rule, info: Result<&Value, Issue>) -> Self {
        let result = info.and_then(|info| raw(info, rule).ok_or(Issue::MissingOrInvalidFlag));
        let mut check = Self {
            rule,
            state: State::Unknown,
            raw: result.ok(),
            issue: result.err(),
        };
        if let Some(word) = check.raw {
            check.state = if word & rule.mask == 0 {
                State::Missing
            } else {
                State::Collected
            };
        }
        check
    }

    fn mark_unknown(&mut self, issue: Issue) {
        self.state = State::Unknown;
        self.issue = Some(issue);
    }
}

#[derive(Default, Serialize)]
pub struct Counts {
    pub collected: usize,
    pub missing: usize,
    pub unknown: usize,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthStatus {
    Matches,
    Disagrees,
    Indeterminate,
}

#[derive(Serialize)]
pub struct Health {
    pub status: HealthStatus,
    pub observed_capacity_units: Option<i16>,
    pub observed_piece_remainder: Option<u32>,
    pub expected_capacity_units: Option<usize>,
    pub expected_piece_remainder: Option<usize>,
}

#[derive(Serialize)]
pub struct Summary {
    pub slot: Slot,
    pub issue: Option<Issue>,
    pub reset_count: Option<u16>,
    pub checks: Vec<Check>,
    pub pieces: Counts,
    pub containers: Counts,
    pub health: Health,
    pub progress: Progress,
}

impl Summary {
    fn new(
        snapshot: &Snapshot<'_>,
        issue: Option<Issue>,
        checks: Vec<Check>,
        progress: Progress,
    ) -> Self {
        let mut pieces = Counts::default();
        let mut containers = Counts::default();
        for check in &checks {
            let counts = match check.rule.reward {
                Reward::Piece => &mut pieces,
                Reward::Container => &mut containers,
            };
            match check.state {
                State::Collected => counts.collected += 1,
                State::Missing => counts.missing += 1,
                State::Unknown => counts.unknown += 1,
            }
        }
        let info = snapshot.info.ok();
        let capacity = info
            .and_then(|info| i16::try_from(info["playerData"]["healthCapacity"].as_i64()?).ok());
        let remainder = info
            .and_then(|info| number::<u32>(&info["inventory"]["questItems"]))
            .map(|quest| quest >> 28);
        let complete = pieces.unknown == 0 && containers.unknown == 0;
        let expected_capacity =
            complete.then_some(16 * (3 + containers.collected + pieces.collected / 4));
        let expected_remainder = (pieces.unknown == 0).then_some(pieces.collected % 4);
        let max_pieces = pieces.collected + pieces.unknown;
        let max_containers = containers.collected + containers.unknown;
        let compatible = (pieces.collected..=max_pieces).any(|piece_count| {
            remainder.is_none_or(|value| piece_count % 4 == value as usize)
                && (containers.collected..=max_containers).any(|container_count| {
                    let units = 16 * (3 + container_count + piece_count / 4);
                    capacity.is_none_or(|value| usize::try_from(value) == Ok(units))
                })
        });
        let status = if !compatible {
            HealthStatus::Disagrees
        } else if complete && capacity.is_some() && remainder.is_some() {
            HealthStatus::Matches
        } else {
            HealthStatus::Indeterminate
        };
        Self {
            slot: snapshot.slot,
            issue,
            reset_count: info.and_then(|info| number(&info["playerData"]["threeDayResetCount"])),
            checks,
            pieces,
            containers,
            progress,
            health: Health {
                status,
                observed_capacity_units: capacity,
                observed_piece_remainder: remainder,
                expected_capacity_units: expected_capacity,
                expected_piece_remainder: expected_remainder,
            },
        }
    }

    fn inspect(snapshot: &Snapshot<'_>) -> Self {
        let checks = RULES
            .iter()
            .map(|rule| Check::evaluate(rule, snapshot.info))
            .collect();
        Self::new(
            snapshot,
            snapshot.info.err(),
            checks,
            Progress::read(snapshot.info),
        )
    }
}

#[derive(Serialize)]
pub struct Report {
    pub format_supported: bool,
    pub pc_reference: &'static str,
    pub switch_reference: &'static str,
    pub new_cycle: Summary,
    pub owl: Summary,
    pub effective: Summary,
}

/// Reads only the exact vanilla v7 fields used by the detector.
pub fn analyze(bytes: &[u8]) -> Result<Report, serde_json::Error> {
    let UniqueJson(root) = serde_json::from_slice(bytes)?;
    let supported =
        root["type"].as_str() == Some("2S2H_SAVE") && root["version"].as_u64() == Some(7);
    let cycle_snapshot = inspect(&root, Slot::NewCycle, supported);
    let owl_snapshot = inspect(&root, Slot::Owl, supported);
    let new_cycle = Summary::inspect(&cycle_snapshot);
    let owl = Summary::inspect(&owl_snapshot);
    let has_owl = root.get(Slot::Owl.key()).is_some();
    let (snapshot, authority) = if has_owl {
        (&owl_snapshot, &owl)
    } else {
        (&cycle_snapshot, &new_cycle)
    };
    let cycles_conflict = matches!(
        (new_cycle.reset_count, owl.reset_count),
        (Some(cycle), Some(owl)) if cycle != owl
    );
    let identity_conflict = matches!(
        (cycle_snapshot.creation_time, owl_snapshot.creation_time),
        (Some(base), Some(active)) if base != 0 && active != 0 && base != active
    );
    let mut checks = authority.checks.clone();
    let mut issue = authority.issue;
    // File select verifies the base slot before using an owl snapshot (z_sram_NES.c).
    let authority_issue =
        if has_owl && (owl_snapshot.info.is_err() || cycle_snapshot.info.is_err()) && supported {
            Some(Issue::UnconfirmedAuthority)
        } else if identity_conflict {
            Some(Issue::SnapshotIdentityConflict)
        } else if cycles_conflict {
            Some(Issue::CycleConflict)
        } else {
            None
        };
    if let Some(conflict) = authority_issue {
        issue = Some(conflict);
        for check in &mut checks {
            check.mark_unknown(conflict);
        }
    } else if has_owl {
        for (older, active) in new_cycle.checks.iter().zip(&mut checks) {
            if active.rule.survives_song_of_time
                && older.state == State::Collected
                && active.state == State::Missing
            {
                active.mark_unknown(Issue::PersistentFlagRegression);
            }
        }
    }
    let progress = authority
        .progress
        .effective(has_owl.then_some(&new_cycle.progress), authority_issue);
    let effective = Summary::new(snapshot, issue, checks, progress);
    Ok(Report {
        format_supported: supported,
        pc_reference: PC_REVISION,
        switch_reference: SWITCH_REVISION,
        new_cycle,
        owl,
        effective,
    })
}
