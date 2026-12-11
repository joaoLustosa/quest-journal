use quest_core::{CampaignDependency, QuestDependency};

/// Defines persistence operations for dependency relationships.
pub trait DependencyRepository {
    /// Error type returned by the repository implementation.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Inserts a campaign dependency.
    ///
    /// Implementations should reject duplicate relationships.
    fn insert_campaign_dependency(
        &mut self,
        dependency: CampaignDependency,
    ) -> Result<(), Self::Error>;

    /// Retrieves all campaign dependency relationships.
    fn find_campaign_dependencies(&self) -> Result<Vec<CampaignDependency>, Self::Error>;

    /// Inserts a quest dependency.
    ///
    /// Implementations should reject duplicate relationships.
    fn insert_quest_dependency(&mut self, dependency: QuestDependency) -> Result<(), Self::Error>;

    /// Retrieves all quest dependency relationships.
    fn find_quest_dependencies(&self) -> Result<Vec<QuestDependency>, Self::Error>;
}
