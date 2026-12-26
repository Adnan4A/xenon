# Xenon — Design Spec

> **Update (2026-12-26, v0.2.0):** the centered frosted ribbon, gradient
> cards, and drawn silhouettes below were replaced after in-game review.
> The menu is now a panel anchored to the top of the screen with labeled
> category tabs, and cards show each vehicle's own picture decoded at
> runtime from the player's `data/ttdb/ui/ttdb_ui.ttpf`
> (`GRID_SML_L_VEH_<MODEL>`, via bcpack-rs) — no pictures shipped, no
> placeholder art. The catalog is 59 vehicles. The rest of this spec is
> the original design record; the README describes the current UI.

**Date:** 2026-12-25
**Name:** Xenon (`xenon`, library `libxenon.so`)
**Platform:** Native Linux PengVIn mod (Rust `cdylib`, ABI `1.6`, zero external runtime dependencies — **no VISE**)

## Intent

Build a standalone, lightweight native PengVIn vehicle spawner and quick-care overlay inspired by a frosted horizontal console carousel ribbon, styled with a **Vice italic** `XENON` neon wordmark. Unlike full trainers, Xenon focuses exclusively on **high-end vehicles by category** and **car repair / car wash** so it stays fast, uncluttered, and easy to use with a controller or keyboard.

## Goals

1. **Zero VISE dependency:** Standalone Rust `cdylib` using the vendored `sdk/pengvin-mod` crate so the repo can be added directly as a PengVIn mod source and built with `cargo build --release --locked`.
2. **Negligible performance impact:** No game-loop detours/hooks; `tick` and `overlay` return immediately when closed; one-time startup signature scan for the vehicle create queue `submit` function.
3. **Frosted horizontal carousel UI:** Translucent fading horizontal strip with:
   - **Vice italic `XENON` logo** (neon pink-to-gold italic wordmark, embedded as PNG).
   - **Two-mode left rail:** `VEHICLE` and `TUNE` (connected vertical rail with active glowing dot).
   - **Card carousel:** Glossy rounded cards with per-category gradient tints, crisp minimalist category silhouettes/badges, make + model labels, glowing pink-to-gold active selection border, chevron arrows `<` / `>`, and automatic loading of optional user-supplied `images/<model>.png|.webp` files from `host.data_dir()`.
   - **`L1`/`R1` slider bar** (categories in `VEHICLE` mode) and **action readout** (`X` / `Enter` prompt, active vehicle/action title, category, spec subtitle).
4. **Curated high-end catalog:** 57 high-end vehicles across 10 categories sourced from `sdk/pengvin-mod/src/vehicles.rs` (Super, Sports, Sports Classics, Muscle, Luxury Coupes & Sedans, Luxury SUVs & Pickups, Superbikes, Helicopters, Planes, Boats), excluding vans, buses, trailers, utility, industrial, and bicycles.
5. **Quick `TUNE` care actions:** Exactly two cards for the player's current vehicle (`GET_VEHICLE_PED_IS_USING`):
   - **Car Repair** (`SET_VEHICLE_FIXED`, `SET_VEHICLE_ENGINE_HEALTH(1000)`, `SET_VEHICLE_PETROL_TANK_HEALTH(1000)`, `SET_VEHICLE_TYRE_FIXED` for wheels `0..8`).
   - **Car Wash** (`SET_VEHICLE_DIRT_LEVEL(0.0)`, `_RESET_ALL_VEHICLE_DIRT`).
6. **Rebindable input:** Default toggle `F7` or `LB + D-Pad Down` via PengVIn Actions API; keyboard (`Arrows`, `Q`/`E`, `Tab`, `Enter`, `Esc`) and gamepad (`D-Pad`, `L1`/`R1`, `Up`/`Down`, `X`/`A`, `B`/`Circle`) while open, consuming navigation inputs from the title.

## Non-Goals (v1)

- No radio control or `ON DEMAND` mode.
- No stance, paint, parts, preset, or performance sliders.
- No VISE dependency or C++ toolchain.
- No bundling of unlicensed third-party vehicle renders.

## Approaches Considered

1. **Pure Rust calling game natives directly (chosen):** Zero C++ dependencies, tiny `.so`, fault-guarded `host.memory().call_win64` for the `0xC0`-byte `VehicleCreateRequest` queue `submit` function, direct `host.natives()` calls for model streaming, repair, and wash.
2. **Pull in Kerosene's C++ `vehmods` subsystem (rejected):** Adds C++ build complexity, unused trainer code, and extra build-specific offsets beyond repair/wash.
3. **Require VISE (rejected):** Violates the goal of keeping Xenon a standalone project with no external mod dependency.

## Constraints & Conventions

- `Cargo.toml` package `xenon`, `edition = "2024"`, `crate-type = ["cdylib"]`, `[profile.quick]` inheriting `release` with `lto = "off"`, `incremental = true`, zero external crates beyond vendored `pengvin-mod`.
- `mod.toml` keeps `enabled = false`, `abi = "1.6"`, title-neutral wording (no game/publisher/executable names), identical version across `Cargo.toml`, `Cargo.lock`, and `mod.toml`.
- `nm -D --defined-only` exports only `pengvin_mod_entry`.
- MIT license with clear attribution to:
  - `pengvin-community-mods` (`sdk/pengvin-mod`, MIT)
  - `letilav0/VISE` (MIT — `submit` byte pattern & `0xC0`-byte `VehicleCreateRequest` layout for build `1.0.2.1`)
  - `Kerosene` & `Topper Trainer` (MIT — verified repair/wash/streaming native hashes & GUID layout)

## Architecture

- `src/catalog.rs` — Curated high-end vehicle roster (10 categories, 57 entries backed by `pengvin_mod::vehicles::vehicle_by_model`), plus `TUNE` card definitions (`Car Repair`, `Car Wash`).
- `src/state.rs` — Pure UI/navigation state machine (open/closed, mode `VEHICLE`/`TUNE`, category index, selected card index, smooth scroll offset, status toast text, pending async spawn/tune action queue). Fully unit-testable without a running title.
- `src/game.rs` — Direct PengVIn native wrappers (128-bit GUIDs, `Vector3` unpacking, async model streaming + `VehicleCreateRequest` `#[repr(C, align(16))]` layout & `submit` pattern scan for build `1.0.2.1`, fault-guarded `call_win64`, Car Repair & Car Wash execution). Safe no-op with clear toast/log if `submit` isn't found on an unsupported title build.
- `src/render.rs` — Frosted horizontal ribbon overlay renderer: Vice-italic `XENON` PNG logo (`include_bytes!`), left mode rail, clipped card carousel with gradient tints + vector silhouette icons + optional `images/<model>.png|.webp` disk overrides, glowing active card border, `L1`/`R1` slider track, bottom detail readout, action hint.
- `src/lib.rs` — `NativeMod` entry point, action/hotkey registration (`F7`, `LB + D-Pad Down`), `on_key`/`on_gamepad` handling, `tick` dispatch, `overlay` render.
