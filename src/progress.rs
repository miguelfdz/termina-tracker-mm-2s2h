use serde::Serialize;

use crate::catalog::Field;
use crate::evaluation::{Counts, State};
use crate::parser::{Issue, number, raw_word};
use serde_json::Value;

#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Category {
    Song,
    Mask,
    Bottle,
    Equipment,
    Fairy,
    SpiderHouse,
}

#[derive(Clone, Copy, Serialize)]
#[serde(tag = "field")]
enum Evidence {
    #[serde(rename = "inventory.questItems")]
    Song { mask: u32 },
    #[serde(rename = "inventory.items")]
    InventoryItem { slot: usize, item: u8 },
    #[serde(rename = "reward_flag")]
    RewardFlag {
        word: Field,
        index: usize,
        mask: u32,
    },
    #[serde(rename = "inventory.upgrades")]
    Upgrade { shift: u8, mask: u8, minimum: u8 },
    #[serde(rename = "equips.equipment")]
    Equipped { shift: u8, value: u8 },
    #[serde(rename = "playerData")]
    PlayerFlag { key: &'static str },
}

#[derive(Serialize)]
pub struct ProgressRule {
    pub id: &'static str,
    pub name: &'static str,
    pub category: Category,
    evidence: Evidence,
}

macro_rules! song {
    ($id:literal, $name:literal, $bit:literal) => {
        ProgressRule {
            id: $id,
            name: $name,
            category: Category::Song,
            evidence: Evidence::Song { mask: 1 << $bit },
        }
    };
}

macro_rules! mask {
    ($id:literal, $name:literal, $slot:literal, $item:literal) => {
        ProgressRule {
            id: $id,
            name: $name,
            category: Category::Mask,
            evidence: Evidence::InventoryItem {
                slot: $slot,
                item: $item,
            },
        }
    };
}

macro_rules! bottle {
    ($id:literal, $name:literal, $field:ident, $index:literal, $mask:literal) => {
        ProgressRule {
            id: $id,
            name: $name,
            category: Category::Bottle,
            evidence: Evidence::RewardFlag {
                word: Field::$field,
                index: $index,
                mask: $mask,
            },
        }
    };
}

const fn rule(
    id: &'static str,
    name: &'static str,
    category: Category,
    evidence: Evidence,
) -> ProgressRule {
    ProgressRule {
        id,
        name,
        category,
        evidence,
    }
}

const fn flag(index: usize, mask: u32) -> Evidence {
    Evidence::RewardFlag {
        word: Field::Week,
        index,
        mask,
    }
}

const fn bomb_bag(minimum: u8) -> Evidence {
    Evidence::Upgrade {
        shift: 3,
        mask: 7,
        minimum,
    }
}

static RULES: &[ProgressRule] = &[
    song!("sonata-of-awakening", "Sonata of Awakening", 6),
    song!("goron-lullaby", "Goron Lullaby", 7),
    song!("new-wave-bossa-nova", "New Wave Bossa Nova", 8),
    song!("elegy-of-emptiness", "Elegy of Emptiness", 9),
    song!("oath-to-order", "Oath to Order", 10),
    song!("song-of-time", "Song of Time", 12),
    song!("song-of-healing", "Song of Healing", 13),
    song!("eponas-song", "Epona's Song", 14),
    song!("song-of-soaring", "Song of Soaring", 15),
    song!("song-of-storms", "Song of Storms", 16),
    mask!("postmans-hat", "Postman's Hat", 24, 0x3E),
    mask!("all-night-mask", "All-Night Mask", 25, 0x38),
    mask!("blast-mask", "Blast Mask", 26, 0x47),
    mask!("stone-mask", "Stone Mask", 27, 0x45),
    mask!("great-fairys-mask", "Great Fairy's Mask", 28, 0x40),
    mask!("deku-mask", "Deku Mask", 29, 0x32),
    mask!("keaton-mask", "Keaton Mask", 30, 0x3A),
    mask!("bremen-mask", "Bremen Mask", 31, 0x46),
    mask!("bunny-hood", "Bunny Hood", 32, 0x39),
    mask!("don-geros-mask", "Don Gero's Mask", 33, 0x42),
    mask!("mask-of-scents", "Mask of Scents", 34, 0x48),
    mask!("goron-mask", "Goron Mask", 35, 0x33),
    mask!("romanis-mask", "Romani's Mask", 36, 0x3C),
    mask!("circus-leaders-mask", "Circus Leader's Mask", 37, 0x3D),
    mask!("kafeis-mask", "Kafei's Mask", 38, 0x37),
    mask!("couples-mask", "Couple's Mask", 39, 0x3F),
    mask!("mask-of-truth", "Mask of Truth", 40, 0x36),
    mask!("zora-mask", "Zora Mask", 41, 0x34),
    mask!("kamaros-mask", "Kamaro's Mask", 42, 0x43),
    mask!("gibdo-mask", "Gibdo Mask", 43, 0x41),
    mask!("garos-mask", "Garo's Mask", 44, 0x3B),
    mask!("captains-hat", "Captain's Hat", 45, 0x44),
    mask!("giants-mask", "Giant's Mask", 46, 0x49),
    mask!("fierce-deitys-mask", "Fierce Deity's Mask", 47, 0x35),
    bottle!("kotakes-bottle", "Botella de Kotake", Week, 12, 0x10),
    bottle!("romanis-bottle", "Botella de Romani", Week, 22, 0x02),
    bottle!(
        "beaver-race-bottle",
        "Botella de Beaver Brothers",
        Week,
        23,
        0x80
    ),
    bottle!(
        "goron-race-bottle",
        "Botella de la carrera Goron",
        Week,
        41,
        0x08
    ),
    bottle!(
        "madame-aromas-bottle",
        "Botella de Madame Aroma",
        Week,
        57,
        0x08
    ),
    bottle!(
        "dampes-bottle",
        "Botella de Dampé",
        Collectible,
        48,
        0x8000_0000
    ),
    rule(
        "woodfall-bow",
        "Arco de Woodfall y carcaj base",
        Category::Equipment,
        Evidence::Upgrade {
            shift: 0,
            mask: 7,
            minimum: 1,
        },
    ),
    rule(
        "swamp-gallery-quiver",
        "Carcaj de Swamp Shooting Gallery",
        Category::Equipment,
        flag(59, 0x10),
    ),
    rule(
        "town-gallery-quiver",
        "Carcaj de Town Shooting Gallery",
        Category::Equipment,
        flag(59, 0x20),
    ),
    rule(
        "bank-wallet",
        "Cartera del banco de Clock Town",
        Category::Equipment,
        flag(10, 0x08),
    ),
    rule(
        "bomb-bag-20",
        "Bolsa de 20 bombas",
        Category::Equipment,
        bomb_bag(1),
    ),
    rule(
        "bomb-bag-30",
        "Bolsa de 30 bombas",
        Category::Equipment,
        bomb_bag(2),
    ),
    rule(
        "bomb-bag-40",
        "Bolsa de 40 bombas",
        Category::Equipment,
        bomb_bag(3),
    ),
    rule(
        "gilded-sword",
        "Gilded Sword",
        Category::Equipment,
        Evidence::Equipped { shift: 0, value: 3 },
    ),
    rule(
        "mirror-shield",
        "Mirror Shield",
        Category::Equipment,
        Evidence::Equipped { shift: 4, value: 2 },
    ),
    rule(
        "clock-town-fairy-magic",
        "Magia de la Gran Hada de Clock Town",
        Category::Fairy,
        Evidence::PlayerFlag {
            key: "isMagicAcquired",
        },
    ),
    rule(
        "clock-town-fairy-mask",
        "Great Fairy's Mask de Clock Town",
        Category::Fairy,
        Evidence::InventoryItem {
            slot: 28,
            item: 0x40,
        },
    ),
    rule(
        "woodfall-fairy-spin",
        "Gran giro de Woodfall",
        Category::Fairy,
        flag(23, 0x02),
    ),
    rule(
        "snowhead-fairy-magic",
        "Magia doble de Snowhead",
        Category::Fairy,
        Evidence::PlayerFlag {
            key: "isDoubleMagicAcquired",
        },
    ),
    rule(
        "great-bay-fairy-defense",
        "Defensa doble de Great Bay",
        Category::Fairy,
        Evidence::PlayerFlag {
            key: "doubleDefense",
        },
    ),
    rule(
        "ikana-fairy-sword",
        "Great Fairy's Sword de Ikana",
        Category::Fairy,
        Evidence::InventoryItem {
            slot: 16,
            item: 0x10,
        },
    ),
    rule(
        "swamp-spider-house-reward",
        "Mask of Truth de Swamp Spider House",
        Category::SpiderHouse,
        Evidence::InventoryItem {
            slot: 40,
            item: 0x36,
        },
    ),
    rule(
        "ocean-spider-house-wallet",
        "Cartera de Oceanside Spider House",
        Category::SpiderHouse,
        flag(13, 0x40),
    ),
];

#[derive(Clone, Serialize)]
pub struct ProgressCheck {
    pub rule: &'static ProgressRule,
    pub state: State,
    pub raw: Option<u32>,
    pub issue: Option<Issue>,
}

impl ProgressCheck {
    fn read(rule: &'static ProgressRule, info: Result<&Value, Issue>) -> Self {
        let word = info.and_then(|info| {
            match rule.evidence {
                Evidence::Song { .. } => number(&info["inventory"]["questItems"]),
                Evidence::InventoryItem { slot, .. } => {
                    number::<u8>(&info["inventory"]["items"][slot]).map(u32::from)
                }
                Evidence::RewardFlag { word, index, .. } => raw_word(info, word, index),
                Evidence::Upgrade { .. } => number(&info["inventory"]["upgrades"]),
                Evidence::Equipped { .. } => {
                    number::<u16>(&info["equips"]["equipment"]).map(u32::from)
                }
                Evidence::PlayerFlag { key } => {
                    number::<u8>(&info["playerData"][key]).map(u32::from)
                }
            }
            .ok_or(Issue::MissingOrInvalidFlag)
        });
        let mut check = Self {
            rule,
            raw: word.ok(),
            state: State::Unknown,
            issue: word.err(),
        };
        let Ok(value) = word else { return check };
        check.state = match rule.evidence {
            Evidence::InventoryItem { item, .. } if value == u32::from(item) => State::Collected,
            Evidence::InventoryItem { item: 0x10, .. } if value == 0xFF => {
                check.check_theft(info, 0x10)
            }
            Evidence::InventoryItem { .. } if value == 0xFF => State::Missing,
            Evidence::InventoryItem { .. } => {
                check.mark_unknown(Issue::MissingOrInvalidFlag);
                State::Unknown
            }
            Evidence::Song { mask } | Evidence::RewardFlag { mask, .. } if value & mask != 0 => {
                State::Collected
            }
            Evidence::PlayerFlag { .. } => check.tier(value, 1, 1),
            Evidence::Upgrade {
                shift,
                mask,
                minimum,
            } => check.tier((value >> shift) & u32::from(mask), minimum, 3),
            Evidence::Equipped {
                shift: 0,
                value: target,
            } => {
                let tier = value & 0xF;
                if tier < u32::from(target) {
                    check.check_theft(info, 0x4F)
                } else {
                    check.tier(tier, target, 3)
                }
            }
            Evidence::Equipped {
                shift,
                value: target,
            } => check.tier((value >> shift) & 0xF, target, 2),
            _ => State::Missing,
        };
        if matches!(rule.evidence, Evidence::InventoryItem { item: 0x35, .. }) && value == 0x35 {
            match info.ok().and_then(|info| raw_word(info, Field::Week, 84)) {
                Some(week) if week & 0x20 == 0 => {}
                Some(_) => check.mark_unknown(Issue::TemporaryReward),
                None => check.mark_unknown(Issue::MissingOrInvalidFlag),
            }
        }
        check
    }

    fn mark_unknown(&mut self, issue: Issue) {
        self.state = State::Unknown;
        self.issue = Some(issue);
    }

    fn tier(&mut self, value: u32, minimum: u8, maximum: u8) -> State {
        if value > u32::from(maximum) {
            self.mark_unknown(Issue::MissingOrInvalidFlag);
            State::Unknown
        } else if value >= u32::from(minimum) {
            State::Collected
        } else {
            State::Missing
        }
    }

    fn check_theft(&mut self, info: Result<&Value, Issue>, item: u8) -> State {
        match info.ok().and_then(stolen_items) {
            Some(items) if items.contains(&item) => State::Collected,
            Some(_) => State::Missing,
            None => {
                self.mark_unknown(Issue::MissingOrInvalidFlag);
                State::Unknown
            }
        }
    }
}

fn stolen_items(info: &Value) -> Option<[u8; 2]> {
    let word: u32 = number(&info["stolenItems"])?;
    let [_, _, second, first] = word.to_le_bytes();
    Some([first, second])
}

#[derive(Clone, Copy, Serialize)]
pub struct BottleInventory {
    pub held: usize,
    pub stolen: usize,
}

impl BottleInventory {
    fn read(info: &Value) -> Option<Self> {
        let mut held = 0;
        for slot in 0x12..=0x17 {
            match number::<u8>(&info["inventory"]["items"][slot])? {
                0x12..=0x27 => held += 1,
                0xFF => {}
                _ => return None,
            }
        }
        let stolen = stolen_items(info)?
            .into_iter()
            .filter(|item| *item == 0x12)
            .count();
        Some(Self { held, stolen })
    }
}

#[derive(Clone, Serialize)]
pub struct Progress {
    pub checks: Vec<ProgressCheck>,
    pub bottle_inventory: Option<BottleInventory>,
    pub spider_tokens: SpiderTokens,
}

#[derive(Clone, Copy, Default, Serialize)]
pub struct SpiderTokens {
    pub swamp: Option<u16>,
    pub oceanside: Option<u16>,
}

impl SpiderTokens {
    fn read(info: &Value) -> Option<Self> {
        let word: u32 = number(&info["skullTokenCount"])?;
        let swamp = (word >> 16) as u16;
        let oceanside = word as u16;
        Some(Self {
            swamp: (swamp <= 30).then_some(swamp),
            oceanside: (oceanside <= 30).then_some(oceanside),
        })
    }
}

impl Progress {
    pub(crate) fn read(info: Result<&Value, Issue>) -> Self {
        let mut progress = Self {
            checks: RULES
                .iter()
                .map(|rule| ProgressCheck::read(rule, info))
                .collect(),
            bottle_inventory: info.ok().and_then(BottleInventory::read),
            spider_tokens: info.ok().and_then(SpiderTokens::read).unwrap_or_default(),
        };
        let bottles = progress.counts(Category::Bottle);
        if let Some(inventory) = progress.bottle_inventory {
            let total = inventory.held + inventory.stolen;
            if !(bottles.collected..=bottles.collected + bottles.unknown).contains(&total) {
                for check in progress
                    .checks
                    .iter_mut()
                    .filter(|check| check.rule.category == Category::Bottle)
                {
                    check.mark_unknown(Issue::BottleEvidenceConflict);
                }
            }
        }
        if let Some(upgrades) = info
            .ok()
            .and_then(|info| number::<u32>(&info["inventory"]["upgrades"]))
        {
            let quiver = upgrades & 7;
            if quiver <= 3 {
                progress.reconcile_tier(
                    quiver.saturating_sub(1),
                    ["swamp-gallery-quiver", "town-gallery-quiver"],
                );
            }
            let wallet = (upgrades >> 12) & 3;
            if wallet <= 2 {
                progress.reconcile_tier(wallet, ["bank-wallet", "ocean-spider-house-wallet"]);
            }
        }
        progress
    }

    fn reconcile_tier(&mut self, tier: u32, ids: [&str; 2]) {
        let related = |check: &&ProgressCheck| ids.contains(&check.rule.id);
        let states = self.checks.iter().filter(related).map(|check| check.state);
        let minimum = states
            .clone()
            .filter(|state| *state == State::Collected)
            .count();
        let maximum = states.filter(|state| *state != State::Missing).count();
        if !(minimum..=maximum).contains(&(tier as usize)) {
            for check in self
                .checks
                .iter_mut()
                .filter(|check| ids.contains(&check.rule.id))
            {
                check.mark_unknown(Issue::UpgradeEvidenceConflict);
            }
        }
    }

    pub fn counts(&self, category: Category) -> Counts {
        let mut counts = Counts::default();
        for check in self
            .checks
            .iter()
            .filter(|check| check.rule.category == category)
        {
            match check.state {
                State::Collected => counts.collected += 1,
                State::Missing => counts.missing += 1,
                State::Unknown => counts.unknown += 1,
            }
        }
        counts
    }

    pub(crate) fn effective(&self, older: Option<&Self>, conflict: Option<Issue>) -> Self {
        let mut progress = self.clone();
        if let Some(issue) = conflict {
            for check in &mut progress.checks {
                check.mark_unknown(issue);
            }
            progress.bottle_inventory = None;
            progress.spider_tokens = SpiderTokens::default();
        } else if let Some(older) = older {
            for (base, active) in older.checks.iter().zip(&mut progress.checks) {
                if base.state == State::Collected && active.state == State::Missing {
                    active.mark_unknown(Issue::PersistentFlagRegression);
                }
            }
        }
        progress
    }
}
