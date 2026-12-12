use std::error::Error;
use std::fmt;

use quest_core::QuestId;

use crate::QuestRepository;

#[derive(Debug)]
pub enum CompleteQuestError<E> {
    NotFound(QuestId),
    Repository(E),
}

impl<E: fmt::Display> fmt::Display for CompleteQuestError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => {
                write!(f, "Quest {id} was not found.")
            }
            Self::Repository(error) => {
                write!(f, "Failed to complete quest: {error}")
            }
        }
    }
}

impl<E: Error + 'static> Error for CompleteQuestError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::NotFound(_) => None,
            Self::Repository(error) => Some(error),
        }
    }
}

pub struct CompleteQuest;

impl CompleteQuest {
    pub fn execute<R>(
        repository: &mut R,
        quest_id: QuestId,
    ) -> Result<QuestId, CompleteQuestError<R::Error>>
    where
        R: QuestRepository,
    {
        let mut quest = repository
            .find_by_id(quest_id)
            .map_err(CompleteQuestError::Repository)?
            .ok_or(CompleteQuestError::NotFound(quest_id))?;

        // Completion is idempotent. Avoid unnecessary persistence writes.
        if quest.is_completed() {
            return Ok(quest_id);
        }

        quest.complete();

        repository
            .update(quest)
            .map_err(CompleteQuestError::Repository)?;

        Ok(quest_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quest_core::{CampaignId, Quest};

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
    fn completes_and_persists_quest() {
        let quest = Quest::new(CampaignId::new(), "Learn Rust").unwrap();
        let quest_id = quest.id();

        let mut repository = InMemoryQuestRepository {
            quests: vec![quest],
            ..Default::default()
        };

        let result = CompleteQuest::execute(&mut repository, quest_id);

        assert_eq!(result.unwrap(), quest_id);
        assert!(repository.quests[0].is_completed());
        assert_eq!(repository.update_count, 1);
    }

    #[test]
    fn completing_quest_multiple_times_preserves_timestamp() {
        let quest = Quest::new(CampaignId::new(), "Learn Rust").unwrap();
        let quest_id = quest.id();

        let mut repository = InMemoryQuestRepository {
            quests: vec![quest],
            ..Default::default()
        };

        CompleteQuest::execute(&mut repository, quest_id).unwrap();

        let original_timestamp = repository.quests[0].completed_at().copied();

        CompleteQuest::execute(&mut repository, quest_id).unwrap();

        assert_eq!(
            repository.quests[0].completed_at().copied(),
            original_timestamp
        );

        assert_eq!(repository.update_count, 1);
    }

    #[test]
    fn rejects_unknown_quest() {
        let mut repository = InMemoryQuestRepository::default();
        let quest_id = QuestId::new();

        let result = CompleteQuest::execute(&mut repository, quest_id);

        assert!(matches!(
            result,
            Err(CompleteQuestError::NotFound(id)) if id == quest_id
        ));

        assert_eq!(repository.update_count, 0);
    }

    #[test]
    fn propagates_repository_lookup_errors() {
        let mut repository = InMemoryQuestRepository {
            fail_on_find: true,
            ..Default::default()
        };

        let result = CompleteQuest::execute(&mut repository, QuestId::new());

        assert!(matches!(
            result,
            Err(CompleteQuestError::Repository(StorageError))
        ));
    }

    #[test]
    fn propagates_repository_update_errors() {
        let quest = Quest::new(CampaignId::new(), "Learn Rust").unwrap();
        let quest_id = quest.id();

        let mut repository = InMemoryQuestRepository {
            quests: vec![quest],
            fail_on_update: true,
            ..Default::default()
        };

        let result = CompleteQuest::execute(&mut repository, quest_id);

        assert!(matches!(
            result,
            Err(CompleteQuestError::Repository(StorageError))
        ));

        // The failed persistence operation must not alter stored state.
        assert!(!repository.quests[0].is_completed());
    }
}
