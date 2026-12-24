//! HUD overlay logic for resource bars (R4).
//! Pure rendering data — the actual drawing happens via `register_gui_layers` hook.

use crate::rules::{ResourceKind, ResourceState};

#[derive(Debug, Clone)]
pub struct ResourceBarData {
    pub kind: ResourceKind,
    pub fraction: f64,
    pub current: f64,
    pub max: f64,
    pub color: BarColor,
    pub flash: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BarColor {
    Yellow,
    Red,
    Blue,
}

impl BarColor {
    pub fn rgba(&self) -> [f32; 4] {
        match self {
            Self::Yellow => [1.0, 0.85, 0.0, 0.9],
            Self::Red => [0.9, 0.15, 0.1, 0.9],
            Self::Blue => [0.2, 0.5, 1.0, 0.9],
        }
    }
}

pub fn bar_color(kind: ResourceKind) -> BarColor {
    match kind {
        ResourceKind::Energy => BarColor::Yellow,
        ResourceKind::Rage => BarColor::Red,
        ResourceKind::Spirit => BarColor::Blue,
    }
}

pub fn resource_bar(res: &ResourceState) -> ResourceBarData {
    let fraction = if res.max > 0.0 {
        (res.current / res.max).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let flash = match res.kind {
        ResourceKind::Energy => fraction < 0.15,
        ResourceKind::Rage => fraction > 0.85,
        ResourceKind::Spirit => fraction < 0.10,
    };
    ResourceBarData {
        kind: res.kind,
        fraction,
        current: res.current,
        max: res.max,
        color: bar_color(res.kind),
        flash,
    }
}

pub fn all_resource_bars(resources: &[ResourceState]) -> Vec<ResourceBarData> {
    resources.iter().map(resource_bar).collect()
}

/// Bar position on screen (pixels from bottom-left of hotbar area).
/// Bars stack vertically above the hotbar.
pub fn bar_position(index: usize) -> (i32, i32) {
    let x = -91; // left edge of hotbar, centered
    let y_base = 39 + 4; // above hotbar + gap
    let y = y_base + (index as i32) * 7; // 5px bar + 2px gap
    (x, y)
}

/// Bar dimensions in pixels.
pub const BAR_WIDTH: u32 = 182; // matches hotbar width
pub const BAR_HEIGHT: u32 = 5;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::{ENERGY_MAX, RAGE_MAX};

    #[test]
    fn test_energy_bar_yellow() {
        assert_eq!(bar_color(ResourceKind::Energy), BarColor::Yellow);
    }

    #[test]
    fn test_rage_bar_red() {
        assert_eq!(bar_color(ResourceKind::Rage), BarColor::Red);
    }

    #[test]
    fn test_spirit_bar_blue() {
        assert_eq!(bar_color(ResourceKind::Spirit), BarColor::Blue);
    }

    #[test]
    fn test_bar_fraction_clamped() {
        let res = ResourceState::energy();
        let bar = resource_bar(&res);
        assert!((bar.fraction - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_bar_fraction_half() {
        let mut res = ResourceState::energy();
        res.current = ENERGY_MAX / 2.0;
        let bar = resource_bar(&res);
        assert!((bar.fraction - 0.5).abs() < 0.001);
    }

    #[test]
    fn test_energy_flash_when_low() {
        let mut res = ResourceState::energy();
        res.current = ENERGY_MAX * 0.1;
        let bar = resource_bar(&res);
        assert!(bar.flash);
    }

    #[test]
    fn test_energy_no_flash_when_ok() {
        let res = ResourceState::energy();
        let bar = resource_bar(&res);
        assert!(!bar.flash);
    }

    #[test]
    fn test_rage_flash_when_high() {
        let mut res = ResourceState::rage();
        res.current = RAGE_MAX * 0.9;
        let bar = resource_bar(&res);
        assert!(bar.flash);
    }

    #[test]
    fn test_all_bars_returns_three() {
        let resources = vec![
            ResourceState::energy(),
            ResourceState::rage(),
            ResourceState::spirit(),
        ];
        let bars = all_resource_bars(&resources);
        assert_eq!(bars.len(), 3);
    }

    #[test]
    fn test_bar_positions_stack() {
        let (_, y0) = bar_position(0);
        let (_, y1) = bar_position(1);
        let (_, y2) = bar_position(2);
        assert!(y1 > y0);
        assert!(y2 > y1);
    }
}
