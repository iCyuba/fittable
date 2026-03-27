use strum::Display;
use thiserror::Error;

pub struct Coords(pub f64, pub f64);

// From https://help.fit.cvut.cz/rooms/index.html
#[derive(Debug, Clone, Copy, Display)]
pub enum Building {
    JP,
    T9,
    TH,
    TK,
    T2,
    T4,
    KN,
    JUL,
}

impl Building {
    pub fn address(self) -> &'static str {
        match self {
            Building::JP => "Jugoslávských partyzánů 1580/3, Praha 6",
            Building::T9 => "Thákurova 9, Praha 6",
            Building::TH => "Thákurova 7, Praha 6",
            Building::TK => "Technická 2710/6, Praha 6",
            Building::T2 => "Technická 2710/2, Praha 6",
            Building::T4 => "Technická 2710/4, Praha 6",
            Building::KN => "Karlovo náměstí 293/13, Praha 2",
            Building::JUL => "Pod Juliskou 1805/4, Praha 6",
        }
    }

    pub fn coords(self) -> Coords {
        match self {
            Building::JP => Coords(50.103969, 14.394598),
            Building::T9 => Coords(50.104918, 14.389489),
            Building::TH => Coords(50.104418, 14.389333),
            Building::TK => Coords(50.103714, 14.390379),
            Building::T2 => Coords(50.102586, 14.392970),
            Building::T4 => Coords(50.103180, 14.391574),
            Building::KN => Coords(50.076237, 14.419033),
            Building::JUL => Coords(50.110439, 14.391125),
        }
    }
}

#[derive(Debug, Error)]
#[error("Invalid building identifier")]
pub struct InvalidBuildingError;

impl TryFrom<&'_ str> for Building {
    type Error = InvalidBuildingError;

    fn try_from(value: &'_ str) -> Result<Self, Self::Error> {
        let split = value.split(':').next().ok_or(InvalidBuildingError)?;

        Ok(match split {
            "JP" => Building::JP,
            "T9" => Building::T9,
            "TH" => Building::TH,
            "TK" => Building::TK,
            "T2" => Building::T2,
            "T4" => Building::T4,
            "KN" => Building::KN,
            "JUL" => Building::JUL,
            _ => return Err(InvalidBuildingError),
        })
    }
}
