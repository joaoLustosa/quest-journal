use std::error::Error;
use std::fmt;

use quest_core::Campaign;

use crate::CampaignRepository;

#[derive(Debug)]
pub enum GetArchivedCampaignsError<E> {
    Repository(E),
}

impl<E: fmt::Display> fmt::Display for GetArchivedCampaignsError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Repository(error) => {
                write!(f, "Failed to retrieve archived campaigns: {error}")
            }
        }
    }
}

impl<E: Error + 'static> Error for GetArchivedCampaignsError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Repository(error) => Some(error),
        }
    }
}

pub struct GetArchivedCampaigns;

impl GetArchivedCampaigns {
    pub fn execute<R>(repository: &R) -> Result<Vec<Campaign>, GetArchivedCampaignsError<R::Error>>
    where
        R: CampaignRepository,
    {
        let campaigns = repository
            .find_all()
            .map_err(GetArchivedCampaignsError::Repository)?;

        Ok(campaigns
            .into_iter()
            .filter(Campaign::is_completed)
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use quest_core::{Campaign, CampaignId, Quest};

    #[derive(Debug)]
    struct StorageError;

    impl fmt::Display for StorageError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "Storage operation failed")
        }
    }

    impl Error for StorageError {}

    #[derive(Default)]
    struct InMemoryCampaignRepository {
        campaigns: Vec<Campaign>,
        fail_on_find: bool,
    }

    impl CampaignRepository for InMemoryCampaignRepository {
        type Error = StorageError;

        fn insert(&mut self, campaign: Campaign) -> Result<(), Self::Error> {
            self.campaigns.push(campaign);
            Ok(())
        }

        fn find_by_id(&self, id: CampaignId) -> Result<Option<Campaign>, Self::Error> {
            Ok(self.campaigns.iter().find(|c| c.id() == id).cloned())
        }

        fn update(&mut self, campaign: Campaign) -> Result<(), Self::Error> {
            let existing = self
                .campaigns
                .iter_mut()
                .find(|existing| existing.id() == campaign.id())
                .ok_or(StorageError)?;

            *existing = campaign;
            Ok(())
        }

        fn find_all(&self) -> Result<Vec<Campaign>, Self::Error> {
            if self.fail_on_find {
                return Err(StorageError);
            }

            Ok(self.campaigns.clone())
        }
    }

    fn completed_campaign(title: &str) -> Campaign {
        let mut campaign = Campaign::new(title).unwrap();

        let mut quest = Quest::new(campaign.id(), "Complete objective").unwrap();

        quest.complete();

        campaign.complete_if_all_quests_completed(&[quest]);

        campaign
    }

    #[test]
    fn returns_only_completed_campaigns() {
        let completed = completed_campaign("Completed campaign");
        let completed_id = completed.id();

        let active = Campaign::new("Active campaign").unwrap();

        let repository = InMemoryCampaignRepository {
            campaigns: vec![active, completed],
            fail_on_find: false,
        };

        let result = GetArchivedCampaigns::execute(&repository).unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id(), completed_id);
        assert!(result[0].is_completed());
    }

    #[test]
    fn returns_empty_when_no_campaigns_are_completed() {
        let repository = InMemoryCampaignRepository {
            campaigns: vec![
                Campaign::new("First campaign").unwrap(),
                Campaign::new("Second campaign").unwrap(),
            ],
            fail_on_find: false,
        };

        let result = GetArchivedCampaigns::execute(&repository).unwrap();

        assert!(result.is_empty());
    }

    #[test]
    fn preserves_repository_order() {
        let first = completed_campaign("First");
        let second = completed_campaign("Second");

        let first_id = first.id();
        let second_id = second.id();

        let repository = InMemoryCampaignRepository {
            campaigns: vec![first, second],
            fail_on_find: false,
        };

        let result = GetArchivedCampaigns::execute(&repository).unwrap();

        assert_eq!(result[0].id(), first_id);
        assert_eq!(result[1].id(), second_id);
    }

    #[test]
    fn propagates_repository_errors() {
        let repository = InMemoryCampaignRepository {
            campaigns: Vec::new(),
            fail_on_find: true,
        };

        let result = GetArchivedCampaigns::execute(&repository);

        assert!(matches!(
            result,
            Err(GetArchivedCampaignsError::Repository(StorageError))
        ));
    }
}
