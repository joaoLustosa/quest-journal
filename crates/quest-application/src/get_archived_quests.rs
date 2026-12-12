use std::error::Error;
use std::fmt;

use quest_core::Quest;

use crate::QuestRepository;

#[derive(Debug)]
pub enum GetArchivedQuestsError<E> {
    Repository(E),
}

impl<E: fmt::Display> fmt::Display for GetArchivedQuestsError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Repository(error) => {
                write!(f, "Failed to retrieve archived quests: {error}")
            }
        }
    }
}

impl<E: Error + 'static> Error for GetArchivedQuestsError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Repository(error) => Some(error),
        }
    }
}

pub struct GetArchivedQuests;

impl GetArchivedQuests {
    pub fn execute<R>(repository: &R) -> Result<Vec<Quest>, GetArchivedQuestsError<R::Error>>
    where
        R: QuestRepository,
    {
        let quests = repository
            .find_all()
            .map_err(GetArchivedQuestsError::Repository)?;

        Ok(quests.into_iter().filter(Quest::is_completed).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use quest_core::{CampaignId, QuestId};

    #[derive(Debug)]
    struct StorageError;

    impl fmt::Display for StorageError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "Storage operation failed")
        }
    }

    impl Error for StorageError {}

    #[derive(Default)]
    struct InMemoryQuestRepository {
        quests: Vec<Quest>,
        fail_on_find: bool,
    }

    impl QuestRepository for InMemoryQuestRepository {
        type Error = StorageError;

        fn insert(&mut self, quest: Quest) -> Result<(), Self::Error> {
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
            if self.fail_on_find {
                return Err(StorageError);
            }

            Ok(self.quests.clone())
        }
    }

    fn completed_quest(campaign_id: CampaignId, title: &str) -> Quest {
        let mut quest = Quest::new(campaign_id, title).unwrap();
        quest.complete();
        quest
    }

    #[test]
    fn returns_only_completed_quests() {
        let campaign_id = CampaignId::new();

        let completed = completed_quest(campaign_id, "Completed quest");
        let completed_id = completed.id();

        let active = Quest::new(campaign_id, "Active quest").unwrap();

        let repository = InMemoryQuestRepository {
            quests: vec![active, completed],
            fail_on_find: false,
        };

        let result = GetArchivedQuests::execute(&repository).unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id(), completed_id);
        assert!(result[0].is_completed());
    }

    #[test]
    fn returns_empty_when_no_quests_are_completed() {
        let campaign_id = CampaignId::new();

        let repository = InMemoryQuestRepository {
            quests: vec![
                Quest::new(campaign_id, "First quest").unwrap(),
                Quest::new(campaign_id, "Second quest").unwrap(),
            ],
            fail_on_find: false,
        };

        let result = GetArchivedQuests::execute(&repository).unwrap();

        assert!(result.is_empty());
    }

    #[test]
    fn preserves_repository_order() {
        let campaign_id = CampaignId::new();

        let first = completed_quest(campaign_id, "First");
        let second = completed_quest(campaign_id, "Second");

        let first_id = first.id();
        let second_id = second.id();

        let repository = InMemoryQuestRepository {
            quests: vec![first, second],
            fail_on_find: false,
        };

        let result = GetArchivedQuests::execute(&repository).unwrap();

        assert_eq!(result[0].id(), first_id);
        assert_eq!(result[1].id(), second_id);
    }

    #[test]
    fn propagates_repository_errors() {
        let repository = InMemoryQuestRepository {
            quests: Vec::new(),
            fail_on_find: true,
        };

        let result = GetArchivedQuests::execute(&repository);

        assert!(matches!(
            result,
            Err(GetArchivedQuestsError::Repository(StorageError))
        ));
    }
}
