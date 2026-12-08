use std::fmt;

use uuid::Uuid;

macro_rules! define_id {
    ($name:ident) => {
        #[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
        pub struct $name(Uuid);

        impl $name {
            #[expect(
                clippy::new_without_default,
                reason = "Identifiers must be explicitly generated; a default ID is misleading."
            )]
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            pub const fn from_uuid(value: Uuid) -> Self {
                Self(value)
            }

            pub const fn as_uuid(&self) -> &Uuid {
                &self.0
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }
    };
}

define_id!(CampaignId);
define_id!(QuestId);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generated_campaign_ids_are_unique() {
        let first = CampaignId::new();
        let second = CampaignId::new();

        assert_ne!(first, second);
    }

    #[test]
    fn generated_quest_ids_are_unique() {
        let first = QuestId::new();
        let second = QuestId::new();

        assert_ne!(first, second);
    }

    #[test]
    fn campaign_and_quest_ids_are_distinct_types() {
        let campaign_id = CampaignId::new();
        let quest_id = QuestId::new();

        assert_ne!(campaign_id.as_uuid(), quest_id.as_uuid());
    }
}
