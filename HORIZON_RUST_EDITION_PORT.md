# Utility — Horizon Rust Edition port

## Target

This branch is the general Horizon Rust Edition port of Utility, not a Starling fork. Target the current Horizon mod system (`horizon-mod-api`, `api = "0.2"`) and its native `.hmod` package built by `cargo horizon-mod` / the Horizon launcher.

The existing Fabric project on `main` remains the reference for original behavior. The Starling-specific `starling-rust` and `utility-horizon-native-port` branches are legacy experiments and are not the target implementation.

## Required behavior

- J: Armor HUD (armor/offhand, durability, stack counts, low-durability warning).
- K: Entity HUD (target, health/hearts, absorption; nearest visible target).
- L: Fullbright toggle.
- N: No Fog toggle.
- Hold C: zoom; wheel adjusts zoom (1x–30x, starts at 3x); FOV and mouse sensitivity remain synchronized.
- Configurable key bindings and settings; persist settings between launches.
- User-facing strings localized (English and French).

## Implementation rules

1. Use the general Horizon mod API and its documented hooks/host types first.
2. Keep the mod independent of Starling's custom hooks and source tree.
3. Keep the native Rust source in a standard Horizon mod crate, packaged as `.hmod`; do not reuse the obsolete `.hnmod` bundle or the old `[native]` mixin manifest.
4. Avoid depending on Horizon game-internal crates. Native and WASM builds should share the same API-level source where supported.
5. For any required behavior not exposed by the current public API, document the missing hook/API explicitly. Do not silently drop the feature or fake it with a UI toggle. Add a request for the missing Horizon API surface or isolate an explicitly build-pinned native extension only if the official mod model allows it.

## Acceptance checks

- `cargo horizon-mod check` and package validation pass.
- The launcher builds the native mod against the selected Horizon instance.
- All five controls work in-game, settings persist, and no feature is marked complete solely because it appears in the mod list.
- HUD targeting respects visibility/occlusion and does not crash when the player, world, target, or HUD context is unavailable.
- The final release is a Horizon-native `.hmod`, not a Starling-only package.
