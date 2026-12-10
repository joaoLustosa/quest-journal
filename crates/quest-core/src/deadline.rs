use chrono::{Datelike, Days, NaiveDate, NaiveDateTime, NaiveTime};
use std::collections::HashMap;

use crate::{CampaignId, Quest};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeeklyQuestGroup<'a> {
    campaign_id: CampaignId,
    quests: Vec<&'a Quest>,
}

impl<'a> WeeklyQuestGroup<'a> {
    pub const fn campaign_id(&self) -> CampaignId {
        self.campaign_id
    }

    pub fn quests(&self) -> &[&'a Quest] {
        &self.quests
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WeekRange {
    start: NaiveDate,
    end: NaiveDate,
}

impl WeekRange {
    pub fn containing(date: NaiveDate) -> Option<Self> {
        let days_since_monday = date.weekday().num_days_from_monday() as u64;

        let start = date.checked_sub_days(Days::new(days_since_monday))?;
        let end = start.checked_add_days(Days::new(6))?;

        Some(Self { start, end })
    }

    pub const fn start(&self) -> NaiveDate {
        self.start
    }

    pub const fn end(&self) -> NaiveDate {
        self.end
    }

    pub fn contains(&self, date: NaiveDate) -> bool {
        date >= self.start && date <= self.end
    }

    pub fn unfinished_quests<'a>(
        &self,
        quests: &'a [Quest],
    ) -> impl Iterator<Item = &'a Quest> + 'a {
        let week = *self;

        quests
            .iter()
            .filter(move |quest| !quest.is_completed() && quest.is_due_within(week))
    }

    pub fn group_unfinished_quests<'a>(&self, quests: &'a [Quest]) -> Vec<WeeklyQuestGroup<'a>> {
        let mut groups: Vec<WeeklyQuestGroup<'a>> = Vec::new();
        let mut group_indices = HashMap::new();

        for quest in self.unfinished_quests(quests) {
            let campaign_id = quest.campaign_id();

            let group_index = match group_indices.get(&campaign_id) {
                Some(&index) => index,
                None => {
                    let index = groups.len();

                    groups.push(WeeklyQuestGroup {
                        campaign_id,
                        quests: Vec::new(),
                    });

                    group_indices.insert(campaign_id, index);

                    index
                }
            };

            groups[group_index].quests.push(quest);
        }

        groups
    }
}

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

    #[test]
    fn week_range_starts_on_monday() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();

        let week = WeekRange::containing(date).unwrap();

        assert_eq!(week.start(), NaiveDate::from_ymd_opt(2026, 12, 7).unwrap());
    }

    #[test]
    fn week_range_ends_on_sunday() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();

        let week = WeekRange::containing(date).unwrap();

        assert_eq!(week.end(), NaiveDate::from_ymd_opt(2026, 12, 13).unwrap());
    }

    #[test]
    fn week_range_contains_monday_and_sunday() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();

        let week = WeekRange::containing(date).unwrap();

        let monday = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let sunday = NaiveDate::from_ymd_opt(2026, 12, 13).unwrap();

        assert!(week.contains(monday));
        assert!(week.contains(sunday));
    }

    #[test]
    fn week_range_excludes_dates_outside_its_boundaries() {
        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();

        let week = WeekRange::containing(date).unwrap();

        let previous_sunday = NaiveDate::from_ymd_opt(2026, 12, 6).unwrap();
        let following_monday = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();

        assert!(!week.contains(previous_sunday));
        assert!(!week.contains(following_monday));
    }

    #[test]
    fn weekly_filter_excludes_completed_and_undated_quests() {
        let campaign_id = crate::CampaignId::new();

        let monday = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let sunday = NaiveDate::from_ymd_opt(2026, 12, 13).unwrap();
        let next_monday = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();

        let week = WeekRange::containing(monday).unwrap();

        let mut first = Quest::new(campaign_id, "First quest").unwrap();
        first.set_deadline(Some(Deadline::new(monday, None)));

        let mut completed = Quest::new(campaign_id, "Completed quest").unwrap();
        completed.set_deadline(Some(Deadline::new(monday, None)));
        completed.complete();

        let undated = Quest::new(campaign_id, "Undated quest").unwrap();

        let mut outside_week = Quest::new(campaign_id, "Next week").unwrap();
        outside_week.set_deadline(Some(Deadline::new(next_monday, None)));

        let mut last = Quest::new(campaign_id, "Last quest").unwrap();
        last.set_deadline(Some(Deadline::new(sunday, None)));

        let quests = vec![first, completed, undated, outside_week, last];

        let selected = week
            .unfinished_quests(&quests)
            .map(|quest| quest.title())
            .collect::<Vec<_>>();

        assert_eq!(selected, vec!["First quest", "Last quest"]);
    }

    #[test]
    fn weekly_filter_returns_empty_when_no_quests_match() {
        let campaign_id = crate::CampaignId::new();

        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let week = WeekRange::containing(date).unwrap();

        let mut quest = Quest::new(campaign_id, "Future quest").unwrap();

        let future_date = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        quest.set_deadline(Some(Deadline::new(future_date, None)));

        let quests = vec![quest];

        assert_eq!(week.unfinished_quests(&quests).count(), 0);
    }

    #[test]
    fn weekly_quests_are_grouped_by_campaign() {
        let first_campaign = crate::CampaignId::new();
        let second_campaign = crate::CampaignId::new();

        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let week = WeekRange::containing(date).unwrap();

        let mut first_quest = Quest::new(first_campaign, "First quest").unwrap();

        let mut second_quest = Quest::new(second_campaign, "Second campaign quest").unwrap();

        let mut third_quest = Quest::new(first_campaign, "Third quest").unwrap();

        first_quest.set_deadline(Some(Deadline::new(date, None)));
        second_quest.set_deadline(Some(Deadline::new(date, None)));
        third_quest.set_deadline(Some(Deadline::new(date, None)));

        let quests = vec![first_quest, second_quest, third_quest];

        let groups = week.group_unfinished_quests(&quests);

        assert_eq!(groups.len(), 2);

        assert_eq!(groups[0].campaign_id(), first_campaign);
        assert_eq!(groups[1].campaign_id(), second_campaign);

        let first_group_titles = groups[0]
            .quests()
            .iter()
            .map(|quest| quest.title())
            .collect::<Vec<_>>();

        assert_eq!(first_group_titles, vec!["First quest", "Third quest"]);
    }

    #[test]
    fn weekly_grouping_preserves_first_appearance_order() {
        let first_campaign = crate::CampaignId::new();
        let second_campaign = crate::CampaignId::new();

        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let week = WeekRange::containing(date).unwrap();

        let mut first = Quest::new(second_campaign, "First").unwrap();

        let mut second = Quest::new(first_campaign, "Second").unwrap();

        first.set_deadline(Some(Deadline::new(date, None)));
        second.set_deadline(Some(Deadline::new(date, None)));

        let quests = vec![first, second];

        let groups = week.group_unfinished_quests(&quests);

        assert_eq!(groups[0].campaign_id(), second_campaign);
        assert_eq!(groups[1].campaign_id(), first_campaign);
    }

    #[test]
    fn weekly_grouping_returns_no_groups_without_matching_quests() {
        let campaign_id = crate::CampaignId::new();

        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let next_week = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();

        let week = WeekRange::containing(date).unwrap();

        let mut quest = Quest::new(campaign_id, "Future quest").unwrap();

        quest.set_deadline(Some(Deadline::new(next_week, None)));

        let quests = [quest];
        let groups = week.group_unfinished_quests(&quests);

        assert!(groups.is_empty());
    }
}
