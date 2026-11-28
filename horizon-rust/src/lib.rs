//! Utility — general Horizon Rust Edition client mod.
//!
//! API-backed features:
//! - Hold C for smooth, configurable zoom.
//! - N toggles no-fog.
//! - J toggles the armor/offhand HUD.
//! - K toggles the crosshair target information HUD.
//! - Settings are persisted by Horizon's native settings system.
//!
//! The target HUD shows name and distance. Horizon's public client API does
//! not expose another entity's health, so it never invents health values.

mod hud;

use mod_api::{
    self, ClientHost, ClientTickPostEvent, Hooks, KeyRegistration, Registrar, RenderFogEvent,
    ColoredLight, Flow, MouseScrollingEvent, RenderGuiPostEvent, SettingSpec, VisualsEvent, Zoom, ZoomEvent,
};
use mod_api::prelude::{ClientInputClientHost, ClientViewClientHost, ConfigClientHost, ConfigHost};

const MOD_ID: &str = "utilitymod";
const ZOOM_KEY: &str = "zoom";
const FOG_KEY: &str = "no_fog";
const ARMOR_KEY: &str = "armor_hud";
const ENTITY_KEY: &str = "entity_hud";
const LIGHT_KEY: &str = "fullbright";
const ZOOM_FACTOR_SETTING: &str = "zoom_factor";
const ZOOM_TURN_SETTING: &str = "zoom_turn";

#[derive(Default)]
struct UtilityMod;

#[mod_api::horizon_mod]
impl Hooks for UtilityMod {
    fn register(&self, registrar: &mut dyn Registrar, _cx: &mod_api::RegistrationContext) {
        for (id, key, label) in [
            (ZOOM_KEY, "key.keyboard.c", "key.utilitymod.zoom"),
            (FOG_KEY, "key.keyboard.n", "key.utilitymod.no_fog"),
            (ARMOR_KEY, "key.keyboard.j", "key.utilitymod.armor_hud"),
            (ENTITY_KEY, "key.keyboard.k", "key.utilitymod.entity_hud"),
            (LIGHT_KEY, "key.keyboard.l", "key.utilitymod.fullbright"),
        ] {
            registrar.register_key_mapping(
                KeyRegistration::new(id, key)
                    .label(label)
                    .category("key.categories.utilitymod"),
            );
        }

        for setting in [
            SettingSpec::toggle(FOG_KEY, "setting.utilitymod.no_fog", false),
            SettingSpec::toggle(ARMOR_KEY, "setting.utilitymod.armor_hud", false),
            SettingSpec::toggle(ENTITY_KEY, "setting.utilitymod.entity_hud", false),
            SettingSpec::toggle(LIGHT_KEY, "setting.utilitymod.fullbright", false),
            SettingSpec::range(
                ZOOM_FACTOR_SETTING,
                "setting.utilitymod.zoom_factor",
                1.0,
                30.0,
                1.0,
                3.0,
            ),
            SettingSpec::range(
                ZOOM_TURN_SETTING,
                "setting.utilitymod.zoom_turn",
                0.1,
                1.0,
                0.05,
                0.45,
            ),
        ] {
            let _ = registrar.register_setting(setting);
        }
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        for key in [FOG_KEY, ARMOR_KEY, ENTITY_KEY, LIGHT_KEY] {
            if host.consume_click(MOD_ID, key) {
                let enabled = host.setting_bool(key).unwrap_or(false);
                let value = if enabled { "false" } else { "true" };
                host.set_setting(MOD_ID, key, value);
            }
        }
    }

    fn zoom(&self, host: &dyn ClientHost, _event: &mut ZoomEvent) -> Option<Zoom> {
        if !host.playing() || !host.is_down(MOD_ID, ZOOM_KEY) {
            return None;
        }

        let factor = host.setting_f64(ZOOM_FACTOR_SETTING).unwrap_or(3.0).clamp(1.0, 30.0);
        let turn = host.setting_f64(ZOOM_TURN_SETTING).unwrap_or(0.45).clamp(0.1, 1.0);
        Some(Zoom {
            factor: factor as f32,
            smooth: true,
            turn: turn as f32,
        })
    }

    fn render_fog(&self, host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        if !host.setting_bool(FOG_KEY).unwrap_or(false) {
            return;
        }

        let fog = &mut event.fog;
        fog.environmental_start = -1_000_000.0;
        fog.environmental_end = 1_000_000.0;
        fog.render_distance_start = -1_000_000.0;
        fog.render_distance_end = 1_000_000.0;
        fog.sky_end = 1_000_000.0;
        fog.cloud_end = 1_000_000.0;
    }


    fn mouse_scrolling(
        &self,
        host: &mut dyn ClientHost,
        event: &mut MouseScrollingEvent,
    ) -> Flow {
        if !host.playing() || !host.is_down(MOD_ID, ZOOM_KEY) || event.accumulated[1] == 0 {
            return Flow::Continue;
        }

        let current = host.setting_f64(ZOOM_FACTOR_SETTING).unwrap_or(3.0);
        let next = (current + f64::from(event.accumulated[1])).clamp(1.0, 30.0);
        host.set_setting(MOD_ID, ZOOM_FACTOR_SETTING, &next.to_string());
        Flow::Cancel
    }

    fn gui_render_post(&self, host: &dyn ClientHost, event: &mut GuiRenderPostEvent<'_>) {
        hud::render(host, event);
    }
}
