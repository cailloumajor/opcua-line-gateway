use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};

/// Provides the current time in UTC and in the configured time zone.
#[derive(Clone)]
pub struct TimeProvider {
    /// Fixed timestamp for deterministic tests.
    /// Uses the system clock when `None`.
    fixed_time: Option<Timestamp>,
    /// Time zone used to determine the local date and time.
    tz: TimeZone,
}

impl TimeProvider {
    /// Creates a new [`TimeProvider`] using the system clock and the given time zone.
    pub fn new(tz: TimeZone) -> Self {
        Self {
            fixed_time: None,
            tz,
        }
    }

    /// Creates a new [`TimeProvider`] frozen at the given timestamp and timezone.
    pub fn frozen(time: Timestamp, tz: TimeZone) -> Self {
        Self {
            fixed_time: Some(time),
            tz,
        }
    }

    /// Returns the current system time.
    pub(crate) fn now(&self) -> Timestamp {
        self.fixed_time.unwrap_or_else(Timestamp::now)
    }

    /// Returns the time zone aware current time.
    pub(crate) fn now_zoned(&self) -> ZonedDateTime {
        self.now().to_zoned_datetime(self.tz.clone())
    }
}

#[cfg(test)]
mod tests {
    use jiff::tz::Offset;

    use super::*;

    #[test]
    fn now() {
        let time = Timestamp::UNIX_EPOCH;
        let tz = TimeZone::fixed(Offset::constant(-5));
        let time_provider = TimeProvider::frozen(time, tz);

        assert_eq!(time_provider.now(), Timestamp::UNIX_EPOCH);
    }

    #[test]
    fn now_zoned() {
        let time = Timestamp::UNIX_EPOCH;
        let tz = TimeZone::fixed(Offset::constant(-5));
        let time_provider = TimeProvider::frozen(time, tz);

        let got = time_provider.now_zoned().to_string();

        assert_eq!(got, "1969-12-31T19:00:00-05:00[-05:00]");
    }
}
