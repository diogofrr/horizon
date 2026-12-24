use mod_api::{Flow, HostSide, Text, UseItemOnBlockEvent, UsePhase};
use crate::dimensions::{self, TravelResult};

pub fn handle_use_item_on_block(
    host: HostSide,
    event: &mut UseItemOnBlockEvent<'_>,
) -> Flow {
    if event.phase != UsePhase::Block {
        return Flow::Continue;
    }
    let HostSide::Server(host) = host else {
        return Flow::Continue;
    };

    let click = event.click;

    let player = match host.player(click.player) {
        Some(p) => p,
        None => return Flow::Continue,
    };

    let level = match player.level(host) {
        Some(l) => l,
        None => return Flow::Continue,
    };

    let clicked_block = match level.block(host, click.pos) {
        Some(key) => key,
        None => return Flow::Continue,
    };

    let block_name = clicked_block.id(host);

    let portals = dimensions::portal_registry();
    let portal = match portals.iter().find(|p| p.frame_block == block_name) {
        Some(p) => p,
        None => return Flow::Continue,
    };

    let has_item = portal.activation_item.map_or(true, |item_id| {
        click.stack.map_or(false, |s| {
            let held_id = s.item().id(host);
            held_id == item_id
        })
    });

    let result = dimensions::try_travel(portal, has_item, None, None);

    match result {
        TravelResult::Success => {
            let dim_name = format!("{:?}", portal.dimension);
            let _ = player.tell(host, Text::literal(format!("Travelling to {}...", dim_name)));
            event.cancelled = true;
            Flow::Cancel
        }
        TravelResult::MissingItem => {
            let _ = player.tell(
                host,
                Text::literal("You need a Realm Travel Ticket to use this portal."),
            );
            Flow::Continue
        }
        TravelResult::LevelTooLow { required, current } => {
            let _ = player.tell(
                host,
                Text::literal(format!(
                    "You need level {} to enter this dimension (current: {}).",
                    required, current
                )),
            );
            Flow::Continue
        }
        _ => Flow::Continue,
    }
}

#[cfg(test)]
mod tests {
    use crate::dimensions::portal_registry;

    #[test]
    fn all_portals_have_frame_block() {
        for portal in portal_registry() {
            assert!(
                portal.frame_block.starts_with("aoa3:"),
                "{:?} portal has wrong frame block prefix",
                portal.dimension
            );
        }
    }

    #[test]
    fn most_portals_require_ticket() {
        let portals = portal_registry();
        let with_ticket = portals
            .iter()
            .filter(|p| p.activation_item == Some("aoa3:realm_travel_ticket"))
            .count();
        assert!(with_ticket >= 18);
    }
}
