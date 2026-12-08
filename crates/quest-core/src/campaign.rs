use chrono::{DateTime, Utc};

use crate::error::validate_title;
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
}
