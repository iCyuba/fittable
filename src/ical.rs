use std::{collections::BTreeMap, fmt::Display};

use axum::{
    http::header,
    response::{IntoResponse, Response},
};
use chrono_tz::Europe::Prague;
use icalendar::{CalendarDateTime, Component, EventLike};

use crate::{
    json::{Event, Fittable},
    map::{Building, Coords},
};

pub struct Calendar {
    pub events: Vec<Event>,
    pub courses: BTreeMap<String, String>,
    pub teachers: BTreeMap<String, String>,
}

#[derive(Clone)]
pub struct CalendarIterated<'c, T>
where
    T: Iterator<Item = &'c Event>,
{
    pub events: T,
    pub calendar: &'c Calendar,
}

impl From<Fittable> for Calendar {
    fn from(value: Fittable) -> Self {
        let courses =
            BTreeMap::from_iter(value.linked.courses.into_iter().map(|t| (t.id, t.name.cs)));

        let teachers = BTreeMap::from_iter(
            value
                .linked
                .teachers
                .into_iter()
                .map(|t| (t.id, t.full_name)),
        );

        Calendar {
            events: value.events,
            courses,
            teachers,
        }
    }
}

impl<'c, T> From<CalendarIterated<'c, T>> for icalendar::Calendar
where
    T: Iterator<Item = &'c Event>,
{
    fn from(value: CalendarIterated<'c, T>) -> Self {
        let mut cal = icalendar::Calendar::new();

        for event in value.events {
            let c_id = &event.links.course;
            let c_name = value.calendar.courses.get(c_id).unwrap_or(c_id);

            if event.deleted {
                continue;
            }

            let mut v_event = icalendar::Event::new();

            v_event.starts(CalendarDateTime::WithTimezone {
                date_time: event.starts_at.with_timezone(&Prague).naive_local(),
                tzid: Prague.name().to_string(),
            });

            v_event.ends(CalendarDateTime::WithTimezone {
                date_time: event.ends_at.with_timezone(&Prague).naive_local(),
                tzid: Prague.name().to_string(),
            });

            v_event.add_property(
                "UID",
                format!("{}@sirius.fit.cvut.cz", event.id.unwrap_or_default()),
            );
            v_event.class(icalendar::Class::Public);

            v_event.add_property("SUMMARY", event.to_string());
            v_event.add_property("DESCRIPTION", c_name);
            v_event.add_property(
                "URL",
                format!(
                    "https://timetable.fit.cvut.cz/new/courses/{}?date={}",
                    c_id,
                    event.starts_at.date_naive()
                ),
            );

            if let Some(room) = &event.links.room {
                v_event.add_property("LOCATION", room);

                if let Ok(building) = Building::try_from(room.as_str()) {
                    let Coords(lat, long) = building.coords();
                    let room = serde_json::to_string(&event.links.room).unwrap_or_default();

                    v_event.add_property(
                        format!("X-APPLE-STRUCTURED-LOCATION;VALUE=URI;X-TITLE={room}"),
                        format!("geo:{lat},{long}"),
                    );
                }
            }

            if let Some(seq) = event.sequence_number {
                v_event.sequence(seq as u32);
            }

            for t_id in &event.links.teachers {
                let t_name = value.calendar.teachers.get(t_id).unwrap_or(t_id);

                v_event.add_property(
                    format!("ATTENDEE;CN=\"{t_name}\";CUTYPE=INDIVIDUAL;PARTSTAT=DELEGATED"),
                    "invalid:nomail",
                );
            }

            cal.push(v_event);
        }

        cal
    }
}

impl<'c, T> Display for CalendarIterated<'c, T>
where
    T: Iterator<Item = &'c Event> + Clone,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        icalendar::Calendar::from(self.clone()).fmt(f)
    }
}

impl<'c, T> IntoResponse for CalendarIterated<'c, T>
where
    T: Iterator<Item = &'c Event>,
{
    fn into_response(self) -> Response {
        (
            [(header::CONTENT_TYPE, "text/calendar")],
            icalendar::Calendar::from(self).to_string(),
        )
            .into_response()
    }
}
