use serde::de::{self, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::Value;

use crate::catalog::{Field, Rule};

// JSON objects produced by SaveManager have unique keys. Reject ambiguous inputs
// before converting them into a Value, whose normal parser accepts the last key.
pub(crate) struct UniqueJson(pub Value);

impl<'de> Deserialize<'de> for UniqueJson {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(UniqueVisitor).map(Self)
    }
}

struct UniqueVisitor;

impl<'de> Visitor<'de> for UniqueVisitor {
    type Value = Value;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("JSON with unique object keys")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Value, M::Error> {
        let mut object = serde_json::Map::new();
        while let Some((key, UniqueJson(value))) = map.next_entry::<String, UniqueJson>()? {
            if object.insert(key, value).is_some() {
                return Err(de::Error::custom("duplicate JSON object key"));
            }
        }
        Ok(Value::Object(object))
    }

    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> Result<Value, S::Error> {
        let mut values = Vec::new();
        while let Some(UniqueJson(value)) = seq.next_element()? {
            values.push(value);
        }
        Ok(Value::Array(values))
    }

    fn visit_unit<E: de::Error>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_bool<E: de::Error>(self, value: bool) -> Result<Value, E> {
        Ok(value.into())
    }
    fn visit_str<E: de::Error>(self, value: &str) -> Result<Value, E> {
        Ok(value.into())
    }
    fn visit_i64<E: de::Error>(self, value: i64) -> Result<Value, E> {
        Ok(value.into())
    }
    fn visit_u64<E: de::Error>(self, value: u64) -> Result<Value, E> {
        Ok(value.into())
    }
    fn visit_f64<E: de::Error>(self, value: f64) -> Result<Value, E> {
        Ok(value.into())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Issue {
    UnsupportedFormat,
    MissingSnapshot,
    InvalidSnapshot,
    UnsupportedSaveType,
    MissingOrInvalidFlag,
    UnconfirmedAuthority,
    PersistentFlagRegression,
    CycleConflict,
    SnapshotIdentityConflict,
    TemporaryReward,
    BottleEvidenceConflict,
    UpgradeEvidenceConflict,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub enum Slot {
    #[serde(rename = "newCycleSave")]
    NewCycle,
    #[serde(rename = "owlSave")]
    Owl,
}

impl Slot {
    pub fn key(self) -> &'static str {
        match self {
            Self::NewCycle => "newCycleSave",
            Self::Owl => "owlSave",
        }
    }
}

pub(crate) struct Snapshot<'a> {
    pub slot: Slot,
    pub info: Result<&'a Value, Issue>,
    pub creation_time: Option<u64>,
}

pub(crate) fn inspect(root: &Value, slot: Slot, supported: bool) -> Snapshot<'_> {
    let info = (|| {
        if !supported {
            return Err(Issue::UnsupportedFormat);
        }
        let snapshot = root.get(slot.key()).ok_or(Issue::MissingSnapshot)?;
        let save = &snapshot["save"];
        if save["isOwlSave"].as_u64() != Some(u64::from(slot == Slot::Owl))
            || !save["saveInfo"].is_object()
            || number::<u16>(&save["saveInfo"]["playerData"]["threeDayResetCount"]).is_none()
            || save["shipSaveInfo"]["fileCreatedAt"].as_u64().is_none()
            || (slot == Slot::Owl && !valid_owl_context(snapshot))
            || save["saveInfo"]["playerData"]["newf"]
                .as_array()
                .is_none_or(|signature| {
                    signature.len() != 6
                        || !signature
                            .iter()
                            .zip(b"ZELDA3")
                            .all(|(byte, expected)| number::<u8>(byte) == Some(*expected))
                })
        {
            return Err(Issue::InvalidSnapshot);
        }
        if save["shipSaveInfo"]["saveType"].as_u64() != Some(0) {
            return Err(Issue::UnsupportedSaveType);
        }
        Ok(&save["saveInfo"])
    })();
    let creation_time = info
        .ok()
        .and_then(|_| root[slot.key()]["save"]["shipSaveInfo"]["fileCreatedAt"].as_u64());
    Snapshot {
        slot,
        info,
        creation_time,
    }
}

fn valid_array(value: &Value, len: usize, valid: impl Fn(&Value) -> bool) -> bool {
    value
        .as_array()
        .is_some_and(|items| items.len() == len && items.iter().all(valid))
}

// SaveContext wrapper fields required by BenJsonConversions.hpp and z64save.h.
fn valid_owl_context(value: &Value) -> bool {
    let byte = |value: &Value| number::<u8>(value).is_some();
    valid_array(&value["eventInf"], 8, byte)
        && valid_array(&value["pictoPhotoI5"], 160 * 112 * 5 / 8, byte)
        && valid_array(&value["bottleTimerStates"], 6, byte)
        && ["unk_1014", "bButtonStatus"]
            .iter()
            .all(|key| byte(&value[*key]))
        && number::<u16>(&value["jinxTimer"]).is_some()
        && value["rupeeAccumulator"]
            .as_i64()
            .is_some_and(|n| i16::try_from(n).is_ok())
        && [
            "bottleTimerStartOsTimes",
            "bottleTimerPausedOsTimes",
            "bottleTimerTimeLimits",
            "bottleTimerCurTimes",
        ]
        .iter()
        .all(|key| valid_array(&value[*key], 6, |entry| entry.as_u64().is_some()))
}

pub(crate) fn number<T: TryFrom<u64>>(value: &Value) -> Option<T> {
    T::try_from(value.as_u64()?).ok()
}

pub(crate) fn raw(info: &Value, rule: &Rule) -> Option<u32> {
    raw_word(info, rule.field, rule.index)
}

pub(crate) fn raw_word(info: &Value, field: Field, index: usize) -> Option<u32> {
    match field {
        Field::Week => number::<u8>(&info["weekEventReg"][index]).map(u32::from),
        Field::Collectible => number(&info["permanentSceneFlags"][index]["collectible"]),
        Field::Switch0 => number(&info["permanentSceneFlags"][index]["switch0"]),
    }
}
