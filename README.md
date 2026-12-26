# Xenon

A standalone native Linux **PengVIn** vehicle spawner and quick-care overlay (**no VISE required**). The menu is a panel anchored to the **top of the screen**: labeled category tabs, a carousel of cards showing **each vehicle's own picture from the game files**, and a readout for the selected vehicle, under a Vice-italic neon `XENON` wordmark.

![Xenon Logo](assets/xenon_logo.png)

## Features

- **100% Standalone (No VISE):** Pure Rust `cdylib` against the vendored `sdk/pengvin-mod` ABI 1.6 SDK; no C++ toolchain required.
- **Negligible Overhead:** No game-loop detours or hooks. When closed, `tick` and `overlay` return immediately. One-time startup pattern scan locates the internal vehicle create queue (`submit`), failing safely with a message on unsupported builds.
- **Real Vehicle Pictures:** Cards show the game's own studio picture of each vehicle, read at runtime from the player's install (`data/ttdb/ui/ttdb_ui.ttpf`, `GRID_SML_L_VEH_<MODEL>` — the same pictures the game's Progress → Vehicles page shows) and decoded on a worker thread, so scrolling never waits on a decode. Xenon ships no vehicle pictures and writes none to disk. If the store cannot be found, the mod log says so and cards fall back to a plain name plate — never drawn placeholder art.
- **Top-Anchored Menu:** The panel sits at the top of the screen, not the center. All ten categories are labeled tabs (`SUPER`, `SPORTS`, `CLASSICS`, `MUSCLE`, `LUXURY`, `SUVS`, `BIKES`, `HELI`, `PLANES`, `BOATS`) between `L1`/`R1` badges, with the active tab filled in its category color. `VEHICLE`/`TUNE` mode pills, position (`3 / 9`), the `(X)` action, and the selected vehicle's name and details are always visible. Stepping past either end of the carousel slides across the seam instead of rewinding through every card.
- **High-End Vehicle Carousel (`VEHICLE`):** Curated **59 high-end vehicles** across **10 categories**:
  - Super, Sports, Sports Classics, Muscle
  - Luxury, SUVs
  - Superbikes, Helicopters, Planes, Boats
- **Quick Vehicle Care (`TUNE`):**
  - **Car Repair:** Restores body, engine health, petrol tank health, and fixes all tyres.
  - **Car Wash:** Resets vehicle dirt level and clears all dirt layers.
- **Optional Custom Card Art:** Drop PNG/JPEG/WebP images named `<model>.png`, `<model>.jpg`, or `<model>.webp` into `<mod_data_dir>/images/`; a custom image is used only when the game has no picture of that vehicle.

## Vehicle pictures: finding the game folder

Xenon looks for `data/ttdb/ui/ttdb_ui.ttpf` under the title folder PengVIn reports (and a few folders above it), then among the files the game itself has open, always preferring the largest store so a small `pack/<name>` patch layer never shadows the real one. Path components are matched case-insensitively. If pictures still do not appear, check the mod log for the `vehicle pictures …` line, then either:

- set the `XENON_GAME_DIR` environment variable to the game folder (or directly to the `ttdb_ui.ttpf` file), or
- put the game folder path in `game_folder.txt` inside Xenon's data dir.

## Controls

| Action | Keyboard | Controller |
| --- | --- | --- |
| Toggle Xenon | **F7** (rebindable in PengVIn → Mods) | **LB + D-Pad Down** |
| Switch `VEHICLE` / `TUNE` | **Up / Down** or **Tab** | **D-Pad Up / Down** |
| Browse cards | **Left / Right** | **D-Pad Left / Right** (or Left Stick) |
| Switch category (`VEHICLE`) | **Q / E** | **L1 / R1** (`LB / RB`) |
| Spawn / Apply | **Enter** or **Space** | **X / A** |
| Close | **Esc** or **Backspace** | **B** |

## Install

### As a PengVIn Source (recommended)
In PengVIn: **Mods → Sources → Add** `https://github.com/Adnan4A/xenon`, then install and enable **Xenon**.

### Build from source
```sh
cargo build --release --locked
cargo test --release --locked
```

## Attribution & Licenses

- **Xenon** is licensed under the **MIT License** (see [`LICENSE`](LICENSE)).
- Vendored [`sdk/pengvin-mod`](sdk/pengvin-mod) from [`pengvin-community-mods`](https://git.gtahub.st/pengvin-community/pengvin-community-mods) (MIT License, see `sdk/pengvin-mod/LICENSE`).
- Vehicle picture decoding uses [`bcpack-rs`](https://github.com/Ahmet-Dedeler/bcpack-rs) (MIT OR Apache-2.0), pinned in `Cargo.lock`.
- Vehicle picture naming (`GRID_SML_L_VEH_<MODEL>` and its exceptions) and the largest-store rule follow Kerosene's vehicle-pictures research (`ACDevkit/Kerosene`, MIT).
- Direct `VehicleCreateRequest` (`0xC0`-byte) layout and build `1.0.2.1` `submit` byte pattern referenced from [`letilav0/VISE`](https://github.com/letilav0/VISE) (MIT License).
- Repair, wash, and streaming native hashes verified against `Kerosene` (`ACDevkit/Kerosene`, MIT) and `Topper Trainer` (`oakboat/gta6master`, MIT).
