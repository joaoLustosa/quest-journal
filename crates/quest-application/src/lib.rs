//! Application services and use cases for Quest Journal.
//!
//! This crate coordinates domain operations and persistence
//! through application-level abstractions.

pub mod campaign_repository;
pub mod quest_repository;

pub use campaign_repository::CampaignRepository;
pub use quest_repository::QuestRepository;
