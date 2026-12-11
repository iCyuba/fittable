use std::fmt::Display;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use strum::{Display, EnumCount, EnumIter};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Fittable {
    pub events: Vec<Event>,
    pub meta: Meta,
    pub linked: Linked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Event {
    pub id: Option<i64>,
    pub name: Option<Name>,
    pub note: Option<Name>,
    pub sequence_number: Option<i64>,
    pub starts_at: DateTime<Utc>,
    pub ends_at: DateTime<Utc>,
    pub deleted: bool,
    pub capacity: i64,
    pub occupied: i64,
    pub event_type: EventType,
    pub parallel: String,
    pub original_data: OriginalData,
    pub links: Links,
}

#[derive(
    Debug,
    Clone,
    Copy,
    PartialEq,
    Eq,
    PartialOrd,
    Ord,
    Serialize,
    Deserialize,
    Display,
    EnumIter,
    EnumCount,
)]
#[serde(rename_all = "snake_case")]
pub enum EventType {
    #[strum(to_string = "Přednáška")]
    Lecture,
    #[strum(to_string = "Cvičení")]
    Tutorial,
    #[strum(to_string = "Laboratoř")]
    Laboratory,
    #[strum(to_string = "Zkouška")]
    Exam,
    #[strum(to_string = "Zápočtový test")]
    Assessment,
    #[strum(to_string = "Jednorázová akce")]
    CourseEvent,
    #[strum(to_string = "Omezení učitele")]
    TeacherTimetableSlot,
    #[strum(to_string = "Ostatní")]
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Links {
    pub course: String,
    pub room: Option<String>,
    pub teachers: Vec<String>,
    pub applied_exceptions: Option<Vec<i64>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Name {
    pub cs: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OriginalData {
    starts_at: Option<String>,
    ends_at: Option<String>,
    room_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Linked {
    pub courses: Vec<CourseElement>,
    pub teachers: Vec<Teacher>,
    pub schedule_exceptions: Vec<ScheduleException>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CourseElement {
    pub id: String,
    pub name: Name,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScheduleException {
    pub id: i64,
    pub exception_type: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Teacher {
    pub id: String,
    pub full_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Meta {
    pub count: i64,
    pub limit: i64,
    pub offset: i64,
}

impl Display for Event {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if let Some(name) = &self.name {
            return write!(f, "{}", name.cs);
        }

        write!(f, "{} ", self.links.course)?;

        if let Some(seq) = self.sequence_number {
            write!(f, "{seq}. ")?;
        }

        write!(f, "{}", self.event_type)
    }
}

#[cfg(test)]
mod test {
    use crate::json::Fittable;

    #[test]
    fn parse_data() {
        let data = std::fs::read_to_string("./data/latest.json").unwrap();
        let data: Fittable = serde_json::from_str(&data).unwrap();

        dbg!(data);
    }
}
