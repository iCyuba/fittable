use std::{
    collections::BTreeMap,
    ops::{Index, IndexMut},
};

use strum::EnumCount;

use crate::json::EventType;

#[derive(Debug, Clone, Copy, Default)]
pub struct EventTypeQuery([bool; EventType::COUNT]);

pub type EventTypeMap = BTreeMap<EventType, Option<bool>>;

impl Index<EventType> for EventTypeQuery {
    type Output = bool;

    fn index(&self, index: EventType) -> &Self::Output {
        &self.0[index as usize]
    }
}

impl IndexMut<EventType> for EventTypeQuery {
    fn index_mut(&mut self, index: EventType) -> &mut Self::Output {
        &mut self.0[index as usize]
    }
}

impl From<EventTypeMap> for EventTypeQuery {
    fn from(map: EventTypeMap) -> Self {
        let mut base = Self(if map.values().all(|q| matches!(q, Some(false))) {
            [true; _]
        } else {
            [false; _]
        });

        for (typ, val) in map {
            base[typ] = val.unwrap_or(true);
        }

        base
    }
}
