use std::fs::read_to_string;

use crate::{
    ical::{Calendar, CalendarIterated},
    json::{EventType, Fittable},
};

pub mod ical;
pub mod json;

fn main() {
    let data = read_to_string("data/cached/fittable.json").unwrap();
    let data: Fittable = serde_json::from_str(&data).unwrap();

    let cal = Calendar::from(data);

    let cal = CalendarIterated {
        events: cal
            .events
            .iter()
            .filter(|e| e.event_type == EventType::Lecture),
        calendar: &cal,
    };

    println!("{cal}");
}
