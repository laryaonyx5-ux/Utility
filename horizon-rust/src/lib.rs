//! Utility mod — general Horizon Rust Edition implementation.
//!
//! Implemented through the documented Horizon mod API:
//! - Hold C for smooth 3x zoom with reduced mouse turning.
//! - N toggles no-fog by extending the final fog distances.
//!
//! This file deliberately does not pretend the unimplemented HUD/fullbright
//! features are working. Those require additional state/render integration.

use mod_api::{self, ClientHost, Hooks, KeyRegistration, Registrar, RenderFogEvent, Zoom, ZoomEvent};
use std::sync::atomic::{AtomicBool, Ordering};

const MOD_ID: &str = "utilitymod";
const ZOOM_KEY: &str = "zoom";
const FOG_KEY: &str = "no_fog";

#[derive(Default)]
struct UtilityMod {
    no_fog: AtomicBool,
}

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
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut mod_api::ClientTickPostEvent) {
        if host.consume_click(MOD_ID, FOG_KEY) {
            let current = self.no_fog.load(Ordering::Relaxed);
            self.no_fog.store(!current, Ordering::Relaxed);
        }
    }

    fn zoom(&self, host: &dyn ClientHost, _event: &mut ZoomEvent) -> Option<Zoom> {
        if !host.playing() || !host.is_down(MOD_ID, ZOOM_KEY) {
            return None;
        }
        Some(Zoom {
            factor: 3.0,
            smooth: true,
            turn: 0.45,
        })
    }

    fn render_fog(&self, _host: &dyn ClientHost, event: &mut RenderFogEvent<'_>) {
        if !self.no_fog.load(Ordering::Relaxed) {
            return;
        }

        // Keep the fog record valid: each end is greater than its start,
        // and sky/cloud distances remain nonnegative. Horizon validates the
        // complete record before uploading it.
        let fog = &mut event.fog;
        fog.environmental_start = -1_000_000.0;
        fog.environmental_end = 1_000_000.0;
        fog.render_distance_start = -1_000_000.0;
        fog.render_distance_end = 1_000_000.0;
        fog.sky_end = 1_000_000.0;
        fog.cloud_end = 1_000_000.0;
    }
}
