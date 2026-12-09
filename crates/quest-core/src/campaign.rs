use chrono::{DateTime, Utc};

use crate::error::validate_title;
use crate::quest::Quest;
use crate::{CampaignId, DomainError};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Campaign {
    id: CampaignId,
    title: String,
    description: Option<String>,

    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
    completed_at: Option<DateTime<Utc>>,

    sort_order: i64,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CampaignProgress {
    completed_quests: usize,
    total_quests: usize,
}

impl CampaignProgress {
    pub const fn completed_quests(&self) -> usize {
        self.completed_quests
    }

    pub const fn total_quests(&self) -> usize {
        self.total_quests
    }

    pub fn percentage(&self) -> u8 {
        if self.total_quests == 0 {
            return 0;
        }

        ((self.completed_quests as u128 * 100) / self.total_quests as u128) as u8
    }
}

impl Campaign {
    pub fn new(title: impl Into<String>) -> Result<Self, DomainError> {
        let title = validate_title(title)?;
        let now = Utc::now();

        Ok(Self {
            id: CampaignId::new(),
            title,
            description: None,

            created_at: now,
            updated_at: now,
            completed_at: None,

            sort_order: 0,
        })
    }

    pub const fn id(&self) -> CampaignId {
        self.id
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

    pub const fn sort_order(&self) -> i64 {
        self.sort_order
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

    pub fn set_sort_order(&mut self, sort_order: i64) {
        if self.sort_order != sort_order {
            self.sort_order = sort_order;
            self.touch();
        }
    }

    pub fn complete_if_all_quests_completed(&mut self, quests: &[Quest]) -> bool {
        if self.is_completed() {
            return true;
        }

        if quests.is_empty()
            || quests
                .iter()
                .any(|quest| quest.campaign_id() != self.id || !quest.is_completed())
        {
            return false;
        }

        let now = Utc::now();

        self.completed_at = Some(now);
        self.updated_at = now;

        true
    }

    pub fn progress(&self, quests: &[Quest]) -> CampaignProgress {
        let mut completed_quests = 0;
        let mut total_quests = 0;

        for quest in quests {
            if quest.campaign_id() != self.id {
                continue;
            }

            total_quests += 1;

            if quest.is_completed() {
                completed_quests += 1;
            }
        }

        CampaignProgress {
            completed_quests,
            total_quests,
        }
    }

    fn touch(&mut self) {
        self.updated_at = Utc::now();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_campaign_has_valid_defaults() {
        let campaign = Campaign::new("Programming").unwrap();

        assert_eq!(campaign.title(), "Programming");
        assert!(campaign.description().is_none());
        assert!(!campaign.is_completed());
        assert!(campaign.completed_at().is_none());
        assert_eq!(campaign.sort_order(), 0);
    }

    #[test]
    fn campaign_title_is_normalized() {
        let campaign = Campaign::new("  Programming  ").unwrap();

        assert_eq!(campaign.title(), "Programming");
    }

    #[test]
    fn campaign_rejects_empty_title() {
        let result = Campaign::new("   ");

        assert_eq!(result, Err(DomainError::EmptyTitle));
    }

    #[test]
    fn campaign_can_be_renamed() {
        let mut campaign = Campaign::new("Old title").unwrap();

        campaign.rename("New title").unwrap();

        assert_eq!(campaign.title(), "New title");
    }

    #[test]
    fn campaign_description_can_be_updated() {
        let mut campaign = Campaign::new("Programming").unwrap();

        campaign.set_description(Some("  Learn Rust  ".to_owned()));

        assert_eq!(campaign.description(), Some("Learn Rust"));
    }

    #[test]
    fn campaign_sort_order_is_independent() {
        let mut campaign = Campaign::new("Programming").unwrap();

        campaign.set_sort_order(10);

        assert_eq!(campaign.sort_order(), 10);
    }

    #[test]
    fn empty_campaign_cannot_be_completed() {
        let mut campaign = Campaign::new("Learn Rust").unwrap();

        assert!(!campaign.complete_if_all_quests_completed(&[]));
        assert!(!campaign.is_completed());
    }

    #[test]
    fn campaign_cannot_complete_with_unfinished_quests() {
        let mut campaign = Campaign::new("Learn Rust").unwrap();

        let first = Quest::new(campaign.id(), "Learn ownership").unwrap();

        let mut second = Quest::new(campaign.id(), "Learn borrowing").unwrap();
        second.complete();

        let quests = vec![first, second];

        assert!(!campaign.complete_if_all_quests_completed(&quests));
        assert!(!campaign.is_completed());
    }

    #[test]
    fn campaign_completes_when_all_quests_are_completed() {
        let mut campaign = Campaign::new("Learn Rust").unwrap();

        let mut first = Quest::new(campaign.id(), "Learn ownership").unwrap();
        let mut second = Quest::new(campaign.id(), "Learn borrowing").unwrap();

        first.complete();
        second.complete();

        let quests = vec![first, second];

        assert!(campaign.complete_if_all_quests_completed(&quests));
        assert!(campaign.is_completed());
        assert!(campaign.completed_at().is_some());
    }

    #[test]
    fn campaign_rejects_quests_from_another_campaign() {
        let mut campaign = Campaign::new("Learn Rust").unwrap();
        let other_campaign = Campaign::new("Learn Linux").unwrap();

        let mut quest = Quest::new(other_campaign.id(), "Learn permissions").unwrap();
        quest.complete();

        assert!(!campaign.complete_if_all_quests_completed(&[quest]));
        assert!(!campaign.is_completed());
    }

    #[test]
    fn campaign_completion_preserves_original_timestamp() {
        let mut campaign = Campaign::new("Learn Rust").unwrap();

        let mut quest = Quest::new(campaign.id(), "Learn ownership").unwrap();
        quest.complete();

        let quests = vec![quest];

        assert!(campaign.complete_if_all_quests_completed(&quests));

        let original_timestamp = campaign.completed_at().copied();

        assert!(campaign.complete_if_all_quests_completed(&quests));

        assert_eq!(campaign.completed_at().copied(), original_timestamp);
    }

    #[test]
    fn empty_campaign_has_zero_progress() {
        let campaign = Campaign::new("Learn Rust").unwrap();

        let progress = campaign.progress(&[]);

        assert_eq!(progress.completed_quests(), 0);
        assert_eq!(progress.total_quests(), 0);
        assert_eq!(progress.percentage(), 0);
    }

    #[test]
    fn campaign_with_no_completed_quests_has_zero_progress() {
        let campaign = Campaign::new("Learn Rust").unwrap();

        let quests = vec![
            Quest::new(campaign.id(), "Ownership").unwrap(),
            Quest::new(campaign.id(), "Borrowing").unwrap(),
        ];

        let progress = campaign.progress(&quests);

        assert_eq!(progress.completed_quests(), 0);
        assert_eq!(progress.total_quests(), 2);
        assert_eq!(progress.percentage(), 0);
    }

    #[test]
    fn campaign_calculates_partial_progress() {
        let campaign = Campaign::new("Learn Rust").unwrap();

        let mut first = Quest::new(campaign.id(), "Ownership").unwrap();
        let second = Quest::new(campaign.id(), "Borrowing").unwrap();
        let third = Quest::new(campaign.id(), "Lifetimes").unwrap();

        first.complete();

        let progress = campaign.progress(&[first, second, third]);

        assert_eq!(progress.completed_quests(), 1);
        assert_eq!(progress.total_quests(), 3);
        assert_eq!(progress.percentage(), 33);
    }

    #[test]
    fn campaign_with_all_quests_completed_has_full_progress() {
        let campaign = Campaign::new("Learn Rust").unwrap();

        let mut first = Quest::new(campaign.id(), "Ownership").unwrap();
        let mut second = Quest::new(campaign.id(), "Borrowing").unwrap();

        first.complete();
        second.complete();

        let progress = campaign.progress(&[first, second]);

        assert_eq!(progress.completed_quests(), 2);
        assert_eq!(progress.total_quests(), 2);
        assert_eq!(progress.percentage(), 100);
    }

    #[test]
    fn campaign_progress_ignores_foreign_quests() {
        let campaign = Campaign::new("Learn Rust").unwrap();
        let another_campaign = Campaign::new("Learn Linux").unwrap();

        let mut quest = Quest::new(campaign.id(), "Ownership").unwrap();
        quest.complete();

        let foreign_quest = Quest::new(another_campaign.id(), "File permissions").unwrap();

        let progress = campaign.progress(&[quest, foreign_quest]);

        assert_eq!(progress.completed_quests(), 1);
        assert_eq!(progress.total_quests(), 1);
        assert_eq!(progress.percentage(), 100);
    }
}
