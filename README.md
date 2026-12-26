# Xenon

A standalone native Linux **PengVIn** vehicle spawner and quick-care overlay (**no VISE required**) featuring a frosted horizontal carousel ribbon and a Vice-italic neon `XENON` wordmark.

![Xenon Logo](assets/xenon_logo.png)

## Features

- **100% Standalone (No VISE):** Pure Rust `cdylib` against the vendored `sdk/pengvin-mod` ABI 1.6 SDK with zero external crates and zero C++ toolchain required.
- **Negligible Overhead:** No game-loop detours or hooks. When closed, `tick` and `overlay` return immediately. One-time startup pattern scan locates the internal vehicle create queue (`submit`), failing safely with a message on unsupported builds.
- **High-End Vehicle Carousel (`VEHICLE`):** Curated **57 high-end vehicles** across **10 categories**:
  - Super, Sports, Sports Classics, Muscle
  - Luxury Coupes & Sedans, Luxury SUVs & Pickups
  - Superbikes, Helicopters, Planes, Boats
- **Quick Vehicle Care (`TUNE`):**
  - **Car Repair:** Restores body, engine health, petrol tank health, and fixes all tyres.
  - **Car Wash:** Resets vehicle dirt level and clears all dirt layers.
- **Optional Custom Card Art:** Drop PNG/JPEG/WebP images named `<model>.png` or `<model>.webp` into `<mod_data_dir>/images/` to replace any card's stylized silhouette artwork automatically.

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
- Direct `VehicleCreateRequest` (`0xC0`-byte) layout and build `1.0.2.1` `submit` byte pattern referenced from [`letilav0/VISE`](https://github.com/letilav0/VISE) (MIT License).
- Repair, wash, and streaming native hashes verified against `Kerosene` (`ACDevkit/Kerosene`, MIT) and `Topper Trainer` (`oakboat/gta6master`, MIT).
