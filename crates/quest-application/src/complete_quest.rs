use std::error::Error;
use std::fmt;

use quest_core::{CampaignId, QuestId};

use crate::{CampaignRepository, QuestRepository};

#[derive(Debug)]
pub enum CompleteQuestError<CampaignStoreError, QuestStoreError> {
    QuestNotFound(QuestId),
    CampaignNotFound(CampaignId),
    CampaignRepository(CampaignStoreError),
    QuestRepository(QuestStoreError),
}

impl<CampaignStoreError, QuestStoreError> fmt::Display
    for CompleteQuestError<CampaignStoreError, QuestStoreError>
where
    CampaignStoreError: fmt::Display,
    QuestStoreError: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QuestNotFound(id) => {
                write!(f, "Quest {id} was not found.")
            }
            Self::CampaignNotFound(id) => {
                write!(f, "Campaign {id} was not found.")
            }
            Self::CampaignRepository(error) => {
                write!(f, "Failed to retrieve or update campaign: {error}")
            }
            Self::QuestRepository(error) => {
                write!(f, "Failed to retrieve or update quest: {error}")
            }
        }
    }
}

impl<CampaignStoreError, QuestStoreError> Error
    for CompleteQuestError<CampaignStoreError, QuestStoreError>
where
    CampaignStoreError: Error + 'static,
    QuestStoreError: Error + 'static,
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::QuestNotFound(_) | Self::CampaignNotFound(_) => None,
            Self::CampaignRepository(error) => Some(error),
            Self::QuestRepository(error) => Some(error),
        }
    }
}

pub struct CompleteQuest;

impl CompleteQuest {
    pub fn execute<C, Q>(
        campaign_repository: &mut C,
        quest_repository: &mut Q,
        quest_id: QuestId,
    ) -> Result<QuestId, CompleteQuestError<C::Error, Q::Error>>
    where
        C: CampaignRepository,
        Q: QuestRepository,
    {
        let mut quest = quest_repository
            .find_by_id(quest_id)
            .map_err(CompleteQuestError::QuestRepository)?
            .ok_or(CompleteQuestError::QuestNotFound(quest_id))?;

        let campaign_id = quest.campaign_id();

        let mut campaign = campaign_repository
            .find_by_id(campaign_id)
            .map_err(CompleteQuestError::CampaignRepository)?
            .ok_or(CompleteQuestError::CampaignNotFound(campaign_id))?;

        // Complete the quest only if it has not already been completed.
        if !quest.is_completed() {
            quest.complete();

            quest_repository
                .update(quest)
                .map_err(CompleteQuestError::QuestRepository)?;
        }

        // Retrieve persisted quest state after completion.
        let campaign_quests = quest_repository
            .find_by_campaign_id(campaign_id)
            .map_err(CompleteQuestError::QuestRepository)?;

        // Complete the campaign only when all its quests are completed.
        // Empty campaigns remain incomplete.
        if !campaign.is_completed() && campaign.complete_if_all_quests_completed(&campaign_quests) {
            campaign_repository
                .update(campaign)
                .map_err(CompleteQuestError::CampaignRepository)?;
        }

        Ok(quest_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use quest_core::{Campaign, Quest};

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
        fail_on_update: bool,
        update_count: usize,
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
            if self.fail_on_update {
                return Err(StorageError);
            }

            let existing = self
                .campaigns
                .iter_mut()
                .find(|existing| existing.id() == campaign.id())
                .ok_or(StorageError)?;

            *existing = campaign;
            self.update_count += 1;

            Ok(())
        }

        fn find_all(&self) -> Result<Vec<Campaign>, Self::Error> {
            Ok(self.campaigns.clone())
        }
    }

    #[derive(Default)]
    struct InMemoryQuestRepository {
        quests: Vec<Quest>,
        fail_on_find: bool,
        fail_on_find_by_campaign: bool,
        fail_on_update: bool,
        update_count: usize,
    }

    impl QuestRepository for InMemoryQuestRepository {
        type Error = StorageError;

        fn insert(&mut self, quest: Quest) -> Result<(), Self::Error> {
            self.quests.push(quest);
            Ok(())
        }

        fn find_by_id(&self, id: QuestId) -> Result<Option<Quest>, Self::Error> {
            if self.fail_on_find {
                return Err(StorageError);
            }

            Ok(self.quests.iter().find(|q| q.id() == id).cloned())
        }

        fn find_by_campaign_id(&self, campaign_id: CampaignId) -> Result<Vec<Quest>, Self::Error> {
            if self.fail_on_find_by_campaign {
                return Err(StorageError);
            }

            Ok(self
                .quests
                .iter()
                .filter(|q| q.campaign_id() == campaign_id)
                .cloned()
                .collect())
        }

        fn update(&mut self, quest: Quest) -> Result<(), Self::Error> {
            if self.fail_on_update {
                return Err(StorageError);
            }

            let existing = self
                .quests
                .iter_mut()
                .find(|existing| existing.id() == quest.id())
                .ok_or(StorageError)?;

            *existing = quest;
            self.update_count += 1;

            Ok(())
        }

        fn find_all(&self) -> Result<Vec<Quest>, Self::Error> {
            Ok(self.quests.clone())
        }
    }

    #[test]
    fn completes_quest_and_campaign_when_all_quests_are_completed() {
        let campaign = Campaign::new("Learn Rust").unwrap();
        let campaign_id = campaign.id();

        let quest = Quest::new(campaign_id, "Learn ownership").unwrap();
        let quest_id = quest.id();

        let mut campaigns = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            ..Default::default()
        };

        let mut quests = InMemoryQuestRepository {
            quests: vec![quest],
            ..Default::default()
        };

        let result = CompleteQuest::execute(&mut campaigns, &mut quests, quest_id);

        assert_eq!(result.unwrap(), quest_id);
        assert!(quests.quests[0].is_completed());
        assert!(campaigns.campaigns[0].is_completed());

        assert_eq!(quests.update_count, 1);
        assert_eq!(campaigns.update_count, 1);
    }

    #[test]
    fn campaign_remains_active_while_quests_are_unfinished() {
        let campaign = Campaign::new("Learn Rust").unwrap();
        let campaign_id = campaign.id();

        let first = Quest::new(campaign_id, "Ownership").unwrap();
        let second = Quest::new(campaign_id, "Borrowing").unwrap();

        let first_id = first.id();

        let mut campaigns = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            ..Default::default()
        };

        let mut quests = InMemoryQuestRepository {
            quests: vec![first, second],
            ..Default::default()
        };

        CompleteQuest::execute(&mut campaigns, &mut quests, first_id).unwrap();

        assert!(quests.quests[0].is_completed());
        assert!(!quests.quests[1].is_completed());
        assert!(!campaigns.campaigns[0].is_completed());

        assert_eq!(campaigns.update_count, 0);
    }

    #[test]
    fn completing_quest_multiple_times_preserves_timestamps() {
        let campaign = Campaign::new("Learn Rust").unwrap();
        let campaign_id = campaign.id();

        let quest = Quest::new(campaign_id, "Learn ownership").unwrap();
        let quest_id = quest.id();

        let mut campaigns = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            ..Default::default()
        };

        let mut quests = InMemoryQuestRepository {
            quests: vec![quest],
            ..Default::default()
        };

        CompleteQuest::execute(&mut campaigns, &mut quests, quest_id).unwrap();

        let quest_timestamp = quests.quests[0].completed_at().copied();
        let campaign_timestamp = campaigns.campaigns[0].completed_at().copied();

        CompleteQuest::execute(&mut campaigns, &mut quests, quest_id).unwrap();

        assert_eq!(quests.quests[0].completed_at().copied(), quest_timestamp);
        assert_eq!(
            campaigns.campaigns[0].completed_at().copied(),
            campaign_timestamp
        );

        assert_eq!(quests.update_count, 1);
        assert_eq!(campaigns.update_count, 1);
    }

    #[test]
    fn rejects_unknown_quest() {
        let mut campaigns = InMemoryCampaignRepository::default();
        let mut quests = InMemoryQuestRepository::default();

        let quest_id = QuestId::new();

        let result = CompleteQuest::execute(&mut campaigns, &mut quests, quest_id);

        assert!(matches!(
            result,
            Err(CompleteQuestError::QuestNotFound(id)) if id == quest_id
        ));
    }

    #[test]
    fn rejects_missing_campaign() {
        let campaign_id = CampaignId::new();
        let quest = Quest::new(campaign_id, "Learn Rust").unwrap();
        let quest_id = quest.id();

        let mut campaigns = InMemoryCampaignRepository::default();

        let mut quests = InMemoryQuestRepository {
            quests: vec![quest],
            ..Default::default()
        };

        let result = CompleteQuest::execute(&mut campaigns, &mut quests, quest_id);

        assert!(matches!(
            result,
            Err(CompleteQuestError::CampaignNotFound(id))
                if id == campaign_id
        ));

        assert!(!quests.quests[0].is_completed());
        assert_eq!(quests.update_count, 0);
    }

    #[test]
    fn propagates_quest_repository_errors() {
        let campaign = Campaign::new("Learn Rust").unwrap();
        let campaign_id = campaign.id();

        let quest = Quest::new(campaign_id, "Learn ownership").unwrap();
        let quest_id = quest.id();

        let mut campaigns = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            ..Default::default()
        };

        let mut quests = InMemoryQuestRepository {
            quests: vec![quest],
            fail_on_update: true,
            ..Default::default()
        };

        let result = CompleteQuest::execute(&mut campaigns, &mut quests, quest_id);

        assert!(matches!(
            result,
            Err(CompleteQuestError::QuestRepository(StorageError))
        ));

        assert!(!quests.quests[0].is_completed());
        assert_eq!(campaigns.update_count, 0);
    }

    #[test]
    fn campaign_persistence_failure_can_be_recovered_by_retry() {
        let campaign = Campaign::new("Learn Rust").unwrap();
        let campaign_id = campaign.id();

        let quest = Quest::new(campaign_id, "Learn ownership").unwrap();
        let quest_id = quest.id();

        let mut campaigns = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            fail_on_update: true,
            ..Default::default()
        };

        let mut quests = InMemoryQuestRepository {
            quests: vec![quest],
            ..Default::default()
        };

        let first_result = CompleteQuest::execute(&mut campaigns, &mut quests, quest_id);

        assert!(matches!(
            first_result,
            Err(CompleteQuestError::CampaignRepository(StorageError))
        ));

        // Quest completion was persisted successfully.
        assert!(quests.quests[0].is_completed());

        // Campaign completion failed.
        assert!(!campaigns.campaigns[0].is_completed());

        // Retry the operation after the campaign repository recovers.
        campaigns.fail_on_update = false;

        CompleteQuest::execute(&mut campaigns, &mut quests, quest_id).unwrap();

        assert!(campaigns.campaigns[0].is_completed());

        // The quest was not redundantly updated.
        assert_eq!(quests.update_count, 1);
        assert_eq!(campaigns.update_count, 1);
    }
}
