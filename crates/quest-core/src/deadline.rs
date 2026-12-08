use chrono::{NaiveDate, NaiveTime};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Deadline {
    date: NaiveDate,
    time: Option<NaiveTime>,
}

impl Deadline {
    pub const fn new(date: NaiveDate, time: Option<NaiveTime>) -> Self {
        Self { date, time }
    }

    pub const fn date(&self) -> NaiveDate {
        self.date
    }

    pub const fn time(&self) -> Option<NaiveTime> {
        self.time
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadline_supports_date_without_time() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();

        let deadline = Deadline::new(date, None);

        assert_eq!(deadline.date(), date);
        assert!(deadline.time().is_none());
    }

    #[test]
    fn deadline_supports_date_with_time() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let time = NaiveTime::from_hms_opt(18, 30, 0).unwrap();

        let deadline = Deadline::new(date, Some(time));

        assert_eq!(deadline.date(), date);
        assert_eq!(deadline.time(), Some(time));
    }
}
