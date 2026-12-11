use quest_core::{Campaign, CampaignId};

/// Defines persistence operations for campaigns.
pub trait CampaignRepository {
    /// Error type returned by the repository implementation.
    type Error: std::error::Error + Send + Sync + 'static;

    /// Inserts a new campaign.
    ///
    /// Implementations should reject campaigns whose IDs already exist.
    fn insert(&mut self, campaign: Campaign) -> Result<(), Self::Error>;

    /// Retrieves a campaign by its identifier.
    ///
    /// Returns `None` when the campaign does not exist.
    fn find_by_id(&self, id: CampaignId) -> Result<Option<Campaign>, Self::Error>;

    /// Updates an existing campaign.
    ///
    /// Implementations should report an error if the campaign does not exist.
    fn update(&mut self, campaign: Campaign) -> Result<(), Self::Error>;

    /// Retrieves all campaigns, including completed campaigns.
    ///
    /// Completed campaigns are retained for the archive.
    fn find_all(&self) -> Result<Vec<Campaign>, Self::Error>;
}
