//! Timestamps.
//!
//! The REC requires `created` and `modified` as `xsd:dateTime` in UTC with a
//! trailing `Z`. The model keeps every timestamp as the string it arrived as,
//! so an imported file comes back out unchanged, and they are compared here as
//! instants: `2015-01-28T12:00:00.000Z` and `2015-01-28T13:00:00+01:00` are
//! the same time as `2015-01-28T12:00:00Z`, and a string comparison would say
//! otherwise.

/// `unix_millis` as an `xsd:dateTime` in UTC, to the second:
/// `2026-10-11T14:02:11Z`.
///
/// Milliseconds since the epoch is what the browser has, in `Date.now()` and
/// `File.lastModified`. The milliseconds are dropped, as in the
/// specification's examples: a comment's time is read by people, and a
/// `sourceDate` is only ever compared with another one made the same way.
///
/// `None` for an instant outside what `xsd:dateTime` can say in four-digit
/// years, which no clock this runs on will report.
pub fn timestamp(unix_millis: i64) -> Option<String> {
    jiff::Timestamp::from_second(unix_millis.div_euclid(1000))
        .ok()
        .map(|t| t.to_string())
}

/// The UTC date of `text`, `2026-10-11`, if it is a date-time with a time
/// zone.
///
/// UTC rather than the reader's zone: the timestamps are written in UTC, a
/// shared file is read in many zones, and the same annotation should carry
/// the same date for all of its readers.
pub fn date(text: &str) -> Option<String> {
    instant(text).map(|t| t.strftime("%Y-%m-%d").to_string())
}

/// `text` as an instant, if it is a date-time with a time zone.
///
/// The REC says a `sourceDate` SHOULD carry a time zone; one without is not
/// an instant, and compares equal to nothing.
pub(crate) fn instant(text: &str) -> Option<jiff::Timestamp> {
    text.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timestamps_are_utc_to_the_second() {
        assert_eq!(
            timestamp(1_791_727_331_482).as_deref(),
            Some("2026-10-11T14:02:11Z")
        );
    }

    #[test]
    fn timestamps_before_the_epoch_round_down() {
        // `div_euclid`, not `/`: one millisecond before the epoch is still
        // the last second of 1969, not the first of 1970.
        assert_eq!(timestamp(-1).as_deref(), Some("1969-12-31T23:59:59Z"));
    }

    #[test]
    fn instants_compare_across_spellings() {
        let ours = instant("2015-01-28T12:00:00Z");
        assert!(ours.is_some());
        assert_eq!(instant("2015-01-28T12:00:00.000Z"), ours);
        assert_eq!(instant("2015-01-28T13:00:00+01:00"), ours);
    }

    #[test]
    fn dates_are_utc() {
        assert_eq!(date("2026-10-11T23:30:00Z").as_deref(), Some("2026-10-11"));
        // Half past midnight in Paris is still the day before in UTC.
        assert_eq!(
            date("2026-10-12T00:30:00+02:00").as_deref(),
            Some("2026-10-11")
        );
        assert_eq!(date("not a date"), None);
    }

    #[test]
    fn a_time_without_a_zone_is_not_an_instant() {
        assert_eq!(instant("2015-01-28T12:00:00"), None);
        assert_eq!(instant("yesterday"), None);
    }
}
