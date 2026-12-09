use chrono::{NaiveDate, NaiveDateTime, NaiveTime};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Deadline {
    date: NaiveDate,
    time: Option<NaiveTime>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeadlineStatus {
    Upcoming,
    DueToday,
    Overdue,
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

    pub fn status_at(&self, now: NaiveDateTime) -> DeadlineStatus {
        if now.date() < self.date {
            return DeadlineStatus::Upcoming;
        }

        if now.date() > self.date {
            return DeadlineStatus::Overdue;
        }

        if self
            .time
            .is_some_and(|deadline_time| now.time() > deadline_time)
        {
            return DeadlineStatus::Overdue;
        }

        DeadlineStatus::DueToday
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

    #[test]
    fn future_deadline_is_upcoming() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();
        let now = NaiveDate::from_ymd_opt(2026, 12, 9)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();

        let deadline = Deadline::new(date, None);

        assert_eq!(deadline.status_at(now), DeadlineStatus::Upcoming);
    }

    #[test]
    fn past_deadline_is_overdue() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();
        let now = NaiveDate::from_ymd_opt(2026, 12, 9)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();

        let deadline = Deadline::new(date, None);

        assert_eq!(deadline.status_at(now), DeadlineStatus::Overdue);
    }

    #[test]
    fn date_only_deadline_remains_due_today_until_midnight() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let now = date.and_hms_opt(23, 59, 59).unwrap();

        let deadline = Deadline::new(date, None);

        assert_eq!(deadline.status_at(now), DeadlineStatus::DueToday);
    }

    #[test]
    fn date_only_deadline_becomes_overdue_the_next_day() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let now = NaiveDate::from_ymd_opt(2026, 12, 10)
            .unwrap()
            .and_hms_opt(0, 0, 0)
            .unwrap();

        let deadline = Deadline::new(date, None);

        assert_eq!(deadline.status_at(now), DeadlineStatus::Overdue);
    }

    #[test]
    fn timed_deadline_is_due_before_its_time() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let deadline_time = NaiveTime::from_hms_opt(18, 30, 0).unwrap();
        let now = date.and_hms_opt(18, 0, 0).unwrap();

        let deadline = Deadline::new(date, Some(deadline_time));

        assert_eq!(deadline.status_at(now), DeadlineStatus::DueToday);
    }

    #[test]
    fn timed_deadline_is_due_at_its_exact_time() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let deadline_time = NaiveTime::from_hms_opt(18, 30, 0).unwrap();
        let now = date.and_hms_opt(18, 30, 0).unwrap();

        let deadline = Deadline::new(date, Some(deadline_time));

        assert_eq!(deadline.status_at(now), DeadlineStatus::DueToday);
    }

    #[test]
    fn timed_deadline_becomes_overdue_after_its_time() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let deadline_time = NaiveTime::from_hms_opt(18, 30, 0).unwrap();
        let now = date.and_hms_opt(18, 30, 1).unwrap();

        let deadline = Deadline::new(date, Some(deadline_time));

        assert_eq!(deadline.status_at(now), DeadlineStatus::Overdue);
    }
}
