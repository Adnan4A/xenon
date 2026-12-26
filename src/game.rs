//! Standalone native vehicle spawning (no VISE) and Car Repair / Car Wash helpers.
//!
//! References (MIT):
//! - `VehicleCreateRequest` (0xC0-byte layout) and build 1.0.2.1 `submit` pattern: `letilav0/VISE`
//! - Native hashes and GUID packing: `ACDevkit/Kerosene` & `oakboat/gta6master` (`Topper Trainer`)

use std::ptr;

use pengvin_mod::{Host, LogLevel};

use crate::catalog::TuneAction;

/// Signature for the title's internal vehicle create queue `submit` function (build 1.0.2.1).
pub const SUBMIT_PATTERN: &str = "41 56 56 57 53 48 81 EC 68 08 00 00 \
C5 78 29 BC 24 50 08 00 00 C5 78 29 B4 24 40 08 00 00 \
C5 78 29 AC 24 30 08 00 00 C5 78 29 A4 24 20 08 00 00 \
C5 78 29 9C 24 10 08 00 00 C5 78 29 94 24 00 08 00 00 \
C5 78 29 8C 24 F0 07 00 00 C5 78 29 84 24 E0 07 00 00 \
C5 F8 29 BC 24 D0 07 00 00 C5 F8 29 B4 24 C0 07 00 00 \
48 89 CB 31 C9 4C 89 C6 48 89 D7 41 C7 00 00 00 00 00 \
E8 ?? ?? ?? ?? 84 C0 0F 84 ?? ?? ?? ?? \
48 89 D9 31 D2 E8 ?? ?? ?? ?? 84 C0 0F 84 ?? ?? ?? ?? \
48 89 D9 31 D2 E8 ?? ?? ?? ?? 84 C0 0F 84 ?? ?? ?? ??";

// Verified native hashes (build 1.0.2.1)
const GET_PLAYER_PED: u64 = 0x2DFE_46C8_D8A0_DAA1;
const GET_VEHICLE_PED_IS_USING: u64 = 0xE5D1_5782_9F6B_52FE;
const DOES_ENTITY_EXIST: u64 = 0xD1F0_E988_2BD4_2914;
const GET_ENTITY_COORDS: u64 = 0x6C66_0BB2_5792_A0F9;
const GET_ENTITY_HEADING: u64 = 0x91D0_AAF8_3DCF_226A;
const REQUEST_MODEL: u64 = 0x9DB9_03CF_05D7_01C5;
const HAS_MODEL_LOADED: u64 = 0x622A_2E49_ED7C_4747;
const SET_MODEL_AS_NO_LONGER_NEEDED: u64 = 0xD742_B065_B526_9106;
const REQUEST_COLLISION_AT_COORD: u64 = 0xAF2E_76B0_7C57_28E9;

const SET_VEHICLE_FIXED: u64 = 0x562E_51A9_867E_ED7D;
const SET_VEHICLE_ENGINE_HEALTH: u64 = 0x74B9_AB10_7423_A466;
const SET_VEHICLE_PETROL_TANK_HEALTH: u64 = 0x1C41_36B3_954D_6E71;
const SET_VEHICLE_TYRE_FIXED: u64 = 0xE96D_F8FD_94B9_3678;
const SET_VEHICLE_DIRT_LEVEL: u64 = 0x116E_A2F5_8A73_CB9F;
const RESET_ALL_VEHICLE_DIRT: u64 = 0x64F3_F111_0638_A77E;

const STATUS_TAKEN: i32 = 5;
const STATUS_BUSY: i32 = 1;
const NO_REQUEST_ID: u32 = u32::MAX;
const SPAWN_DISTANCE_METERS: f32 = 6.0;
const SPAWN_TIMEOUT_SECS: f64 = 15.0;

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default)]
pub struct Vec4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub pad: f32,
}

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug)]
pub struct VehicleCreateRequest {
    pub model: u64,
    pub random_type: u32,
    pub reserved0: u32,
    pub variation: *mut core::ffi::c_void,
    pub variation_hash: u32,
    pub region: i32,
    pub position: Vec4f,
    pub heading: f32,
    pub ground_offset: f32,
    pub flags: [u8; 0x18],
    pub tuning: f32,
    pub placement_radius: f32,
    pub reserved1: u64,
    pub mod_capacity: u32,
    pub mod_count: u32,
    pub mods: *mut u32,
    pub inline_mods: [u32; 9],
    pub reserved2: [u32; 3],
    pub rotation: Vec4f,
    pub script_hash: u32,
    pub source_index: i32,
    pub extra_tuning: f32,
    pub reserved3: u32,
}

impl Default for VehicleCreateRequest {
    fn default() -> Self {
        Self {
            model: 0,
            random_type: 0,
            reserved0: 0,
            variation: ptr::null_mut(),
            variation_hash: 0,
            region: -1,
            position: Vec4f::default(),
            heading: 0.0,
            ground_offset: 0.0,
            flags: [0; 0x18],
            tuning: 0.0,
            placement_radius: 3.0,
            reserved1: 0,
            mod_capacity: 9,
            mod_count: 0,
            mods: ptr::null_mut(),
            inline_mods: [0; 9],
            reserved2: [0; 3],
            rotation: Vec4f::default(),
            script_hash: 0,
            source_index: -1,
            extra_tuning: 0.0,
            reserved3: 0,
        }
    }
}

pub fn fill_vehicle_request(
    req: &mut VehicleCreateRequest,
    model: u64,
    x: f32,
    y: f32,
    z: f32,
    heading_rad: f32,
) {
    *req = VehicleCreateRequest::default();
    req.model = model;
    req.position = Vec4f { x, y, z, pad: 0.0 };
    req.heading = heading_rad;
    req.flags[0x3A - 0x38] = 1;
    req.flags[0x45 - 0x38] = 1;
    req.mods = req.inline_mods.as_mut_ptr();
}

pub fn spawn_point_ahead(
    x: f32,
    y: f32,
    z: f32,
    heading_rad: f32,
    distance: f32,
) -> (f32, f32, f32) {
    (
        x - heading_rad.sin() * distance,
        y + heading_rad.cos() * distance,
        z + 0.6,
    )
}

pub fn unpack_vec3(cells: [u64; 2]) -> (f32, f32, f32) {
    let x = f32::from_bits(cells[0] as u32);
    let y = f32::from_bits((cells[0] >> 32) as u32);
    let z = f32::from_bits(cells[1] as u32);
    (x, y, z)
}

pub fn pack_vec3(x: f32, y: f32, z: f32) -> [u64; 2] {
    [
        u64::from(x.to_bits()) | (u64::from(y.to_bits()) << 32),
        u64::from(z.to_bits()),
    ]
}

fn guid_valid(g: [u64; 2]) -> bool {
    g[0] != 0 || g[1] != 0
}

struct PendingSpawn {
    model: u64,
    name: String,
    elapsed: f64,
    poll_accum: f64,
    retries_left: u32,
}

pub struct GameBridge {
    host: Host,
    submit_fn: Option<usize>,
    scan_attempted: bool,
    pending_spawn: Option<PendingSpawn>,
}

impl GameBridge {
    pub fn new(host: Host) -> Self {
        Self {
            host,
            submit_fn: None,
            scan_attempted: false,
            pending_spawn: None,
        }
    }

    pub fn has_pending_spawn(&self) -> bool {
        self.pending_spawn.is_some()
    }

    fn ensure_submit_scanned(&mut self) -> Option<usize> {
        if !self.scan_attempted {
            self.scan_attempted = true;
            let base = self.host.title_base();
            let size = self.host.title_image_size() as usize;
            if base != 0 && size > 0 {
                self.submit_fn = self.host.memory().find_pattern(base, size, SUBMIT_PATTERN);
            }
            match self.submit_fn {
                Some(addr) => self.host.log(
                    LogLevel::Info,
                    &format!("Xenon: located vehicle create submit at {addr:#x}"),
                ),
                None => self.host.log(
                    LogLevel::Warn,
                    "Xenon: vehicle create signature not found for this build; spawning disabled",
                ),
            }
        }
        self.submit_fn
    }

    pub fn request_spawn(&mut self, key: u64, name: String) -> String {
        if self.ensure_submit_scanned().is_none() {
            return "Spawn unavailable on this title build".to_string();
        }
        let natives = self.host.natives();
        if !natives.exists(REQUEST_MODEL) || !natives.exists(HAS_MODEL_LOADED) {
            return "Streaming natives unavailable".to_string();
        }

        // Release any previous streaming request before starting the new one.
        if let Some(prev) = self.pending_spawn.take() {
            if natives.exists(SET_MODEL_AS_NO_LONGER_NEEDED) {
                unsafe {
                    let mut out = [];
                    let _ = natives.invoke(SET_MODEL_AS_NO_LONGER_NEEDED, &[prev.model], &mut out);
                }
            }
        }

        unsafe {
            let mut out = [];
            let _ = natives.invoke(REQUEST_MODEL, &[key, 0], &mut out);
        }

        let msg = format!("Loading {name}...");
        self.pending_spawn = Some(PendingSpawn {
            model: key,
            name,
            elapsed: 0.0,
            poll_accum: 0.0,
            retries_left: 6,
        });
        msg
    }

    /// Drives the async model-stream -> direct queue submit state machine on the script thread.
    /// Returns a user-facing status update when the spawn finishes, fails, or times out.
    pub fn tick_spawn(&mut self, dt: f64, player_ready: bool) -> Option<String> {
        let mut pending = self.pending_spawn.take()?;
        let natives = self.host.natives();

        if !player_ready {
            self.release_model(pending.model);
            return Some("Spawn cancelled (player not ready)".to_string());
        }

        pending.elapsed += dt.max(0.0);
        pending.poll_accum += dt.max(0.0);

        if pending.elapsed > SPAWN_TIMEOUT_SECS {
            self.release_model(pending.model);
            return Some(format!("Timed out loading {}", pending.name));
        }

        if pending.poll_accum < 0.08 {
            self.pending_spawn = Some(pending);
            return None;
        }
        pending.poll_accum = 0.0;

        let loaded = unsafe { natives.call::<1>(HAS_MODEL_LOADED, &[pending.model]) }
            .map(|r| (r[0] & 0xFF) != 0)
            .unwrap_or(false);

        if !loaded {
            // Re-request periodically in case streaming purged it.
            unsafe {
                let mut out = [];
                let _ = natives.invoke(REQUEST_MODEL, &[pending.model, 0], &mut out);
            }
            self.pending_spawn = Some(pending);
            return None;
        }

        let submit = match self.submit_fn {
            Some(addr) => addr,
            None => {
                self.release_model(pending.model);
                return Some("Spawn unavailable on this title build".to_string());
            }
        };

        let Some((x, y, z, heading)) = self.player_pose() else {
            self.release_model(pending.model);
            return Some("Could not read player position".to_string());
        };
        let (sx, sy, sz) = spawn_point_ahead(x, y, z, heading, SPAWN_DISTANCE_METERS);
        if !sx.is_finite() || !sy.is_finite() || !sz.is_finite() || !heading.is_finite() {
            self.release_model(pending.model);
            return Some("Invalid spawn coordinates".to_string());
        }

        if natives.exists(REQUEST_COLLISION_AT_COORD) {
            let cells = pack_vec3(sx, sy, sz);
            unsafe {
                let mut out = [];
                let _ = natives.invoke(REQUEST_COLLISION_AT_COORD, &cells, &mut out);
            }
        }

        let mut req = VehicleCreateRequest::default();
        fill_vehicle_request(&mut req, pending.model, sx, sy, sz, heading);
        #[repr(align(16))]
        struct Callbacks([usize; 12]);
        let callbacks = Callbacks([0; 12]);
        let mut status: i32 = 0;

        let call_res = unsafe {
            self.host.memory().call_win64(
                submit,
                &[
                    (&mut req as *mut VehicleCreateRequest) as u64,
                    callbacks.0.as_ptr() as u64,
                    (&mut status as *mut i32) as u64,
                ],
            )
        };

        match call_res {
            Ok(raw_id) => {
                let req_id = raw_id as u32;
                if status == STATUS_TAKEN && req_id != NO_REQUEST_ID {
                    self.release_model(pending.model);
                    Some(format!("Spawned {}", pending.name))
                } else if status == STATUS_BUSY && req_id == NO_REQUEST_ID && pending.retries_left > 0
                {
                    pending.retries_left -= 1;
                    self.pending_spawn = Some(pending);
                    None
                } else {
                    self.release_model(pending.model);
                    Some(format!("Spawn refused for {}", pending.name))
                }
            }
            Err(sig) => {
                self.submit_fn = None;
                self.release_model(pending.model);
                self.host.log(
                    LogLevel::Error,
                    &format!("Xenon: vehicle submit faulted (signal {sig}); spawning disabled"),
                );
                Some("Spawn faulted — disabled safely".to_string())
            }
        }
    }

    pub fn apply_tune(&self, action: TuneAction) -> String {
        let natives = self.host.natives();
        if !natives.exists(GET_PLAYER_PED) || !natives.exists(GET_VEHICLE_PED_IS_USING) {
            return "Vehicle natives unavailable".to_string();
        }
        let ped = match unsafe { natives.call::<2>(GET_PLAYER_PED, &[0]) } {
            Some(g) if guid_valid(g) => g,
            _ => return "Player not ready".to_string(),
        };
        let veh = match unsafe { natives.call::<2>(GET_VEHICLE_PED_IS_USING, &[ped[0], ped[1], 0]) }
        {
            Some(g) if guid_valid(g) => g,
            _ => return "Enter a vehicle first".to_string(),
        };
        if natives.exists(DOES_ENTITY_EXIST) {
            let exists = unsafe { natives.call::<1>(DOES_ENTITY_EXIST, &[veh[0], veh[1]]) }
                .map(|r| (r[0] & 0xFF) != 0)
                .unwrap_or(false);
            if !exists {
                return "Enter a vehicle first".to_string();
            }
        }

        match action {
            TuneAction::Repair => {
                if !natives.exists(SET_VEHICLE_FIXED) {
                    return "Repair native unavailable".to_string();
                }
                unsafe {
                    let mut out = [];
                    let _ = natives.invoke(SET_VEHICLE_FIXED, &[veh[0], veh[1]], &mut out);
                    if natives.exists(SET_VEHICLE_ENGINE_HEALTH) {
                        let _ = natives.invoke(
                            SET_VEHICLE_ENGINE_HEALTH,
                            &[veh[0], veh[1], u64::from(1000.0f32.to_bits())],
                            &mut out,
                        );
                    }
                    if natives.exists(SET_VEHICLE_PETROL_TANK_HEALTH) {
                        let _ = natives.invoke(
                            SET_VEHICLE_PETROL_TANK_HEALTH,
                            &[veh[0], veh[1], u64::from(1000.0f32.to_bits())],
                            &mut out,
                        );
                    }
                    if natives.exists(SET_VEHICLE_TYRE_FIXED) {
                        for tyre in 0u64..8 {
                            let _ = natives.invoke(
                                SET_VEHICLE_TYRE_FIXED,
                                &[veh[0], veh[1], tyre],
                                &mut out,
                            );
                        }
                    }
                }
                "Vehicle repaired".to_string()
            }
            TuneAction::Wash => {
                if !natives.exists(SET_VEHICLE_DIRT_LEVEL)
                    && !natives.exists(RESET_ALL_VEHICLE_DIRT)
                {
                    return "Wash native unavailable".to_string();
                }
                unsafe {
                    let mut out = [];
                    if natives.exists(SET_VEHICLE_DIRT_LEVEL) {
                        let _ = natives.invoke(
                            SET_VEHICLE_DIRT_LEVEL,
                            &[veh[0], veh[1], u64::from(0.0f32.to_bits())],
                            &mut out,
                        );
                    }
                    if natives.exists(RESET_ALL_VEHICLE_DIRT) {
                        let _ = natives.invoke(RESET_ALL_VEHICLE_DIRT, &[veh[0], veh[1]], &mut out);
                    }
                }
                "Vehicle washed".to_string()
            }
        }
    }

    pub fn shutdown(&mut self) {
        if let Some(pending) = self.pending_spawn.take() {
            self.release_model(pending.model);
        }
    }

    fn release_model(&self, model: u64) {
        let natives = self.host.natives();
        if natives.exists(SET_MODEL_AS_NO_LONGER_NEEDED) {
            unsafe {
                let mut out = [];
                let _ = natives.invoke(SET_MODEL_AS_NO_LONGER_NEEDED, &[model], &mut out);
            }
        }
    }

    fn player_pose(&self) -> Option<(f32, f32, f32, f32)> {
        let natives = self.host.natives();
        if !natives.exists(GET_PLAYER_PED)
            || !natives.exists(GET_ENTITY_COORDS)
            || !natives.exists(GET_ENTITY_HEADING)
        {
            return None;
        }
        let ped = unsafe { natives.call::<2>(GET_PLAYER_PED, &[0]) }?;
        if !guid_valid(ped) {
            return None;
        }
        let pos_cells = unsafe { natives.call::<2>(GET_ENTITY_COORDS, &[ped[0], ped[1], 1]) }?;
        let (x, y, z) = unpack_vec3(pos_cells);
        let h_cell = unsafe { natives.call::<1>(GET_ENTITY_HEADING, &[ped[0], ped[1]]) }?;
        let heading = f32::from_bits(h_cell[0] as u32);
        Some((x, y, z, heading))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    #[test]
    fn vehicle_create_request_matches_title_layout() {
        assert_eq!(size_of::<VehicleCreateRequest>(), 0xC0);
        assert_eq!(offset_of!(VehicleCreateRequest, model), 0x00);
        assert_eq!(offset_of!(VehicleCreateRequest, region), 0x1C);
        assert_eq!(offset_of!(VehicleCreateRequest, position), 0x20);
        assert_eq!(offset_of!(VehicleCreateRequest, heading), 0x30);
        assert_eq!(offset_of!(VehicleCreateRequest, flags), 0x38);
        assert_eq!(offset_of!(VehicleCreateRequest, placement_radius), 0x54);
        assert_eq!(offset_of!(VehicleCreateRequest, mod_capacity), 0x60);
        assert_eq!(offset_of!(VehicleCreateRequest, mods), 0x68);
        assert_eq!(offset_of!(VehicleCreateRequest, inline_mods), 0x70);
        assert_eq!(offset_of!(VehicleCreateRequest, rotation), 0xA0);
        assert_eq!(offset_of!(VehicleCreateRequest, source_index), 0xB4);
    }

    #[test]
    fn fill_request_sets_expected_defaults() {
        let mut req = VehicleCreateRequest::default();
        fill_vehicle_request(&mut req, 0x1234_5678, 10.0, 20.0, 30.0, 1.5);
        assert_eq!(req.model, 0x1234_5678);
        assert_eq!(req.region, -1);
        assert_eq!(req.position.x, 10.0);
        assert_eq!(req.position.y, 20.0);
        assert_eq!(req.position.z, 30.0);
        assert_eq!(req.heading, 1.5);
        assert_eq!(req.flags[2], 1);
        assert_eq!(req.flags[13], 1);
        assert_eq!(req.placement_radius, 3.0);
        assert_eq!(req.mod_capacity, 9);
        assert_eq!(req.mods, req.inline_mods.as_mut_ptr());
        assert_eq!(req.source_index, -1);
    }

    #[test]
    fn spawn_point_ahead_uses_negative_sin_cos_convention() {
        let (x, y, z) = spawn_point_ahead(0.0, 0.0, 10.0, 0.0, 6.0);
        assert!((x - 0.0).abs() < 1e-4);
        assert!((y - 6.0).abs() < 1e-4);
        assert!((z - 10.6).abs() < 1e-4);

        let (x2, y2, _) = spawn_point_ahead(0.0, 0.0, 0.0, core::f32::consts::FRAC_PI_2, 6.0);
        assert!((x2 - (-6.0)).abs() < 1e-4);
        assert!(y2.abs() < 1e-4);
    }

    #[test]
    fn vec3_pack_unpack_round_trips() {
        let cells = pack_vec3(-123.5, 456.25, 78.75);
        let (x, y, z) = unpack_vec3(cells);
        assert_eq!(x, -123.5);
        assert_eq!(y, 456.25);
        assert_eq!(z, 78.75);
    }
}
