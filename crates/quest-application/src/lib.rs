//! Application services and use cases for Quest Journal.
//!
//! This crate coordinates domain operations and persistence
//! through application-level abstractions.

pub mod campaign_repository;
pub mod complete_quest;
pub mod create_campaign;
pub mod create_quest;
pub mod dependency_repository;
pub mod get_archived_campaigns;
pub mod get_archived_quests;
pub mod get_available_campaigns;
pub mod get_available_quests;
pub mod get_weekly_quests;
pub mod quest_repository;
pub mod rename_campaign;

pub use campaign_repository::CampaignRepository;
pub use complete_quest::{CompleteQuest, CompleteQuestError};
pub use create_campaign::{CreateCampaign, CreateCampaignError};
pub use create_quest::{CreateQuest, CreateQuestError};
pub use dependency_repository::DependencyRepository;
pub use get_archived_campaigns::{GetArchivedCampaigns, GetArchivedCampaignsError};
pub use get_archived_quests::{GetArchivedQuests, GetArchivedQuestsError};
pub use get_available_campaigns::{GetAvailableCampaigns, GetAvailableCampaignsError};
pub use get_available_quests::{GetAvailableQuests, GetAvailableQuestsError};
pub use get_weekly_quests::{GetWeeklyQuests, GetWeeklyQuestsError, WeeklyQuestGroup};
pub use quest_repository::QuestRepository;
pub use rename_campaign::{RenameCampaign, RenameCampaignError};
