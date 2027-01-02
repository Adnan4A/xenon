# Xenon

A standalone native Linux **PengVIn** vehicle spawner and quick-care overlay (**no VISE required**). The menu is the frosted horizontal carousel ribbon anchored to the **top of the screen, full width left to right**: `VEHICLE` / `TUNE` rail on the left, square gradient cards showing **each vehicle's own picture from the game files** laid out **left to right from the active card** (active card anchored at the left, not centered), `(X) SPAWN VEHICLE` on the right, the `L1`/`R1` category scrubber with the **category name** beside it and a left-aligned readout below, under a Vice-italic neon `XENON` wordmark.

![Xenon Logo](assets/xenon_logo.png)

## Features

- **100% Standalone (No VISE):** Pure Rust `cdylib` against the vendored `sdk/pengvin-mod` ABI 1.6 SDK; no C++ toolchain required.
- **Negligible Overhead:** No game-loop detours or hooks. When closed, `tick` and `overlay` return immediately. One-time startup pattern scan locates the internal vehicle create queue (`submit`), failing safely with a message on unsupported builds.
- **Real Vehicle Pictures:** Cards show the game's own studio picture of each vehicle, read at runtime from the player's install (`data/ttdb/ui/ttdb_ui.ttpf`, `GRID_SML_L_VEH_<MODEL>` — the same pictures the game's Progress → Vehicles page shows) and decoded on a worker thread, so scrolling never waits on a decode. Xenon ships no vehicle pictures and writes none to disk. If the store cannot be found, the mod log says so and cards fall back to a plain name plate — never drawn placeholder art.
- **Top-Anchored Ribbon:** The frosted ribbon runs the full width of the screen at the top, not the center and not a floating panel. Left rail switches `VEHICLE` / `TUNE`; the carousel runs **left to right** with the active card anchored on the left (following cards sit to its right) instead of centering the selection; the active card swaps to the Vice magenta-to-gold gradient with a double highlight border; `L1`/`R1` scrub through categories and the active **category name** is shown beside the scrubber; stepping past either end slides across the seam instead of rewinding through every card.
- **Kerosene-Style Placement:** Tries clear road-node kerbside slots first (for road vehicles), then a clearance-checked car-park grid ahead / beside / behind you. Footprints come from each model's real game dimensions, heights snap to the ground, nearby traffic and your own car are kept clear, your car is held still while the new one spawns, and a fresh spawn that sinks is put back. If nothing nearby is clear, Xenon says so instead of overlapping.
- **Every Vehicle in the Game (`VEHICLE`):** All **329 base models** across **16 categories** plus an **`ALL VARIANTS`** category with **all 80 factory preset variants** (wrapped, police, military, taxi, named service and alternate editions) — **409 cards** in total, not just Progress-page or unlocked cars; hidden models included, each in its respective category:
  - Super, Sports, Sports Classics, Muscle, Coupes & Sedans
  - SUVs & Pickups, Off-Road, Vans & Buses
  - Motorcycles, Bicycles, Boats, Helicopters, Planes
  - Emergency & Military, Industrial & Utility, Trailers & Trains
  - ALL VARIANTS (80 preset variants: police, wrapped, military, taxi, lifeguard, Gruppe Sechs, alternate service editions)
- **Vehicle Care & Rocket Thrusters (`TUNE`):**
  - **Car Repair:** Restores body, engine health, petrol tank health, and fixes all tyres.
  - **Car Wash:** Resets vehicle dirt level and clears all dirt layers.
  - **Thrusters:** Arm from the `THRUSTERS` card while sitting in the driver's seat of a road vehicle (cars, trucks, bikes — not boats, aircraft, trains, or trailers). Hold **E** (or **R1 / RB**, rebindable in PengVIn → Mods) to fire real jet forces through the game's physics forces; gravity, suspension, and collisions stay untouched, position/rotation are never written, and releasing stops the jets so the car falls and lands normally. **LB + D-Pad Left** (`G`) switches **Thrust / Rocket** mode, and **LB + D-Pad Right** (`H`) switches **Air / Boost** style (Boost adds flames, same physics). **Thrust mode** launches forward on rear jets while fan suction holds the car down; **LT** closes the jets and keeps suction. **Rocket mode** lifts and hovers on downward jets; **LT** descends gently, **RT** pushes forward, and the left stick yaws in the air. The air tank gives about 5 seconds of full flow (weaker near empty) and refills in about 30 seconds; bigger vehicles accelerate less and large trucks cannot hover. The fire key is masked from the title while armed. Thrusters auto-disarm if you leave the vehicle or driver's seat or switch vehicles.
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
| Switch category (`VEHICLE`) | **Q / E** (while ribbon is open) | **L1 / R1** (`LB / RB`) |
| Spawn / Apply / Arm thrusters | **Enter** or **Space** | **X / A** |
| Fire thrusters (hold, when armed) | **E** (rebindable) | **R1 / RB** (rebindable) |
| Switch Thrust / Rocket mode | **G** | **LB + D-Pad Left** |
| Switch Air / Boost style | **H** | **LB + D-Pad Right** |
| Drive / descend / steer while firing | **W / S / A / D** | **RT / LT / Left Stick** |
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
- Spawn placement (model footprints, separating-axis clearance, road-node slots, ground snapping, anchor hold and sink recovery) ported from `Kerosene` (`ACDevkit/Kerosene`, MIT, `src/vehicles.cpp`).
- Standout & named variant preset list and preset-application flow (`APPLY_VEHICLE_PRESET_BY_HASH`, body-preserving Stockade/Tempesta kit handling) follow [`letilav0/VISE`](https://github.com/letilav0/VISE) (MIT) and `Kerosene` (`src/vehpresets.cpp`, MIT).
- Thrusters force model (mass-relative centre-of-mass impulses along vehicle-local axes, world-space force couples, game-clock pause guard, and road-vehicle filtering), flight-control native usage, and visible flame PTFX follow `Kerosene` (`ACDevkit/Kerosene`, MIT, `src/vehicles.cpp`, `src/sandbox.cpp`); thruster native hashes are verified against `Kerosene` and `VISE`.
