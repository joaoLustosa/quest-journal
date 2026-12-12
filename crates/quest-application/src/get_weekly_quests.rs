use std::error::Error;
use std::fmt;

use quest_core::{CampaignId, Quest, WeekRange};

use crate::QuestRepository;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct WeeklyQuestGroup {
    campaign_id: CampaignId,
    quests: Vec<Quest>,
}

impl WeeklyQuestGroup {
    pub const fn campaign_id(&self) -> CampaignId {
        self.campaign_id
    }

    pub fn quests(&self) -> &[Quest] {
        &self.quests
    }
}

#[derive(Debug)]
pub enum GetWeeklyQuestsError<E> {
    Repository(E),
}

impl<E: fmt::Display> fmt::Display for GetWeeklyQuestsError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Repository(error) => {
                write!(f, "Failed to retrieve weekly quests: {error}")
            }
        }
    }
}

impl<E: Error + 'static> Error for GetWeeklyQuestsError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Repository(error) => Some(error),
        }
    }
}

pub struct GetWeeklyQuests;

impl GetWeeklyQuests {
    pub fn execute<R>(
        repository: &R,
        week: WeekRange,
    ) -> Result<Vec<WeeklyQuestGroup>, GetWeeklyQuestsError<R::Error>>
    where
        R: QuestRepository,
    {
        let quests = repository
            .find_all()
            .map_err(GetWeeklyQuestsError::Repository)?;

        let groups = week.group_unfinished_quests(&quests);

        let result = groups
            .into_iter()
            .map(|group| WeeklyQuestGroup {
                campaign_id: group.campaign_id(),
                quests: group
                    .quests()
                    .iter()
                    .map(|quest| (*quest).clone())
                    .collect(),
            })
            .collect();

        Ok(result)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use chrono::NaiveDate;
    use quest_core::{Deadline, QuestId};

    use std::error::Error;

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

    fn date(day: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, day).unwrap()
    }

    #[test]
    fn returns_unfinished_quests_grouped_by_campaign() {
        let first_campaign = CampaignId::new();
        let second_campaign = CampaignId::new();

        let mut first = Quest::new(first_campaign, "First quest").unwrap();
        let mut second = Quest::new(second_campaign, "Second campaign").unwrap();
        let mut third = Quest::new(first_campaign, "Third quest").unwrap();

        first.set_deadline(Some(Deadline::new(date(7), None)));
        second.set_deadline(Some(Deadline::new(date(10), None)));
        third.set_deadline(Some(Deadline::new(date(13), None)));

        let mut completed = Quest::new(first_campaign, "Completed").unwrap();
        completed.set_deadline(Some(Deadline::new(date(9), None)));
        completed.complete();

        let mut outside_week = Quest::new(first_campaign, "Next week").unwrap();

        outside_week.set_deadline(Some(Deadline::new(date(14), None)));

        let undated = Quest::new(first_campaign, "Undated").unwrap();

        let repository = InMemoryQuestRepository {
            quests: vec![first, second, third, completed, outside_week, undated],
            fail_on_find: false,
        };

        let week = WeekRange::containing(date(9)).unwrap();

        let groups = GetWeeklyQuests::execute(&repository, week).unwrap();

        assert_eq!(groups.len(), 2);

        assert_eq!(groups[0].campaign_id(), first_campaign);
        assert_eq!(groups[1].campaign_id(), second_campaign);

        let first_titles = groups[0]
            .quests()
            .iter()
            .map(|quest| quest.title())
            .collect::<Vec<_>>();

        assert_eq!(first_titles, vec!["First quest", "Third quest"]);

        assert_eq!(groups[1].quests()[0].title(), "Second campaign");
    }

    #[test]
    fn includes_overdue_quests_within_the_current_week() {
        let campaign_id = CampaignId::new();

        let mut quest = Quest::new(campaign_id, "Overdue quest").unwrap();
        quest.set_deadline(Some(Deadline::new(date(7), None)));

        let repository = InMemoryQuestRepository {
            quests: vec![quest],
            fail_on_find: false,
        };

        let week = WeekRange::containing(date(9)).unwrap();

        let groups = GetWeeklyQuests::execute(&repository, week).unwrap();

        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].quests()[0].title(), "Overdue quest");
    }

    #[test]
    fn returns_empty_when_no_quests_match() {
        let campaign_id = CampaignId::new();

        let mut quest = Quest::new(campaign_id, "Future quest").unwrap();
        quest.set_deadline(Some(Deadline::new(date(14), None)));

        let repository = InMemoryQuestRepository {
            quests: vec![quest],
            fail_on_find: false,
        };

        let week = WeekRange::containing(date(9)).unwrap();

        let groups = GetWeeklyQuests::execute(&repository, week).unwrap();

        assert!(groups.is_empty());
    }

    #[test]
    fn propagates_repository_errors() {
        let repository = InMemoryQuestRepository {
            quests: Vec::new(),
            fail_on_find: true,
        };

        let week = WeekRange::containing(date(9)).unwrap();

        let result = GetWeeklyQuests::execute(&repository, week);

        assert!(matches!(
            result,
            Err(GetWeeklyQuestsError::Repository(StorageError))
        ));
    }
}
