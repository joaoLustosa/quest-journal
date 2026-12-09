use chrono::{DateTime, NaiveDateTime, Utc};

use crate::error::validate_title;
use crate::{CampaignId, Deadline, DeadlineStatus, DomainError, QuestId, WeekRange};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Quest {
    id: QuestId,
    campaign_id: CampaignId,

    title: String,
    description: Option<String>,

    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    completed_at: Option<DateTime<Utc>>,

    deadline: Option<Deadline>,
    sort_order: i64,
}

impl Quest {
    pub fn new(campaign_id: CampaignId, title: impl Into<String>) -> Result<Self, DomainError> {
        let title = validate_title(title)?;
        let now = Utc::now();

        Ok(Self {
            id: QuestId::new(),
            campaign_id,

            title,
            description: None,

            created_at: now,
            updated_at: now,
            completed_at: None,

            deadline: None,
            sort_order: 0,
        })
    }

    pub const fn id(&self) -> QuestId {
        self.id
    }

    pub const fn campaign_id(&self) -> CampaignId {
        self.campaign_id
    }

    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }

    pub fn created_at(&self) -> &DateTime<Utc> {
        &self.created_at
    }

    pub fn updated_at(&self) -> &DateTime<Utc> {
        &self.updated_at
    }

    pub fn completed_at(&self) -> Option<&DateTime<Utc>> {
        self.completed_at.as_ref()
    }

    pub const fn deadline(&self) -> Option<Deadline> {
        self.deadline
    }

    pub fn deadline_status_at(&self, now: NaiveDateTime) -> Option<DeadlineStatus> {
        self.deadline.map(|deadline| deadline.status_at(now))
    }

    pub fn is_due_within(&self, week: WeekRange) -> bool {
        self.deadline
            .is_some_and(|deadline| week.contains(deadline.date()))
    }

    pub const fn sort_order(&self) -> i64 {
        self.sort_order
    }

    pub fn complete(&mut self) {
        if self.completed_at.is_none() {
            let now = Utc::now();

            self.completed_at = Some(now);
            self.updated_at = now;
        }
    }

    pub fn is_completed(&self) -> bool {
        self.completed_at.is_some()
    }

    pub fn rename(&mut self, title: impl Into<String>) -> Result<(), DomainError> {
        let title = validate_title(title)?;

        if self.title != title {
            self.title = title;
            self.touch();
        }

        Ok(())
    }

    pub fn set_description(&mut self, description: Option<String>) {
        let description = description
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty());

        if self.description != description {
            self.description = description;
            self.touch();
        }
    }

    pub fn set_deadline(&mut self, deadline: Option<Deadline>) {
        if self.deadline != deadline {
            self.deadline = deadline;
            self.touch();
        }
    }

    pub fn set_sort_order(&mut self, sort_order: i64) {
        if self.sort_order != sort_order {
            self.sort_order = sort_order;
            self.touch();
        }
    }

    fn touch(&mut self) {
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{NaiveDate, NaiveTime};

    #[test]
    fn new_quest_has_valid_defaults() {
        let campaign_id = CampaignId::new();
        let quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        assert_eq!(quest.title(), "Learn Rust");
        assert_eq!(quest.campaign_id(), campaign_id);
        assert!(quest.description().is_none());
        assert!(!quest.is_completed());
        assert!(quest.deadline().is_none());
        assert_eq!(quest.sort_order(), 0);
    }

    #[test]
    fn quest_rejects_empty_title() {
        let campaign_id = CampaignId::new();

        let result = Quest::new(campaign_id, "");

        assert_eq!(result, Err(DomainError::EmptyTitle));
    }

    #[test]
    fn quest_supports_deadlines() {
        let campaign_id = CampaignId::new();
        let mut quest = Quest::new(campaign_id, "Finish project").unwrap();

        let date = NaiveDate::from_ymd_opt(2026, 12, 7).unwrap();
        let time = NaiveTime::from_hms_opt(18, 30, 0).unwrap();

        let deadline = Deadline::new(date, Some(time));

        quest.set_deadline(Some(deadline));

        assert_eq!(quest.deadline(), Some(deadline));
    }

    #[test]
    fn quest_manual_order_can_be_changed() {
        let campaign_id = CampaignId::new();
        let mut quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        quest.set_sort_order(5);

        assert_eq!(quest.sort_order(), 5);
    }

    #[test]
    fn quest_can_be_completed() {
        let campaign_id = CampaignId::new();
        let mut quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        quest.complete();

        assert!(quest.is_completed());
        assert!(quest.completed_at().is_some());
        assert_eq!(quest.completed_at(), Some(quest.updated_at()));
    }

    #[test]
    fn completing_quest_multiple_times_preserves_timestamp() {
        let campaign_id = CampaignId::new();
        let mut quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        quest.complete();

        let original_completion = quest.completed_at().copied();

        quest.complete();

        assert_eq!(quest.completed_at().copied(), original_completion);
    }

    #[test]
    fn quest_without_deadline_has_no_deadline_status() {
        let campaign_id = CampaignId::new();
        let quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        let now = NaiveDate::from_ymd_opt(2026, 12, 9)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();

        assert_eq!(quest.deadline_status_at(now), None);
    }

    #[test]
    fn quest_reports_upcoming_deadline() {
        let campaign_id = CampaignId::new();
        let mut quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        let deadline_date = NaiveDate::from_ymd_opt(2026, 12, 10).unwrap();

        quest.set_deadline(Some(Deadline::new(deadline_date, None)));

        let now = NaiveDate::from_ymd_opt(2026, 12, 9)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();

        assert_eq!(
            quest.deadline_status_at(now),
            Some(DeadlineStatus::Upcoming)
        );
    }

    #[test]
    fn quest_reports_due_today() {
        let campaign_id = CampaignId::new();
        let mut quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        let date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let time = NaiveTime::from_hms_opt(18, 30, 0).unwrap();

        quest.set_deadline(Some(Deadline::new(date, Some(time))));

        let now = date.and_hms_opt(18, 0, 0).unwrap();

        assert_eq!(
            quest.deadline_status_at(now),
            Some(DeadlineStatus::DueToday)
        );
    }

    #[test]
    fn quest_reports_overdue_deadline() {
        let campaign_id = CampaignId::new();
        let mut quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        let deadline_date = NaiveDate::from_ymd_opt(2026, 12, 8).unwrap();

        quest.set_deadline(Some(Deadline::new(deadline_date, None)));

        let now = NaiveDate::from_ymd_opt(2026, 12, 9)
            .unwrap()
            .and_hms_opt(12, 0, 0)
            .unwrap();

        assert_eq!(quest.deadline_status_at(now), Some(DeadlineStatus::Overdue));
    }

    #[test]
    fn quest_with_deadline_within_week_is_included() {
        let campaign_id = CampaignId::new();
        let mut quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        let deadline_date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        quest.set_deadline(Some(Deadline::new(deadline_date, None)));

        let reference_date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let week = WeekRange::containing(reference_date).unwrap();

        assert!(quest.is_due_within(week));
    }

    #[test]
    fn quest_with_deadline_outside_week_is_excluded() {
        let campaign_id = CampaignId::new();
        let mut quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        let deadline_date = NaiveDate::from_ymd_opt(2026, 12, 14).unwrap();
        quest.set_deadline(Some(Deadline::new(deadline_date, None)));

        let reference_date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        let week = WeekRange::containing(reference_date).unwrap();

        assert!(!quest.is_due_within(week));
    }

    #[test]
    fn completed_quest_still_matches_its_deadline_week() {
        let campaign_id = CampaignId::new();
        let mut quest = Quest::new(campaign_id, "Learn Rust").unwrap();

        let deadline_date = NaiveDate::from_ymd_opt(2026, 12, 9).unwrap();
        quest.set_deadline(Some(Deadline::new(deadline_date, None)));
        quest.complete();

        let week = WeekRange::containing(deadline_date).unwrap();

        assert!(quest.is_due_within(week));
    }
}
