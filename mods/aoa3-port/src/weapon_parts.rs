use mod_api::{
    self, ClientHost, HostSide, HurtEnemyEvent, InteractionResult, InventoryTickEvent,
    ItemPart, ServerHost, Text, TooltipEvent, UseItemEvent,
};
use crate::rules::ResourceKind;

pub struct AoaGunPart;

#[mod_api::horizon_part]
impl ItemPart for AoaGunPart {
    fn use_item(
        &self,
        host: HostSide,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let holder = mod_api::Holder::Entity(event.player_entity_id as u32);
        let cost = 5.0;
        if let Ok(mut resources) = crate::RESOURCES.get(host, holder) {
            let enough = resources
                .iter()
                .any(|r| matches!(r.kind, ResourceKind::Energy) && r.current >= cost);
            if !enough {
                return Some(InteractionResult::Fail);
            }
            for res in &mut resources {
                if matches!(res.kind, ResourceKind::Energy) {
                    res.current = (res.current - cost).max(0.0);
                }
            }
            let _ = crate::RESOURCES.set(host, holder, resources);
        }
        if let Some(player) = host.player(event.player) {
            player.set_item_cooldown(host, "aoa3:guns", 8);
        }
        Some(InteractionResult::Consume)
    }

    fn inventory_tick(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut InventoryTickEvent<'_>,
    ) {
    }

    fn tooltip(
        &self,
        _host: &dyn ClientHost,
        event: &mut TooltipEvent<'_>,
    ) {
        event.lines.push((
            Text::literal("AoA Ranged Weapon"),
            0xFF_AA_AA_AAu32,
        ));
    }
}

pub struct AoaStaffPart;

#[mod_api::horizon_part]
impl ItemPart for AoaStaffPart {
    fn use_item(
        &self,
        host: HostSide,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else {
            return None;
        };
        let holder = mod_api::Holder::Entity(event.player_entity_id as u32);
        let cost = 10.0;
        if let Ok(mut resources) = crate::RESOURCES.get(host, holder) {
            let enough = resources
                .iter()
                .any(|r| matches!(r.kind, ResourceKind::Spirit) && r.current >= cost);
            if !enough {
                return Some(InteractionResult::Fail);
            }
            for res in &mut resources {
                if matches!(res.kind, ResourceKind::Spirit) {
                    res.current = (res.current - cost).max(0.0);
                }
            }
            let _ = crate::RESOURCES.set(host, holder, resources);
        }
        if let Some(player) = host.player(event.player) {
            player.set_item_cooldown(host, "aoa3:staves", 24);
        }
        Some(InteractionResult::Consume)
    }

    fn tooltip(
        &self,
        _host: &dyn ClientHost,
        event: &mut TooltipEvent<'_>,
    ) {
        event.lines.push((
            Text::literal("AoA Staff - Consumes Spirit"),
            0xFF_AA_FF_AAu32,
        ));
    }
}

pub struct AoaMeleePart;

#[mod_api::horizon_part]
impl ItemPart for AoaMeleePart {
    fn hurt_enemy(
        &self,
        _host: &mut dyn ServerHost,
        _event: &mut HurtEnemyEvent<'_>,
    ) {
    }

    fn tooltip(
        &self,
        _host: &dyn ClientHost,
        event: &mut TooltipEvent<'_>,
    ) {
        event.lines.push((
            Text::literal("AoA Melee Weapon"),
            0xFF_FF_AA_AAu32,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gun_part_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<AoaGunPart>();
    }

    #[test]
    fn staff_part_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<AoaStaffPart>();
    }

    #[test]
    fn melee_part_is_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<AoaMeleePart>();
    }
}
