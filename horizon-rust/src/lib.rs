//! Utility — general Horizon Rust Edition client mod.
//!
//! Current API-backed features:
//! - Hold C for smooth zoom, with configurable magnification and mouse turn.
//! - N toggles no-fog.
//! - Both settings are persisted by Horizon's native mod settings system.
//!
//! The HUD overlays and fullbright are not yet added; no placeholder switches
//! are exposed for them.

use mod_api::{
    self, ClientHost, ClientTickPostEvent, Hooks, KeyRegistration, Registrar, RenderFogEvent,
    SettingSpec, Zoom, ZoomEvent,
};
use mod_api::prelude::{ClientInputClientHost, ConfigClientHost, ConfigHost};

const MOD_ID: &str = "utilitymod";
const ZOOM_KEY: &str = "zoom";
const FOG_KEY: &str = "no_fog";
const ZOOM_FACTOR_SETTING: &str = "zoom_factor";
const ZOOM_TURN_SETTING: &str = "zoom_turn";

#[derive(Default)]
struct UtilityMod;

#[mod_api::horizon_mod]
impl Hooks for UtilityMod {
    fn register(&self, registrar: &mut dyn Registrar, _cx: &mod_api::RegistrationContext) {
        registrar.register_key_mapping(
            KeyRegistration::new(ZOOM_KEY, "key.keyboard.c")
                .label("key.utilitymod.zoom")
                .category("key.categories.utilitymod"),
        );
        registrar.register_key_mapping(
            KeyRegistration::new(FOG_KEY, "key.keyboard.n")
                .label("key.utilitymod.no_fog")
                .category("key.categories.utilitymod"),
        );

        let _ = registrar.register_setting(SettingSpec::toggle(
            FOG_KEY,
            "setting.utilitymod.no_fog",
            false,
        ));
        let _ = registrar.register_setting(SettingSpec::range(
            ZOOM_FACTOR_SETTING,
            "setting.utilitymod.zoom_factor",
            1.0,
            30.0,
            1.0,
            3.0,
        ));
        let _ = registrar.register_setting(SettingSpec::range(
            ZOOM_TURN_SETTING,
            "setting.utilitymod.zoom_turn",
            0.1,
            1.0,
            0.05,
            0.45,
        ));
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if host.consume_click(MOD_ID, FOG_KEY) {
            let enabled = host.setting_bool(FOG_KEY).unwrap_or(false);
            let value = if enabled { "false" } else { "true" };
            host.set_setting(MOD_ID, FOG_KEY, value);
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

        // Extend both world and render-distance fog planes. Horizon rejects
        // invalid records atomically, so keep every value finite and ordered.
        let fog = &mut event.fog;
        fog.environmental_start = -1_000_000.0;
        fog.environmental_end = 1_000_000.0;
        fog.render_distance_start = -1_000_000.0;
        fog.render_distance_end = 1_000_000.0;
        fog.sky_end = 1_000_000.0;
        fog.cloud_end = 1_000_000.0;
    }
}
