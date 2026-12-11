use quest_core::{CampaignId, Quest, QuestId};

/// Defines persistence operations for quests.
pub trait QuestRepository {
    /// Error type returned by the repository implementation.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Inserts a new quest.
    ///
    /// Implementations should reject quests whose IDs already exist.
    fn insert(&mut self, quest: Quest) -> Result<(), Self::Error>;

    /// Retrieves a quest by its identifier.
    ///
    /// Returns `None` when the quest does not exist.
    fn find_by_id(&self, id: QuestId) -> Result<Option<Quest>, Self::Error>;

    /// Retrieves all quests belonging to a campaign.
    ///
    /// Includes completed quests.
    fn find_by_campaign_id(&self, campaign_id: CampaignId) -> Result<Vec<Quest>, Self::Error>;

    /// Updates an existing quest.
    ///
    /// Implementations should report an error if the quest does not exist.
    fn update(&mut self, quest: Quest) -> Result<(), Self::Error>;

    /// Retrieves all quests, including completed quests.
    fn find_all(&self) -> Result<Vec<Quest>, Self::Error>;
}
