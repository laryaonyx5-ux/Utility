//! Utility HUD overlays built only from the public Horizon client API.

use mod_api::{
    ClientHost, CrosshairTarget, EquipmentSlot, GuiRenderPostEvent,
};
use mod_api::prelude::{ClientInputClientHost, ClientViewClientHost, DrawContext, ItemsClientHost, ItemsHost, LivingHost, MenusClientHost};

const ARMOR_SETTING: &str = "armor_hud";
const ENTITY_SETTING: &str = "entity_hud";
const ALERT_COLOR: u32 = 0xFFFF3030;
const PANEL: u32 = 0xB0101010;
const TEXT: u32 = 0xFFFFFFFF;

pub(crate) fn render(host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
    if !host.playing() || event.gui_hidden {
        return;
    }
    if host.setting_bool(ARMOR_SETTING).unwrap_or(false) {
        render_armor(host, event);
    }
    if host.setting_bool(ENTITY_SETTING).unwrap_or(false) {
        render_target(host, event);
    }
}

fn render_armor(host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
    let Some(player) = host.local_player() else { return };
    let Some(living) = host.living(player.entity()) else { return };

    let size = event.batch.size();
    let x = 6.0;
    let mut y = size[1] * 0.5 - 64.0;
    let slots = [
        EquipmentSlot::Head,
        EquipmentSlot::Chest,
        EquipmentSlot::Legs,
        EquipmentSlot::Feet,
        EquipmentSlot::OffHand,
    ];

    for slot in slots {
        let Some(stack) = living.equipment(host, slot) else { continue };
        let max_damage = host.max_damage(stack.item()).unwrap_or(0);
        let damage = stack.damage();
        let remaining = max_damage.saturating_sub(damage);

        event.batch.fill([x, y, 108.0, 20.0], PANEL);
        let _ = event.batch.item_stack(&stack, [x + 2.0, y + 2.0], 16.0);

        let label = if max_damage > 0 {
            format!("{remaining}/{max_damage}")
        } else if slot == EquipmentSlot::OffHand && stack.count() > 1 {
            format!("x{}", stack.count())
        } else {
            host.hover_name(&stack)
        };

        let color = if max_damage > 0 && (remaining as f32) <= (max_damage as f32 * 0.20) {
            ALERT_COLOR
        } else {
            TEXT
        };
        event.batch.text(&label, [x + 22.0, y + 6.0], color, true);

        if max_damage > 0 {
            let ratio = (remaining as f32 / max_damage as f32).clamp(0.0, 1.0);
            event.batch.fill([x + 22.0, y + 15.0, 78.0, 2.0], 0xFF202020);
            event.batch.fill([x + 22.0, y + 15.0, 78.0 * ratio, 2.0], color);
            if remaining <= max_damage / 5 {
                event.batch.text("!!!", [x + 2.0, y - 6.0], ALERT_COLOR, true);
            }
        }
        y += 22.0;
    }
}

fn render_target(host: &dyn ClientHost, event: &mut RenderGuiPostEvent<'_>) {
    let Some(CrosshairTarget::Entity { entity, point }) = host.crosshair_target() else {
        return;
    };
    let Some(name) = entity.name(host) else { return };
    let Some(player) = host.local_player() else { return };
    let Some(from) = player.entity().position(host) else { return };

    let dx = point[0] - from[0];
    let dy = point[1] - from[1];
    let dz = point[2] - from[2];
    let distance = (dx * dx + dy * dy + dz * dz).sqrt();
    if !distance.is_finite() {
        return;
    }

    let draw = &mut event.batch;
    let size = draw.size();
    let title_w = draw.text_width(&name);
    let distance_text = format!("{distance:.1} m");
    let distance_w = draw.text_width(&distance_text);
    let width = title_w.max(distance_w) + 16.0;
    let x = (size[0] - width) * 0.5;
    let y = 28.0;

    draw.fill([x, y, width, 30.0], PANEL);
    draw.text(&name, [x + 8.0, y + 5.0], TEXT, true);
    draw.text(&distance_text, [x + 8.0, y + 17.0], 0xFFFFD060, true);
    // Horizon's client API intentionally does not expose another entity's health.
    // Avoid displaying fabricated hearts or health values in a client-only HUD.
    let _ = MOD_ID;
}
