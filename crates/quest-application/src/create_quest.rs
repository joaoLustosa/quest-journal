use std::error::Error;
use std::fmt;

use quest_core::{CampaignId, DomainError, Quest, QuestId};

use crate::{CampaignRepository, QuestRepository};

#[derive(Debug)]
pub enum CreateQuestError<CampaignStoreError, QuestStoreError> {
    CampaignNotFound(CampaignId),
    CampaignCompleted(CampaignId),
    Domain(DomainError),
    CampaignRepository(CampaignStoreError),
    QuestRepository(QuestStoreError),
}

impl<CampaignStoreError, QuestStoreError> fmt::Display
    for CreateQuestError<CampaignStoreError, QuestStoreError>
where
    CampaignStoreError: fmt::Display,
    QuestStoreError: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CampaignNotFound(id) => {
                write!(f, "Campaign {id} was not found.")
            }
            Self::CampaignCompleted(id) => {
                write!(f, "Campaign {id} is already completed.")
            }
            Self::Domain(error) => {
                write!(f, "Quest creation failed: {error}")
            }
            Self::CampaignRepository(error) => {
                write!(f, "Failed to retrieve campaign: {error}")
            }
            Self::QuestRepository(error) => {
                write!(f, "Failed to persist quest: {error}")
            }
        }
    }
}

impl<CampaignStoreError, QuestStoreError> Error
    for CreateQuestError<CampaignStoreError, QuestStoreError>
where
    CampaignStoreError: Error + 'static,
    QuestStoreError: Error + 'static,
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::CampaignNotFound(_) | Self::CampaignCompleted(_) => None,
            Self::Domain(error) => Some(error),
            Self::CampaignRepository(error) => Some(error),
            Self::QuestRepository(error) => Some(error),
        }
    }
}

pub struct CreateQuest;

impl CreateQuest {
    pub fn execute<C, Q>(
        campaign_repository: &C,
        quest_repository: &mut Q,
        campaign_id: CampaignId,
        title: impl Into<String>,
    ) -> Result<QuestId, CreateQuestError<C::Error, Q::Error>>
    where
        C: CampaignRepository,
        Q: QuestRepository,
    {
        let campaign = campaign_repository
            .find_by_id(campaign_id)
            .map_err(CreateQuestError::CampaignRepository)?
            .ok_or(CreateQuestError::CampaignNotFound(campaign_id))?;

        if campaign.is_completed() {
            return Err(CreateQuestError::CampaignCompleted(campaign_id));
        }

        let quest = Quest::new(campaign_id, title).map_err(CreateQuestError::Domain)?;

        let quest_id = quest.id();

        quest_repository
            .insert(quest)
            .map_err(CreateQuestError::QuestRepository)?;

        Ok(quest_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quest_core::Campaign;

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
            if self.fail_on_find {
                return Err(StorageError);
            }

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
            Ok(self.campaigns.clone())
        }
    }

    #[derive(Default)]
    struct InMemoryQuestRepository {
        quests: Vec<Quest>,
        fail_on_insert: bool,
    }

    impl QuestRepository for InMemoryQuestRepository {
        type Error = StorageError;

        fn insert(&mut self, quest: Quest) -> Result<(), Self::Error> {
            if self.fail_on_insert {
                return Err(StorageError);
            }

            self.quests.push(quest);
            Ok(())
        }

        fn find_by_id(&self, id: QuestId) -> Result<Option<Quest>, Self::Error> {
            Ok(self.quests.iter().find(|q| q.id() == id).cloned())
        }

        fn find_by_campaign_id(&self, campaign_id: CampaignId) -> Result<Vec<Quest>, Self::Error> {
            Ok(self
                .quests
                .iter()
                .filter(|q| q.campaign_id() == campaign_id)
                .cloned()
                .collect())
        }

        fn update(&mut self, quest: Quest) -> Result<(), Self::Error> {
            let existing = self
                .quests
                .iter_mut()
                .find(|existing| existing.id() == quest.id())
                .ok_or(StorageError)?;

            *existing = quest;
            Ok(())
        }

        fn find_all(&self) -> Result<Vec<Quest>, Self::Error> {
            Ok(self.quests.clone())
        }
    }

    #[test]
    fn creates_and_persists_quest() {
        let campaign = Campaign::new("Learn Rust").unwrap();
        let campaign_id = campaign.id();

        let campaigns = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            fail_on_find: false,
        };

        let mut quests = InMemoryQuestRepository::default();

        let result = CreateQuest::execute(&campaigns, &mut quests, campaign_id, "Learn ownership");

        let quest_id = result.unwrap();

        assert_eq!(quests.quests.len(), 1);
        assert_eq!(quests.quests[0].id(), quest_id);
        assert_eq!(quests.quests[0].campaign_id(), campaign_id);
        assert_eq!(quests.quests[0].title(), "Learn ownership");

        // The campaign repository is not modified.
        assert_eq!(campaigns.campaigns.len(), 1);
    }

    #[test]
    fn rejects_unknown_campaign() {
        let campaigns = InMemoryCampaignRepository::default();
        let mut quests = InMemoryQuestRepository::default();
        let campaign_id = CampaignId::new();

        let result = CreateQuest::execute(&campaigns, &mut quests, campaign_id, "Learn ownership");

        assert!(matches!(
            result,
            Err(CreateQuestError::CampaignNotFound(id)) if id == campaign_id
        ));

        assert!(quests.quests.is_empty());
    }

    #[test]
    fn rejects_completed_campaign() {
        let mut campaign = Campaign::new("Learn Rust").unwrap();
        let mut existing_quest = Quest::new(campaign.id(), "Complete Rust course").unwrap();

        existing_quest.complete();

        assert!(campaign.complete_if_all_quests_completed(&[existing_quest]));

        let campaign_id = campaign.id();

        let campaigns = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            fail_on_find: false,
        };

        let mut quests = InMemoryQuestRepository::default();

        let result = CreateQuest::execute(&campaigns, &mut quests, campaign_id, "Another quest");

        assert!(matches!(
            result,
            Err(CreateQuestError::CampaignCompleted(id)) if id == campaign_id
        ));

        assert!(quests.quests.is_empty());
    }

    #[test]
    fn rejects_invalid_quest_title() {
        let campaign = Campaign::new("Learn Rust").unwrap();
        let campaign_id = campaign.id();

        let campaigns = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            fail_on_find: false,
        };

        let mut quests = InMemoryQuestRepository::default();

        let result = CreateQuest::execute(&campaigns, &mut quests, campaign_id, "   ");

        assert!(matches!(
            result,
            Err(CreateQuestError::Domain(DomainError::EmptyTitle))
        ));

        assert!(quests.quests.is_empty());
    }

    #[test]
    fn propagates_campaign_repository_errors() {
        let campaigns = InMemoryCampaignRepository {
            campaigns: Vec::new(),
            fail_on_find: true,
        };

        let mut quests = InMemoryQuestRepository::default();

        let result = CreateQuest::execute(
            &campaigns,
            &mut quests,
            CampaignId::new(),
            "Learn ownership",
        );

        assert!(matches!(
            result,
            Err(CreateQuestError::CampaignRepository(StorageError))
        ));

        assert!(quests.quests.is_empty());
    }

    #[test]
    fn propagates_quest_repository_errors() {
        let campaign = Campaign::new("Learn Rust").unwrap();
        let campaign_id = campaign.id();

        let campaigns = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            fail_on_find: false,
        };

        let mut quests = InMemoryQuestRepository {
            quests: Vec::new(),
            fail_on_insert: true,
        };

        let result = CreateQuest::execute(&campaigns, &mut quests, campaign_id, "Learn ownership");

        assert!(matches!(
            result,
            Err(CreateQuestError::QuestRepository(StorageError))
        ));

        assert!(quests.quests.is_empty());
    }
}
