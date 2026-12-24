//! Dimension portal mechanics and travel rules.

use crate::bosses::DimensionId;

#[derive(Debug, Clone)]
pub struct PortalBlock {
    pub dimension: DimensionId,
    pub frame_block: &'static str,
    pub activation_item: Option<&'static str>,
    pub min_level: Option<(SkillRequirement, u32)>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SkillRequirement {
    Augury,
    Butchery,
    Engineering,
    Extraction,
    Foraging,
    Hunter,
    Infusion,
    Innervation,
    Logger,
    Runation,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TravelResult {
    Success,
    MissingItem,
    LevelTooLow { required: u32, current: u32 },
    InvalidPortal,
    AlreadyInDimension,
}

pub fn portal_registry() -> Vec<PortalBlock> {
    vec![
        PortalBlock { dimension: DimensionId::Abyss, frame_block: "aoa3:abyss_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Barathos, frame_block: "aoa3:barathos_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Candyland, frame_block: "aoa3:candyland_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Celeve, frame_block: "aoa3:celeve_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Creeponia, frame_block: "aoa3:creeponia_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Crystevia, frame_block: "aoa3:crystevia_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Deeplands, frame_block: "aoa3:deeplands_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Dustopia, frame_block: "aoa3:dustopia_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Gardencia, frame_block: "aoa3:gardencia_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Greckon, frame_block: "aoa3:greckon_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Haven, frame_block: "aoa3:haven_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Iromine, frame_block: "aoa3:iromine_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Lborean, frame_block: "aoa3:lborean_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Lelyetia, frame_block: "aoa3:lelyetia_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Lunalus, frame_block: "aoa3:lunalus_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Mysterium, frame_block: "aoa3:mysterium_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Nowhere, frame_block: "aoa3:nowhere_portal_frame", activation_item: None, min_level: None },
        PortalBlock { dimension: DimensionId::Precasia, frame_block: "aoa3:precasia_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::Runandor, frame_block: "aoa3:runandor_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: Some((SkillRequirement::Runation, 20)) },
        PortalBlock { dimension: DimensionId::Shyrelands, frame_block: "aoa3:shyrelands_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
        PortalBlock { dimension: DimensionId::VoxPonds, frame_block: "aoa3:vox_ponds_portal_frame", activation_item: Some("aoa3:realm_travel_ticket"), min_level: None },
    ]
}

pub fn try_travel(
    portal: &PortalBlock,
    has_item: bool,
    player_level: Option<u32>,
    current_dimension: Option<DimensionId>,
) -> TravelResult {
    if current_dimension == Some(portal.dimension) {
        return TravelResult::AlreadyInDimension;
    }

    if let Some(item) = portal.activation_item {
        if !has_item {
            let _ = item;
            return TravelResult::MissingItem;
        }
    }

    if let Some((_, required_level)) = portal.min_level {
        let current = player_level.unwrap_or(0);
        if current < required_level {
            return TravelResult::LevelTooLow { required: required_level, current };
        }
    }

    TravelResult::Success
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_portal_count() {
        assert_eq!(portal_registry().len(), 21);
    }

    #[test]
    fn test_all_dimensions_have_portal() {
        let portals = portal_registry();
        let dims: Vec<_> = portals.iter().map(|p| p.dimension).collect();
        for d in DimensionId::all() {
            assert!(dims.contains(d), "{:?} has no portal", d);
        }
    }

    #[test]
    fn test_travel_success() {
        let portal = &portal_registry()[0];
        let r = try_travel(portal, true, None, None);
        assert_eq!(r, TravelResult::Success);
    }

    #[test]
    fn test_travel_missing_item() {
        let portal = &portal_registry()[0]; // Abyss needs ticket
        let r = try_travel(portal, false, None, None);
        assert_eq!(r, TravelResult::MissingItem);
    }

    #[test]
    fn test_nowhere_no_item_needed() {
        let nowhere = portal_registry().into_iter().find(|p| p.dimension == DimensionId::Nowhere).unwrap();
        let r = try_travel(&nowhere, false, None, None);
        assert_eq!(r, TravelResult::Success);
    }

    #[test]
    fn test_already_in_dimension() {
        let portal = &portal_registry()[0];
        let r = try_travel(portal, true, None, Some(portal.dimension));
        assert_eq!(r, TravelResult::AlreadyInDimension);
    }

    #[test]
    fn test_level_requirement() {
        let runandor = portal_registry().into_iter().find(|p| p.dimension == DimensionId::Runandor).unwrap();
        let r = try_travel(&runandor, true, Some(10), None);
        match r {
            TravelResult::LevelTooLow { required: 20, current: 10 } => {}
            other => panic!("expected level too low, got {:?}", other),
        }
    }

    #[test]
    fn test_level_sufficient() {
        let runandor = portal_registry().into_iter().find(|p| p.dimension == DimensionId::Runandor).unwrap();
        let r = try_travel(&runandor, true, Some(25), None);
        assert_eq!(r, TravelResult::Success);
    }
}
