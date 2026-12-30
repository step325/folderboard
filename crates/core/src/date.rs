use std::fmt;

use jiff::{civil, Zoned};
use serde::{Serialize, Serializer};

/// A calendar day, always written as `YYYY-MM-DD`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Date(civil::Date);

impl Date {
    /// Parses a strict `YYYY-MM-DD`; anything else is `None`.
    pub fn parse(s: &str) -> Option<Self> {
        let day = civil::Date::strptime("%Y-%m-%d", s).ok()?;
        let date = Self(day);
        (date.to_string() == s).then_some(date)
    }

    /// Today in the local time zone.
    pub fn today() -> Self {
        Self(Zoned::now().date())
    }

    /// Signed number of days from `other` to `self`.
    pub fn days_since(self, other: Self) -> i64 {
        self.0.duration_since(other.0).as_hours() / 24
    }
}

impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl Serialize for Date {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}
