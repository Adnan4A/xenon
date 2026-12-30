//! Standalone native vehicle spawning (no VISE) and Car Repair / Car Wash helpers.
//!
//! Placement follows Kerosene's spawner (MIT, `src/vehicles.cpp`): road-node
//! kerbside slots first, then a clearance-checked car-park grid around the
//! anchor; footprints come from `GET_MODEL_DIMENSIONS`, ground height from
//! `GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD`, and the car you sit in is held
//! still while the new one is made.
//!
//! References (MIT):
//! - `VehicleCreateRequest` (0xC0-byte layout) and build 1.0.2.1 `submit` pattern: `letilav0/VISE`
//! - Native hashes and GUID packing: `ACDevkit/Kerosene` & `oakboat/gta6master` (`Topper Trainer`)

use std::collections::HashMap;
use std::ptr;

use pengvin_mod::{Host, LogLevel};

use crate::catalog::{TuneAction, is_road_model_key};
use crate::thrusters::{
    Basis, DriverInput, MAX_TICK_DT, basis_from_forward_right, compute_thrust, opposite_pair,
};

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

type Handle = [u64; 2];

// Verified native hashes (build 1.0.2.1)
const GET_PLAYER_PED: u64 = 0x2DFE_46C8_D8A0_DAA1;
const GET_VEHICLE_PED_IS_USING: u64 = 0xE5D1_5782_9F6B_52FE;
const DOES_ENTITY_EXIST: u64 = 0xD1F0_E988_2BD4_2914;
const GET_ENTITY_COORDS: u64 = 0x6C66_0BB2_5792_A0F9;
const GET_ENTITY_HEADING: u64 = 0x91D0_AAF8_3DCF_226A;
const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
const GET_ENTITY_SPEED: u64 = 0x5ACC_207E_0494_5AEF;
const IS_ENTITY_A_VEHICLE: u64 = 0xA033_13B3_3C26_950B;
const GET_PED_NEARBY_VEHICLES: u64 = 0x05DE_F27D_3007_9634;
const GET_CLOSEST_VEHICLE: u64 = 0xC9BA_E7E4_AD0B_A2FC;
const GET_MODEL_DIMENSIONS: u64 = 0x2FAB_5818_2347_222A;
const GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD: u64 = 0x9CE6_1954_D5D6_3565;
const GET_CLOSEST_VEHICLE_NODE_WITH_HEADING: u64 = 0x34DB_CCAB_DC30_02B3;
const FREEZE_ENTITY_POSITION: u64 = 0x294E_68AB_8261_0485;
const SET_ENTITY_COORDS_NO_OFFSET: u64 = 0x53E2_5C7A_DC65_CCAE;
const SET_ENTITY_VELOCITY: u64 = 0x9169_2E90_E366_4484;
const REQUEST_MODEL: u64 = 0x9DB9_03CF_05D7_01C5;
const HAS_MODEL_LOADED: u64 = 0x622A_2E49_ED7C_4747;
const SET_MODEL_AS_NO_LONGER_NEEDED: u64 = 0xD742_B065_B526_9106;
const REQUEST_COLLISION_AT_COORD: u64 = 0x9D5F_CC36_F5C8_DF0E;
/// Factory preset variants (VISE verified 1.0.2.1 hashes).
const APPLY_VEHICLE_PRESET_BY_HASH: u64 = 0x6641_A3E9_5C5A_9BCF;
const IS_MOD_INSTALLED_ON_VEHICLE: u64 = 0x2A3E_F9B7_C56C_783A;
const SET_VEHICLE_MOD_ADD: u64 = 0xF8D9_720A_B963_3C40;

/// Model-type tests that say a model is not a road vehicle (boats, aircraft,
/// trains), so it never takes a road-node slot. Same verified hashes as the
/// SDK's `is_model_road_vehicle`.
const NOT_ROAD_MODEL_NATIVES: [u64; 5] = [
    0xA48B_C4EA_8663_0383, // BOAT
    0xB987_4E62_FB53_9C94, // JETSKI
    0x6241_EB3F_464A_92E9, // HELI
    0x5350_7852_9427_C5E3, // PLANE
    0x3E12_0E8B_03F7_3707, // TRAIN
];

const SET_VEHICLE_FIXED: u64 = 0x562E_51A9_867E_ED7D;
const SET_VEHICLE_ENGINE_HEALTH: u64 = 0x74B9_AB10_7423_A466;
const SET_VEHICLE_PETROL_TANK_HEALTH: u64 = 0x1C41_36B3_954D_6E71;
const SET_VEHICLE_TYRE_FIXED: u64 = 0xE96D_F8FD_94B9_3678;
const SET_VEHICLE_DIRT_LEVEL: u64 = 0x116E_A2F5_8A73_CB9F;
const RESET_ALL_VEHICLE_DIRT: u64 = 0x64F3_F111_0638_A77E;

// Thrusters: verified 1.0.2.1 hashes (ViceHook/Kerosene & VISE).
const GET_PED_IN_VEHICLE_SEAT: u64 = 0x8F49_AC99_44BF_22DD;
const APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS: u64 = 0xACCB_24C8_CE25_8313;
const APPLY_FORCE_TO_ENTITY: u64 = 0xCCC0_F63B_0EA1_70A2;
const GET_ENTITY_SPEED_VECTOR: u64 = 0x95BE_623A_0D24_F67E;
const GET_ENTITY_FORWARD_VECTOR: u64 = 0xA44F_6468_DBED_263F;
const GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS: u64 = 0x4F1E_D7B7_E766_0CD7;
const GET_CONTROL_UNBOUND_NORMAL: u64 = 0x13AD_F63A_A47B_2F63;
const IS_ENTITY_IN_AIR: u64 = 0xB68D_FF49_7791_C813;
const IS_ENTITY_DEAD: u64 = 0x18AF_B445_82A4_E077;
const GET_GAME_TIMER: u64 = 0x582C_0998_B098_1713;
// Visible thruster flames (verified 1.0.2.1 PTFX natives, Kerosene / VISE).
const HAS_NAMED_PTFX_ASSET_LOADED: u64 = 0x6EC7_0A29_9A44_8D0D;
const REQUEST_NAMED_PTFX_ASSET: u64 = 0x43F2_B170_0D4D_CAC4;
const USE_PARTICLE_FX_ASSET: u64 = 0x3DCB_22ED_5EF2_4F80;
const START_PTFX_LOOPED_ON_ENTITY: u64 = 0x5841_BD56_08DD_AE5F;
const STOP_PARTICLE_FX_LOOPED: u64 = 0xF774_ECC4_DD68_F0C5;
const REMOVE_PARTICLE_FX: u64 = 0x8636_76D6_BA6A_670A;
const DOES_PARTICLE_FX_LOOPED_EXIST: u64 = 0x9E17_70D5_622A_500A;
/// joaat("core"): the particle asset the title keeps loaded.
const PFX_CORE_ASSET: u32 = 0xC27B_FEA1;
/// joaat("ent_amb_fire_torch"): verified fire plume for entities.
const PFX_FIRE_TORCH: u32 = 0x64C8_155A;
const THRUSTER_FLAME_SCALE: f32 = 2.0;
// joaat32 control names: INPUT_VEH_ACCELERATE / BRAKE / MOVE_LR.
const INPUT_VEH_ACCELERATE: u32 = 0x5B9F_D4E2;
const INPUT_VEH_BRAKE: u32 = 0x6E1F_639B;
const INPUT_VEH_MOVE_LR: u32 = 0xF1E2_852C;

const STATUS_TAKEN: i32 = 5;
const STATUS_BUSY: i32 = 1;
const NO_REQUEST_ID: u32 = u32::MAX;
const SPAWN_TIMEOUT_SECS: f64 = 15.0;

/// Clear space kept between two vehicles' boxes (Kerosene's `kGap`).
const GAP: f32 = 1.2;
const NEARBY_RADIUS: f32 = 60.0;
const MAX_NEARBY: usize = 64;
/// How long to wait for the async create queue to put the vehicle in the world.
const CREATE_WAIT_SECS: f64 = 8.0;
/// How long a freshly made vehicle is watched for sinking through the ground.
const SINK_WATCH_SECS: f64 = 1.0;

#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default)]
pub struct Vec4f {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub pad: f32,
}

/// 32-byte, 16-byte-aligned scratch buffer for natives that write float
/// vectors into caller memory.
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default)]
struct OutFloats([f32; 8]);

/// 64-byte, 16-byte-aligned scratch buffer for `GET_PED_NEARBY_VEHICLES`.
#[repr(C, align(16))]
#[derive(Clone, Copy, Debug, Default)]
struct PtrCell([u64; 8]);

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

// ---- placement geometry (pure, unit-tested) ------------------------------------------------------

/// Vehicle box from `GET_MODEL_DIMENSIONS`. Defaults describe a typical car
/// whose origin sits 1 m above its wheels' base.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footprint {
    pub half_len: f32,
    pub half_wid: f32,
    pub bottom: f32,
}

impl Footprint {
    pub const DEFAULT: Self = Self {
        half_len: 2.6,
        half_wid: 1.15,
        bottom: 1.0,
    };
    pub const PED: Self = Self {
        half_len: 0.5,
        half_wid: 0.5,
        bottom: 1.0,
    };

    /// Reads the min/max vectors from the game. Returns `None` for implausible
    /// dimensions so the caller falls back to [`Footprint::DEFAULT`].
    pub fn from_bounds(mn: [f32; 3], mx: [f32; 3]) -> Option<Self> {
        let w = mx[0] - mn[0];
        let l = mx[1] - mn[1];
        let h = mx[2] - mn[2];
        let plausible = w.is_finite()
            && l.is_finite()
            && h.is_finite()
            && (0.3..15.0).contains(&w)
            && (0.5..40.0).contains(&l)
            && (0.3..25.0).contains(&h)
            && mn[2] < 0.0
            && mn[2] > -6.0;
        if !plausible {
            return None;
        }
        Some(Self {
            half_wid: mn[0].abs().max(mx[0].abs()),
            half_len: mn[1].abs().max(mx[1].abs()),
            bottom: -mn[2],
        })
    }
}

/// Ground-plane footprint box used for clearance checks.
#[derive(Clone, Copy, Debug)]
pub struct Box2 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub heading: f32,
    pub half_len: f32,
    pub half_wid: f32,
}

/// A chosen spawn spot: `z` is the vehicle origin (ground + bottom + 0.35),
/// `ground` is the sampled ground height (or the anchor's assumed base).
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub heading: f32,
    pub ground: f32,
    pub level: bool,
}

/// Separating-axis overlap of two ground boxes, keeping `gap` metres apart.
/// Boxes on another level (more than 3.5 m apart in z) never touch.
pub fn boxes_overlap(a: &Box2, b: &Box2, gap: f32) -> bool {
    if (a.z - b.z).abs() > 3.5 {
        return false;
    }
    let dx = b.x - a.x;
    let dy = b.y - a.y;
    let reach = a.half_len.hypot(a.half_wid) + b.half_len.hypot(b.half_wid) + gap;
    if dx * dx + dy * dy > reach * reach {
        return false;
    }
    let axes = [
        [-a.heading.sin(), a.heading.cos()],
        [a.heading.cos(), a.heading.sin()],
        [-b.heading.sin(), b.heading.cos()],
        [b.heading.cos(), b.heading.sin()],
    ];
    let radius = |o: &Box2, u: [f32; 2]| {
        let fx = -o.heading.sin();
        let fy = o.heading.cos();
        o.half_len * (fx * u[0] + fy * u[1]).abs() + o.half_wid * (fy * u[0] - fx * u[1]).abs()
    };
    for u in axes {
        if (dx * u[0] + dy * u[1]).abs() > radius(a, u) + radius(b, u) + gap {
            return false;
        }
    }
    true
}

/// Candidate offsets `(right, forward)` from the anchor, in order: just past
/// your front, side by side like a car park, then further rows and finally
/// behind you. `sideFirst` puts beside-you first for when you are moving.
pub fn local_candidates(rf: &Footprint, fp: &Footprint, side_first: bool) -> Vec<(f32, f32)> {
    let mut local = Vec::new();
    let ahead = rf.half_len + GAP + 0.8 + fp.half_len;
    let row_step = fp.half_len * 2.0 + GAP + 0.8;
    let side = fp.half_wid * 2.0 + GAP + 0.6;
    let beside = rf.half_wid + GAP + 0.6 + fp.half_wid;
    if side_first {
        local.push((beside, 0.0));
        local.push((-beside, 0.0));
    }
    for row in 0..3 {
        let f = ahead + row_step * row as f32;
        local.push((0.0, f));
        for k in 1..=3 {
            local.push((side * k as f32, f));
            local.push((-side * k as f32, f));
        }
        if row == 0 && !side_first {
            local.push((beside, 0.0));
            local.push((-beside, 0.0));
        }
    }
    for k in 0..=2 {
        let b = -(rf.half_len + GAP + 0.8 + fp.half_len);
        local.push((side * k as f32, b));
        if k > 0 {
            local.push((-side * k as f32, b));
        }
    }
    local
}

/// Road-node headings can arrive in degrees (as in the previous title) or
/// radians; values beyond ±6.3 are treated as degrees.
pub fn normalize_node_heading(h: f32) -> f32 {
    if h.abs() > 6.3 { h.to_radians() } else { h }
}

struct PendingSpawn {
    model: u64,
    name: String,
    preset: u32,
    elapsed: f64,
    poll_accum: f64,
    retries_left: u32,
}

/// A submitted spawn: watches for the vehicle to appear (the create queue is
/// async and gives no handle), holds the anchor still until then, then keeps
/// the vehicle frozen until it is in the world and watches it for sinking.
struct SpawnWatch {
    spawn_id: u64,
    model: u64,
    name: String,
    preset: u32,
    /// Ticks to wait after the car appears before applying a preset, so the
    /// title has populated its default modkit parts.
    preset_wait: u8,
    preset_applied: bool,
    spot: Spot,
    known: Vec<Handle>,
    vehicle: Option<Handle>,
    elapsed: f64,
    created_elapsed: f64,
}

struct AnchorInfo {
    pos: (f32, f32, f32),
    heading: f32,
    footprint: Footprint,
}

pub struct GameBridge {
    host: Host,
    submit_fn: Option<usize>,
    scan_attempted: bool,
    pending_spawn: Option<PendingSpawn>,
    footprints: HashMap<u64, Footprint>,
    footprint_reports: u32,
    spawned: Vec<Handle>,
    watches: Vec<SpawnWatch>,
    /// Currently frozen anchor vehicle and the spawn attempt that froze it.
    frozen: Option<(Handle, u64)>,
    next_spawn_id: u64,
    thrusters_armed: bool,
    thrusters_vehicle: Option<Handle>,
    thrusters_prev_basis: Option<Basis>,
    thrusters_last_timer: Option<u32>,
    thrusters_firing: bool,
    thruster_fx: [i32; 2],
}

impl GameBridge {
    pub fn new(host: Host) -> Self {
        Self {
            host,
            submit_fn: None,
            scan_attempted: false,
            pending_spawn: None,
            footprints: HashMap::new(),
            footprint_reports: 0,
            spawned: Vec::new(),
            watches: Vec::new(),
            frozen: None,
            next_spawn_id: 0,
            thrusters_armed: false,
            thrusters_vehicle: None,
            thrusters_prev_basis: None,
            thrusters_last_timer: None,
            thrusters_firing: false,
            thruster_fx: [0; 2],
        }
    }

    pub fn has_pending_spawn(&self) -> bool {
        self.pending_spawn.is_some() || !self.watches.is_empty() || self.frozen.is_some()
    }

    pub fn thrusters_armed(&self) -> bool {
        self.thrusters_armed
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

    pub fn request_spawn(&mut self, key: u64, name: String, preset: u32) -> String {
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
            preset,
            elapsed: 0.0,
            poll_accum: 0.0,
            retries_left: 6,
        });
        msg
    }

    /// Drives the async model-stream -> direct queue submit state machine on the script thread.
    /// Returns a user-facing status update when the spawn finishes, fails, or times out.
    pub fn tick_spawn(&mut self, dt: f64, player_ready: bool) -> Option<String> {
        let result = self.tick_spawn_request(dt, player_ready);
        self.tick_watches(dt, player_ready);
        result
    }

    fn tick_spawn_request(&mut self, dt: f64, player_ready: bool) -> Option<String> {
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

        let Some(ped) = self.ped_handle() else {
            self.release_model(pending.model);
            return Some("Could not read player position".to_string());
        };
        let in_vehicle = self.vehicle_in_use(ped);
        let anchor_handle = in_vehicle.unwrap_or(ped);
        let Some((x, y, z, heading)) = self.frame_pose(anchor_handle) else {
            self.release_model(pending.model);
            return Some("Could not read player position".to_string());
        };
        let anchor_footprint = match in_vehicle {
            Some(v) => {
                let model = self.entity_model(v).unwrap_or(0);
                self.footprint_for(model)
            }
            None => Footprint::PED,
        };
        let speed = in_vehicle.map(|v| self.entity_speed(v)).unwrap_or(0.0);
        let anchor = AnchorInfo {
            pos: (x, y, z),
            heading,
            footprint: anchor_footprint,
        };
        let fp = self.footprint_for(pending.model);
        let side_first = in_vehicle.is_some() && speed > 3.0;

        let spawn_id = self.next_spawn_id.wrapping_add(1).max(1);
        self.next_spawn_id = spawn_id;
        self.freeze_for_spawn(in_vehicle, spawn_id);

        let (obstacles, known) = self.obstacles(ped, in_vehicle);
        let Some(spot) = self.find_spot(&fp, pending.model, &anchor, side_first, &obstacles) else {
            self.release_freeze(Some(spawn_id));
            self.release_model(pending.model);
            return Some(format!(
                "No clear spot near you for {}: move somewhere more open",
                pending.name
            ));
        };
        if !spot.x.is_finite()
            || !spot.y.is_finite()
            || !spot.z.is_finite()
            || !spot.heading.is_finite()
        {
            self.release_freeze(Some(spawn_id));
            self.release_model(pending.model);
            return Some("Invalid spawn coordinates".to_string());
        }

        if natives.exists(REQUEST_COLLISION_AT_COORD) {
            let cells = pack_vec3(spot.x, spot.y, spot.z);
            unsafe {
                let mut out = [];
                let _ = natives.invoke(REQUEST_COLLISION_AT_COORD, &cells, &mut out);
            }
        }

        let mut req = VehicleCreateRequest::default();
        fill_vehicle_request(
            &mut req,
            pending.model,
            spot.x,
            spot.y,
            spot.z,
            spot.heading,
        );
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
                    self.host.log(
                        LogLevel::Info,
                        &format!(
                            "Xenon: spawning {} at ({:.1}, {:.1}, {:.1}) heading {:.2}, ground {:.1} ({})",
                            pending.name,
                            spot.x,
                            spot.y,
                            spot.z,
                            spot.heading,
                            spot.ground,
                            if spot.level { "found" } else { "assumed" }
                        ),
                    );
                    let preset = pending.preset;
                    self.watches.push(SpawnWatch {
                        spawn_id,
                        model: pending.model,
                        name: pending.name.clone(),
                        preset,
                        preset_wait: if preset != 0 { 4 } else { 0 },
                        preset_applied: preset == 0,
                        spot,
                        known,
                        vehicle: None,
                        elapsed: 0.0,
                        created_elapsed: 0.0,
                    });
                    Some(format!("Spawned {}", pending.name))
                } else if status == STATUS_BUSY
                    && req_id == NO_REQUEST_ID
                    && pending.retries_left > 0
                {
                    self.release_freeze(Some(spawn_id));
                    pending.retries_left -= 1;
                    self.pending_spawn = Some(pending);
                    None
                } else {
                    self.release_freeze(Some(spawn_id));
                    self.release_model(pending.model);
                    Some(format!("Spawn refused for {}", pending.name))
                }
            }
            Err(sig) => {
                self.submit_fn = None;
                self.release_freeze(Some(spawn_id));
                self.release_model(pending.model);
                self.host.log(
                    LogLevel::Error,
                    &format!("Xenon: vehicle submit faulted (signal {sig}); spawning disabled"),
                );
                Some("Spawn faulted — disabled safely".to_string())
            }
        }
    }

    // ---- native wrappers -------------------------------------------------------------------------

    fn ped_handle(&self) -> Option<Handle> {
        let natives = self.host.natives();
        if !natives.exists(GET_PLAYER_PED) {
            return None;
        }
        let ped = unsafe { natives.call::<2>(GET_PLAYER_PED, &[0]) }?;
        guid_valid(ped).then_some(ped)
    }

    fn entity_exists(&self, h: Handle) -> bool {
        if !guid_valid(h) {
            return false;
        }
        let natives = self.host.natives();
        if !natives.exists(DOES_ENTITY_EXIST) {
            return true;
        }
        unsafe { natives.call::<1>(DOES_ENTITY_EXIST, &[h[0], h[1]]) }
            .map(|r| (r[0] & 0xFF) != 0)
            .unwrap_or(false)
    }

    fn vehicle_in_use(&self, ped: Handle) -> Option<Handle> {
        let natives = self.host.natives();
        if !natives.exists(GET_VEHICLE_PED_IS_USING) {
            return None;
        }
        let veh = unsafe { natives.call::<2>(GET_VEHICLE_PED_IS_USING, &[ped[0], ped[1], 0]) }?;
        if !guid_valid(veh) || !self.entity_exists(veh) {
            return None;
        }
        Some(veh)
    }

    fn entity_coords(&self, h: Handle) -> Option<(f32, f32, f32)> {
        let natives = self.host.natives();
        if !natives.exists(GET_ENTITY_COORDS) {
            return None;
        }
        let cells = unsafe { natives.call::<2>(GET_ENTITY_COORDS, &[h[0], h[1], 1]) }?;
        let (x, y, z) = unpack_vec3(cells);
        (x.is_finite() && y.is_finite() && z.is_finite()).then_some((x, y, z))
    }

    fn entity_heading(&self, h: Handle) -> Option<f32> {
        let natives = self.host.natives();
        if !natives.exists(GET_ENTITY_HEADING) {
            return None;
        }
        let cell = unsafe { natives.call::<1>(GET_ENTITY_HEADING, &[h[0], h[1]]) }?;
        let heading = f32::from_bits(cell[0] as u32);
        heading.is_finite().then_some(heading)
    }

    fn frame_pose(&self, h: Handle) -> Option<(f32, f32, f32, f32)> {
        let (x, y, z) = self.entity_coords(h)?;
        let heading = self.entity_heading(h)?;
        Some((x, y, z, heading))
    }

    fn entity_model(&self, h: Handle) -> Option<u64> {
        let natives = self.host.natives();
        if !natives.exists(GET_ENTITY_MODEL) {
            return None;
        }
        unsafe { natives.call::<1>(GET_ENTITY_MODEL, &[h[0], h[1]]) }.map(|r| r[0])
    }

    fn entity_speed(&self, h: Handle) -> f32 {
        let natives = self.host.natives();
        if !natives.exists(GET_ENTITY_SPEED) {
            return 0.0;
        }
        unsafe { natives.call::<1>(GET_ENTITY_SPEED, &[h[0], h[1]]) }
            .map(|r| f32::from_bits(r[0] as u32))
            .filter(|v| v.is_finite())
            .unwrap_or(0.0)
    }

    fn footprint_for(&mut self, model: u64) -> Footprint {
        if let Some(&fp) = self.footprints.get(&model) {
            return fp;
        }
        let natives = self.host.natives();
        let mut mn = OutFloats::default();
        let mut mx = OutFloats::default();
        if model != 0 && natives.exists(GET_MODEL_DIMENSIONS) {
            unsafe {
                natives.call_void(
                    GET_MODEL_DIMENSIONS,
                    &[model, (&raw mut mn) as u64, (&raw mut mx) as u64],
                );
            }
        }
        let parsed =
            Footprint::from_bounds([mn.0[0], mn.0[1], mn.0[2]], [mx.0[0], mx.0[1], mx.0[2]]);
        let fp = parsed.unwrap_or(Footprint::DEFAULT);
        if self.footprint_reports < 3 {
            self.footprint_reports += 1;
            self.host.log(
                LogLevel::Info,
                &format!(
                    "Xenon: model {model:#018x} is {:.1} x {:.1} m, origin {:.2} m above its base ({})",
                    fp.half_len * 2.0,
                    fp.half_wid * 2.0,
                    fp.bottom,
                    if parsed.is_some() {
                        "the game's dimensions"
                    } else {
                        "no dimensions from the game: a typical car's"
                    }
                ),
            );
        }
        if self.footprints.len() < 256 {
            self.footprints.insert(model, fp);
        }
        fp
    }

    fn ground_z(&self, x: f32, y: f32) -> Option<f32> {
        let natives = self.host.natives();
        if !natives.exists(GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD) {
            return None;
        }
        let cells = pack_vec3(x, y, 1000.0);
        let mut out_z = OutFloats::default();
        let mut out_n = OutFloats::default();
        let ok = unsafe {
            natives.call::<1>(
                GET_GROUND_Z_AND_NORMAL_FOR_3D_COORD,
                &[
                    cells[0],
                    cells[1],
                    (&raw mut out_z) as u64,
                    (&raw mut out_n) as u64,
                ],
            )
        }
        .map(|r| (r[0] & 0xFF) != 0)
        .unwrap_or(false);
        if !ok {
            return None;
        }
        let gz = out_z.0[0];
        gz.is_finite().then_some(gz)
    }

    fn is_road_vehicle(&self, model: u64) -> bool {
        let natives = self.host.natives();
        for hash in NOT_ROAD_MODEL_NATIVES {
            if !natives.exists(hash) {
                continue;
            }
            let hit = unsafe { natives.call::<1>(hash, &[model]) }
                .map(|r| (r[0] & 0xFF) != 0)
                .unwrap_or(false);
            if hit {
                return false;
            }
        }
        true
    }

    /// The game's `GET_PED_NEARBY_VEHICLES` managed array (RAGE 9 `scrArray`:
    /// `q[0..4]` header, `q[2]` element count, 16-byte handles from `+0x28`).
    /// `None` when the array or its header is not readable.
    fn managed_nearby_vehicles(&self, ped: Handle) -> Option<Vec<Handle>> {
        let natives = self.host.natives();
        if !natives.exists(GET_PED_NEARBY_VEHICLES) {
            return None;
        }
        let mut buf = PtrCell::default();
        let mut out: [u64; 0] = [];
        let called = unsafe {
            natives.invoke(
                GET_PED_NEARBY_VEHICLES,
                &[ped[0], ped[1], (&raw mut buf) as u64],
                &mut out,
            )
        };
        if !called {
            return None;
        }
        let arr = buf.0[0] as usize;
        let mem = self.host.memory();
        if arr < 0x10000 || !mem.is_readable(arr, 0x30) {
            return None;
        }
        let mut header = [0u8; 0x30];
        if !mem.read(arr, &mut header) {
            return None;
        }
        let count = u64::from_le_bytes(header[0x10..0x18].try_into().ok()?);
        if count > 512 {
            return None;
        }
        if count == 0 {
            return Some(Vec::new());
        }
        let bytes = (count as usize).checked_mul(16)?;
        if !mem.is_readable(arr + 0x28, bytes) {
            return None;
        }
        let mut raw = vec![0u8; bytes];
        if !mem.read(arr + 0x28, &mut raw) {
            return None;
        }
        let mut handles = Vec::with_capacity(count as usize);
        for chunk in raw.chunks_exact(16) {
            let h = [
                u64::from_le_bytes(chunk[0..8].try_into().ok()?),
                u64::from_le_bytes(chunk[8..16].try_into().ok()?),
            ];
            if guid_valid(h) {
                handles.push(h);
            }
        }
        Some(handles)
    }

    fn accept_nearby(
        &self,
        h: Handle,
        center: (f32, f32, f32),
        radius: f32,
        found: &mut Vec<(f32, Handle)>,
    ) {
        if !guid_valid(h) || found.iter().any(|(_, o)| *o == h) {
            return;
        }
        if !self.entity_exists(h) {
            return;
        }
        let natives = self.host.natives();
        if natives.exists(IS_ENTITY_A_VEHICLE) {
            let is_vehicle = unsafe { natives.call::<1>(IS_ENTITY_A_VEHICLE, &[h[0], h[1]]) }
                .map(|r| (r[0] & 0xFF) != 0)
                .unwrap_or(false);
            if !is_vehicle {
                return;
            }
        }
        let Some((x, y, z)) = self.entity_coords(h) else {
            return;
        };
        let d = ((x - center.0).powi(2) + (y - center.1).powi(2) + (z - center.2).powi(2)).sqrt();
        if d.is_finite() && d <= radius {
            found.push((d, h));
        }
    }

    /// Nearby vehicles within `radius` of `center`, nearest first. Uses the
    /// managed array and falls back to `GET_CLOSEST_VEHICLE` sampled on a ring
    /// when that array is not readable.
    fn nearby_vehicles(
        &self,
        ped: Handle,
        center: (f32, f32, f32),
        radius: f32,
        max: usize,
    ) -> Vec<Handle> {
        let mut found: Vec<(f32, Handle)> = Vec::new();
        if let Some(list) = self.managed_nearby_vehicles(ped) {
            for h in list {
                self.accept_nearby(h, center, radius, &mut found);
            }
        } else {
            let natives = self.host.natives();
            if natives.exists(GET_CLOSEST_VEHICLE) {
                let r = radius * 0.6;
                for i in -1..8 {
                    let p = if i < 0 {
                        center
                    } else {
                        let ang = i as f32 * 0.785398;
                        (center.0 + r * ang.cos(), center.1 + r * ang.sin(), center.2)
                    };
                    let cells = pack_vec3(p.0, p.1, p.2);
                    if let Some(h) = unsafe {
                        natives.call::<2>(
                            GET_CLOSEST_VEHICLE,
                            &[
                                cells[0],
                                cells[1],
                                u64::from((radius * 0.5).to_bits()),
                                0,
                                70,
                            ],
                        )
                    } {
                        self.accept_nearby(h, center, radius, &mut found);
                    }
                }
            }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        found.truncate(max);
        found.into_iter().map(|(_, h)| h).collect()
    }

    // ---- placement (Kerosene's findSpot) ---------------------------------------------------------

    /// Everything a new vehicle must keep clear of, as it is right now: nearby
    /// traffic and parked cars, the one you're in, vehicles this spawner made,
    /// and you (on foot). Also returns those vehicle handles so the spawn watch
    /// can tell the newly made vehicle from the ones already there.
    fn obstacles(&mut self, ped: Handle, in_vehicle: Option<Handle>) -> (Vec<Box2>, Vec<Handle>) {
        let mut handles = Vec::new();
        if let Some((cx, cy, cz)) = self.entity_coords(in_vehicle.unwrap_or(ped)) {
            handles = self.nearby_vehicles(ped, (cx, cy, cz), NEARBY_RADIUS, MAX_NEARBY);
        }
        if let Some(v) = in_vehicle {
            handles.push(v);
        }
        let spawned = std::mem::take(&mut self.spawned);
        self.spawned = spawned
            .into_iter()
            .filter(|h| self.entity_exists(*h))
            .collect();
        for &h in &self.spawned {
            handles.push(h);
        }
        let mut unique: Vec<Handle> = Vec::new();
        for h in handles {
            if !unique.contains(&h) {
                unique.push(h);
            }
        }
        let mut boxes = Vec::new();
        for &h in &unique {
            if !self.entity_exists(h) {
                continue;
            }
            let Some((x, y, z, heading)) = self.frame_pose(h) else {
                continue;
            };
            let model = self.entity_model(h).unwrap_or(0);
            let fp = self.footprint_for(model);
            boxes.push(Box2 {
                x,
                y,
                z,
                heading,
                half_len: fp.half_len,
                half_wid: fp.half_wid,
            });
        }
        if in_vehicle.is_none()
            && let Some((x, y, z, _)) = self.frame_pose(ped)
        {
            boxes.push(Box2 {
                x,
                y,
                z,
                heading: 0.0,
                half_len: 0.6,
                half_wid: 0.6,
            });
        }
        (boxes, unique)
    }

    fn clear(&self, b: &Box2, obstacles: &[Box2]) -> bool {
        !obstacles.iter().any(|o| boxes_overlap(b, o, GAP))
    }

    /// Slots along the nearest road nodes ahead, nose to tail, facing the way
    /// the road runs. Empty for non-road models or when the game gives nothing
    /// sensible.
    fn road_slots(
        &self,
        from: (f32, f32, f32),
        heading: f32,
        fp: &Footprint,
        model: u64,
    ) -> Vec<Spot> {
        let mut out = Vec::new();
        if !self.is_road_vehicle(model) {
            return out;
        }
        let natives = self.host.natives();
        if !natives.exists(GET_CLOSEST_VEHICLE_NODE_WITH_HEADING) {
            return out;
        }
        let fx = -heading.sin();
        let fy = heading.cos();
        let mut nodes: Vec<Spot> = Vec::new();
        for ahead in [8.0f32, 18.0, 0.0, 30.0] {
            let probe = pack_vec3(from.0 + fx * ahead, from.1 + fy * ahead, from.2);
            let mut pos = OutFloats::default();
            let mut hdg = OutFloats::default();
            let ok = unsafe {
                natives.call::<1>(
                    GET_CLOSEST_VEHICLE_NODE_WITH_HEADING,
                    &[
                        probe[0],
                        probe[1],
                        (&raw mut pos) as u64,
                        (&raw mut hdg) as u64,
                        1,
                        u64::from(3.0f32.to_bits()),
                        0,
                    ],
                )
            }
            .map(|r| (r[0] & 0xFF) != 0)
            .unwrap_or(false);
            if !ok {
                continue;
            }
            let (px, py, pz) = (pos.0[0], pos.0[1], pos.0[2]);
            let h = hdg.0[0];
            if !px.is_finite() || !py.is_finite() || !pz.is_finite() || !h.is_finite() {
                continue;
            }
            let h = normalize_node_heading(h);
            let d = (px - from.0).hypot(py - from.1);
            if d > 40.0 || (pz - from.2).abs() > 8.0 {
                continue;
            }
            if nodes.iter().any(|n| (n.x - px).hypot(n.y - py) < 3.0) {
                continue;
            }
            nodes.push(Spot {
                x: px,
                y: py,
                z: pz,
                heading: h,
                ground: pz,
                level: true,
            });
        }
        let step = fp.half_len * 2.0 + GAP + 0.5;
        for n in &nodes {
            let rx = -n.heading.sin();
            let ry = n.heading.cos();
            for k in [0, 1, -1, 2, -2, 3, -3] {
                let x = n.x + rx * step * k as f32;
                let y = n.y + ry * step * k as f32;
                let mut gz = n.ground;
                let level = match self.ground_z(x, y) {
                    Some(g) => {
                        gz = g;
                        (g - n.ground).abs() < 2.0
                    }
                    None => false,
                };
                let ground = if level { gz } else { n.ground };
                out.push(Spot {
                    x,
                    y,
                    z: ground + fp.bottom + 0.35,
                    heading: n.heading,
                    ground,
                    level: true,
                });
            }
        }
        out
    }

    fn find_spot(
        &self,
        fp: &Footprint,
        model: u64,
        anchor: &AnchorInfo,
        side_first: bool,
        obstacles: &[Box2],
    ) -> Option<Spot> {
        let rp = anchor.pos;
        let rh = anchor.heading;
        let rf = anchor.footprint;

        // The ground under you: the probe answers the highest surface (a bridge
        // above you counts), so only one just under you is believed; else your
        // own height says where it is.
        let mut base_z = rp.2 - rf.bottom;
        if let Some(gz) = self.ground_z(rp.0, rp.1)
            && gz <= rp.2 + 0.5
            && gz > rp.2 - rf.bottom - 3.0
        {
            base_z = gz;
        }

        // Road/kerb slots first (ScooterBros-style kerbside placement).
        let road = self.road_slots(rp, rh, fp, model);
        for s in &road {
            let b = Box2 {
                x: s.x,
                y: s.y,
                z: s.ground + fp.bottom,
                heading: s.heading,
                half_len: fp.half_len,
                half_wid: fp.half_wid,
            };
            if self.clear(&b, obstacles) {
                let d = (s.x - rp.0).hypot(s.y - rp.1);
                self.host.log(
                    LogLevel::Info,
                    &format!("Xenon: spawn on the road, {d:.1} m from you"),
                );
                return Some(*s);
            }
        }
        if !road.is_empty() {
            self.host.log(
                LogLevel::Info,
                "Xenon: no clear road slot nearby; placing it beside you",
            );
        }

        // Beside/ahead/behind grid, facing your way. Rank 0 = level ground,
        // 1 = no ground found, 2 = ground well below you (a drop: it lands);
        // ground well above you (hillside, wall, roof over a tunnel) is never
        // used.
        let fx = -rh.sin();
        let fy = rh.cos();
        let rx = rh.cos();
        let ry = rh.sin();
        let mut best_rank = 3;
        let mut best: Option<Spot> = None;
        for (right, forward) in local_candidates(&rf, fp, side_first) {
            let x = rp.0 + rx * right + fx * forward;
            let y = rp.1 + ry * right + fy * forward;
            let gz_opt = self.ground_z(x, y);
            if let Some(gz) = gz_opt
                && gz > base_z + 2.5
            {
                continue;
            }
            let rank = match gz_opt {
                None => 1,
                Some(gz) if gz > base_z - 2.5 => 0,
                Some(_) => 2,
            };
            if rank >= best_rank {
                continue;
            }
            let ground = match gz_opt {
                Some(gz) if rank == 0 => gz,
                _ => base_z,
            };
            let b = Box2 {
                x,
                y,
                z: ground + fp.bottom,
                heading: rh,
                half_len: fp.half_len,
                half_wid: fp.half_wid,
            };
            if !self.clear(&b, obstacles) {
                continue;
            }
            best = Some(Spot {
                x,
                y,
                z: ground + fp.bottom + 0.35,
                heading: rh,
                ground,
                level: rank == 0,
            });
            best_rank = rank;
            if rank == 0 {
                break;
            }
        }
        best
    }

    // ---- anchor freeze, spawn watch, sink recovery ------------------------------------------------

    fn set_frozen(&self, v: Handle, on: bool) {
        let natives = self.host.natives();
        if natives.exists(FREEZE_ENTITY_POSITION) {
            unsafe {
                let mut out = [];
                let _ = natives.invoke(
                    FREEZE_ENTITY_POSITION,
                    &[v[0], v[1], if on { 1 } else { 0 }],
                    &mut out,
                );
            }
        }
    }

    fn release_freeze(&mut self, spawn_id: Option<u64>) {
        if let Some((v, id)) = self.frozen
            && spawn_id.is_none_or(|s| s == id)
        {
            if self.entity_exists(v) {
                self.set_frozen(v, false);
            }
            self.frozen = None;
        }
    }

    fn freeze_for_spawn(&mut self, vehicle: Option<Handle>, spawn_id: u64) {
        self.release_freeze(None);
        if let Some(v) = vehicle
            && self.entity_exists(v)
        {
            let natives = self.host.natives();
            if natives.exists(FREEZE_ENTITY_POSITION) {
                self.set_frozen(v, true);
                self.frozen = Some((v, spawn_id));
            }
        }
    }

    fn teleport_vehicle(&self, v: Handle, x: f32, y: f32, z: f32) {
        let natives = self.host.natives();
        if natives.exists(SET_ENTITY_COORDS_NO_OFFSET) {
            let cells = pack_vec3(x, y, z);
            unsafe {
                let mut out = [];
                let _ = natives.invoke(
                    SET_ENTITY_COORDS_NO_OFFSET,
                    &[
                        v[0],
                        v[1],
                        cells[0],
                        cells[1],
                        0,
                        0,
                        0,
                        u64::from(0.0f32.to_bits()),
                    ],
                    &mut out,
                );
            }
        }
        if natives.exists(SET_ENTITY_VELOCITY) {
            let zero = pack_vec3(0.0, 0.0, 0.0);
            unsafe {
                let mut out = [];
                let _ = natives.invoke(
                    SET_ENTITY_VELOCITY,
                    &[v[0], v[1], zero[0], zero[1]],
                    &mut out,
                );
            }
        }
    }

    fn tick_watches(&mut self, dt: f64, player_ready: bool) {
        if self.watches.is_empty() {
            return;
        }
        if !player_ready {
            self.release_freeze(None);
            self.watches.clear();
            return;
        }
        let dt = dt.max(0.0);
        let ped = self.ped_handle();
        let mut i = 0;
        while i < self.watches.len() {
            let mut done = false;
            self.watches[i].elapsed += dt;

            if self.watches[i].vehicle.is_none() {
                // The create queue is async and returns no handle: find the
                // vehicle by its model near the chosen spot, ignoring every
                // vehicle that was already there.
                let model = self.watches[i].model;
                let spot = self.watches[i].spot;
                let known = self.watches[i].known.clone();
                let mut found: Option<(f32, Handle)> = None;
                if let Some(p) = ped {
                    for h in self.nearby_vehicles(p, (spot.x, spot.y, spot.z), 40.0, 96) {
                        if known.contains(&h) {
                            continue;
                        }
                        if self.entity_model(h) != Some(model) {
                            continue;
                        }
                        let Some((hx, hy, hz)) = self.entity_coords(h) else {
                            continue;
                        };
                        let d =
                            ((hx - spot.x).powi(2) + (hy - spot.y).powi(2) + (hz - spot.z).powi(2))
                                .sqrt();
                        if d > 25.0 {
                            continue;
                        }
                        if found.is_none_or(|(best, _)| d < best) {
                            found = Some((d, h));
                        }
                    }
                }
                if let Some((_, h)) = found {
                    let id = self.watches[i].spawn_id;
                    self.release_freeze(Some(id));
                    self.watches[i].vehicle = Some(h);
                    self.watches[i].created_elapsed = self.watches[i].elapsed;
                    if !self.spawned.contains(&h) {
                        self.spawned.push(h);
                    }
                    self.host.log(
                        LogLevel::Info,
                        &format!(
                            "Xenon: {} appeared at ({:.1}, {:.1}, {:.1})",
                            self.watches[i].name, spot.x, spot.y, spot.z
                        ),
                    );
                } else if self.watches[i].elapsed > CREATE_WAIT_SECS {
                    let id = self.watches[i].spawn_id;
                    let name = self.watches[i].name.clone();
                    self.release_freeze(Some(id));
                    self.host.log(
                        LogLevel::Warn,
                        &format!(
                            "Xenon: {name} did not appear within {CREATE_WAIT_SECS:.0}s (create queue may be busy)"
                        ),
                    );
                    done = true;
                }
            } else if let Some(v) = self.watches[i].vehicle {
                if !self.entity_exists(v) {
                    done = true;
                } else {
                    let mut ready_for_watch = true;
                    if !self.watches[i].preset_applied {
                        if self.watches[i].preset_wait > 0 {
                            // Let the title finish populating default modkit
                            // parts before swapping in the preset.
                            self.watches[i].preset_wait -= 1;
                            ready_for_watch = false;
                        } else {
                            let preset = self.watches[i].preset;
                            let fitted = self.apply_vehicle_preset(v, preset);
                            self.watches[i].preset_applied = true;
                            self.watches[i].created_elapsed = self.watches[i].elapsed;
                            if fitted {
                                self.host.log(
                                    LogLevel::Info,
                                    &format!(
                                        "Xenon: applied preset {preset:#010x} to {}",
                                        self.watches[i].name
                                    ),
                                );
                            }
                        }
                    }
                    if ready_for_watch {
                        let since = self.watches[i].elapsed - self.watches[i].created_elapsed;
                        if since >= 0.0 {
                            if let Some((_, _, z)) = self.entity_coords(v) {
                                let spot = self.watches[i].spot;
                                if z < spot.ground - 3.0 {
                                    self.teleport_vehicle(v, spot.x, spot.y, spot.z);
                                    self.host.log(
                                        LogLevel::Warn,
                                        &format!(
                                            "Xenon: {} sank to z {z:.1} (ground {:.1}): put back at {:.1}",
                                            self.watches[i].name, spot.ground, spot.z
                                        ),
                                    );
                                    done = true;
                                }
                            }
                            if !done && since >= SINK_WATCH_SECS {
                                done = true;
                            }
                        }
                    }
                }
            }
            if done {
                self.watches.remove(i);
            } else {
                i += 1;
            }
        }
    }

    fn mod_installed(&self, v: Handle, part: u32) -> bool {
        let natives = self.host.natives();
        if !natives.exists(IS_MOD_INSTALLED_ON_VEHICLE) {
            return false;
        }
        unsafe { natives.call::<1>(IS_MOD_INSTALLED_ON_VEHICLE, &[v[0], v[1], u64::from(part)]) }
            .map(|r| (r[0] & 0xFF) != 0)
            .unwrap_or(false)
    }

    fn add_mod(&self, v: Handle, part: u32) {
        let natives = self.host.natives();
        if natives.exists(SET_VEHICLE_MOD_ADD) {
            unsafe {
                let _ = natives.invoke(
                    SET_VEHICLE_MOD_ADD,
                    &[v[0], v[1], u64::from(part), 0],
                    &mut [],
                );
            }
        }
    }

    /// Applies a factory preset to a freshly spawned base model. Three
    /// presets (the police Stockade's 0x526BC3A0 / 0x6459677B and the black
    /// Tempesta's 0x691E2C3B) omit the body part in 1.0.2.1: remember the
    /// plain body parts before applying and put any the preset drops back
    /// with `SET_VEHICLE_MOD_ADD`, exactly as VISE/Kerosene's
    /// `apply_vehicle_kit` does.
    fn apply_vehicle_preset(&self, v: Handle, preset: u32) -> bool {
        const STOCKADE_KEEP: [u32; 11] = [
            0xD4F4_F125,
            0x8820_1601,
            0xF4E5_9FE4,
            0x44FD_5428,
            0x4115_8B4C,
            0x720D_918D,
            0xF53E_76AD,
            0xBE10_1AAD,
            0xE2FF_D230,
            0x004D_ED54,
            0x7633_AF9D,
        ];
        const TEMPESTA_KEEP: [u32; 2] = [0x5CB3_6189, 0xF459_4156];
        let natives = self.host.natives();
        if !natives.exists(APPLY_VEHICLE_PRESET_BY_HASH) {
            self.host.log(
                LogLevel::Warn,
                "Xenon: vehicle preset native unavailable; left the plain model",
            );
            return false;
        }
        let is_stockade = matches!(preset, 0x526B_C3A0 | 0x6459_677B);
        let bodyless = is_stockade || preset == 0x691E_2C3B;
        if !bodyless {
            let ok = unsafe {
                natives.call_void(
                    APPLY_VEHICLE_PRESET_BY_HASH,
                    &[v[0], v[1], u64::from(preset)],
                )
            };
            if !ok {
                self.host.log(
                    LogLevel::Warn,
                    &format!("Xenon: preset {preset:#010x} could not be applied"),
                );
            }
            return ok;
        }
        let keep: &[u32] = if is_stockade {
            &STOCKADE_KEEP
        } else {
            &TEMPESTA_KEEP
        };
        let mut before = Vec::new();
        for &part in keep {
            if self.mod_installed(v, part) {
                before.push(part);
            }
        }
        if before.is_empty() || (is_stockade && before[0] != STOCKADE_KEEP[0]) {
            self.host.log(
                LogLevel::Warn,
                &format!("Xenon: preset {preset:#010x} omitted the car's body; left it plain"),
            );
            return false;
        }
        let ok = unsafe {
            natives.call_void(
                APPLY_VEHICLE_PRESET_BY_HASH,
                &[v[0], v[1], u64::from(preset)],
            )
        };
        if !ok {
            return false;
        }
        for &part in &before {
            if !self.mod_installed(v, part) {
                self.add_mod(v, part);
            }
        }
        for &part in &before {
            if !self.mod_installed(v, part) {
                self.host.log(
                    LogLevel::Warn,
                    &format!(
                        "Xenon: preset {preset:#010x} dropped body part {part:#010x} that could not be refitted"
                    ),
                );
                return false;
            }
        }
        true
    }

    // ---- thrusters (hold-to-fire rocket lift & flight, real physics) --------------------------------

    fn thrust_natives_ready(&self) -> bool {
        let natives = self.host.natives();
        natives.exists(APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS)
            && natives.exists(APPLY_FORCE_TO_ENTITY)
            && natives.exists(GET_ENTITY_SPEED_VECTOR)
            && natives.exists(GET_CONTROL_UNBOUND_NORMAL)
            && natives.exists(GET_PED_IN_VEHICLE_SEAT)
            && natives.exists(IS_ENTITY_IN_AIR)
            && natives.exists(IS_ENTITY_DEAD)
            && (natives.exists(GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS)
                || natives.exists(GET_ENTITY_FORWARD_VECTOR))
    }

    fn is_thruster_vehicle(&self, model: u64) -> bool {
        model != 0 && self.is_road_vehicle(model) && is_road_model_key(model)
    }

    fn is_driver(&self, ped: Handle, veh: Handle) -> bool {
        let natives = self.host.natives();
        if !natives.exists(GET_PED_IN_VEHICLE_SEAT) {
            return false;
        }
        let driver_seat = u64::from((-1i32) as u32);
        unsafe {
            natives.call::<2>(
                GET_PED_IN_VEHICLE_SEAT,
                &[veh[0], veh[1], driver_seat],
            )
        }
        .map(|seat| seat == ped)
        .unwrap_or(false)
    }

    fn entity_dead(&self, h: Handle) -> bool {
        let natives = self.host.natives();
        if !natives.exists(IS_ENTITY_DEAD) {
            return false;
        }
        unsafe { natives.call::<1>(IS_ENTITY_DEAD, &[h[0], h[1]]) }
            .map(|r| (r[0] & 0xFF) != 0)
            .unwrap_or(false)
    }

    fn entity_in_air(&self, h: Handle) -> bool {
        let natives = self.host.natives();
        if !natives.exists(IS_ENTITY_IN_AIR) {
            return false;
        }
        unsafe { natives.call::<1>(IS_ENTITY_IN_AIR, &[h[0], h[1]]) }
            .map(|r| (r[0] & 0xFF) != 0)
            .unwrap_or(false)
    }

    fn control_value(&self, control: u32) -> f32 {
        let natives = self.host.natives();
        if !natives.exists(GET_CONTROL_UNBOUND_NORMAL) {
            return 0.0;
        }
        unsafe {
            natives.call::<1>(
                GET_CONTROL_UNBOUND_NORMAL,
                &[0, u64::from(control)],
            )
        }
        .map(|r| f32::from_bits(r[0] as u32))
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
    }

    fn flight_input(&self) -> DriverInput {
        DriverInput::from_axes(
            self.control_value(INPUT_VEH_MOVE_LR),
            self.control_value(INPUT_VEH_ACCELERATE),
            self.control_value(INPUT_VEH_BRAKE),
        )
    }

    fn entity_speed_vector(&self, h: Handle) -> Option<[f32; 3]> {
        let natives = self.host.natives();
        if !natives.exists(GET_ENTITY_SPEED_VECTOR) {
            return None;
        }
        // FALSE = world space, matching Kerosene's brake/speed reads.
        let cells = unsafe {
            natives.call::<2>(GET_ENTITY_SPEED_VECTOR, &[h[0], h[1], 0])
        }?;
        let (x, y, z) = unpack_vec3(cells);
        (x.is_finite() && y.is_finite() && z.is_finite()).then_some([x, y, z])
    }

    fn world_offset(&self, h: Handle, x: f32, y: f32, z: f32) -> Option<(f32, f32, f32)> {
        let natives = self.host.natives();
        if !natives.exists(GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS) {
            return None;
        }
        let cells = pack_vec3(x, y, z);
        let res = unsafe {
            natives.call::<2>(
                GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS,
                &[h[0], h[1], cells[0], cells[1]],
            )
        }?;
        let (ox, oy, oz) = unpack_vec3(res);
        (ox.is_finite() && oy.is_finite() && oz.is_finite()).then_some((ox, oy, oz))
    }

    /// Vehicle local axes (right +X, forward +Y, up +Z) in world space, read
    /// through the game's own local-to-world transform so roll and pitch are
    /// exact without writing rotation.
    fn vehicle_basis(&self, h: Handle) -> Option<Basis> {
        if let (Some(origin), Some(fwd_pt), Some(right_pt)) = (
            self.world_offset(h, 0.0, 0.0, 0.0),
            self.world_offset(h, 0.0, 1.0, 0.0),
            self.world_offset(h, 1.0, 0.0, 0.0),
        ) {
            let forward = [
                fwd_pt.0 - origin.0,
                fwd_pt.1 - origin.1,
                fwd_pt.2 - origin.2,
            ];
            let right = [
                right_pt.0 - origin.0,
                right_pt.1 - origin.1,
                right_pt.2 - origin.2,
            ];
            if let Some(basis) = basis_from_forward_right(forward, right) {
                return Some(basis);
            }
        }
        let natives = self.host.natives();
        if !natives.exists(GET_ENTITY_FORWARD_VECTOR) {
            return None;
        }
        let cells = unsafe { natives.call::<2>(GET_ENTITY_FORWARD_VECTOR, &[h[0], h[1]]) }?;
        let (fx, fy, fz) = unpack_vec3(cells);
        if !(fx.is_finite() && fy.is_finite() && fz.is_finite()) {
            return None;
        }
        // Fallback: level right axis from forward × world up.
        basis_from_forward_right([fx, fy, fz], [fy, -fx, 0.0])
    }

    fn apply_com_impulse(&self, v: Handle, impulse: [f32; 3]) -> bool {
        if !(impulse[0].is_finite() && impulse[1].is_finite() && impulse[2].is_finite()) {
            return false;
        }
        if impulse[0] == 0.0 && impulse[1] == 0.0 && impulse[2] == 0.0 {
            return true;
        }
        let natives = self.host.natives();
        if !natives.exists(APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS) {
            return false;
        }
        let cells = pack_vec3(impulse[0], impulse[1], impulse[2]);
        // (Entity, forceType=1, world Vec3, p3=FALSE, isDirectionRel=FALSE,
        //  isForceRel=TRUE, p6=FALSE): mass-scaled world impulse, as Kerosene.
        unsafe {
            natives.call_void(
                APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS,
                &[v[0], v[1], 1, cells[0], cells[1], 0, 0, 1, 0],
            )
        }
    }

    fn apply_force_at_offset(&self, v: Handle, force: [f32; 3], offset: [f32; 3]) -> bool {
        if !(force[0].is_finite()
            && force[1].is_finite()
            && force[2].is_finite()
            && offset[0].is_finite()
            && offset[1].is_finite()
            && offset[2].is_finite())
        {
            return false;
        }
        let natives = self.host.natives();
        if !natives.exists(APPLY_FORCE_TO_ENTITY) {
            return false;
        }
        let f = pack_vec3(force[0], force[1], force[2]);
        let o = pack_vec3(offset[0], offset[1], offset[2]);
        // Kerosene's verified world-space force call:
        // (Entity, forceType=1, world force, world offset, component=0,
        //  isDirectionRel=FALSE, ignoreUpVec=TRUE, isForceRel=TRUE,
        //  p8=FALSE, p9=TRUE).
        unsafe {
            natives.call_void(
                APPLY_FORCE_TO_ENTITY,
                &[
                    v[0], v[1], 1, f[0], f[1], o[0], o[1], 0, 0, 1, 1, 0, 1,
                ],
            )
        }
    }

    fn start_thruster_flame(&self, v: Handle, offset: [f32; 3]) -> i32 {
        if !(offset[0].is_finite() && offset[1].is_finite() && offset[2].is_finite()) {
            return 0;
        }
        let natives = self.host.natives();
        if !natives.exists(HAS_NAMED_PTFX_ASSET_LOADED)
            || !natives.exists(USE_PARTICLE_FX_ASSET)
            || !natives.exists(START_PTFX_LOOPED_ON_ENTITY)
        {
            return 0;
        }
        let loaded = unsafe {
            natives.call::<1>(
                HAS_NAMED_PTFX_ASSET_LOADED,
                &[u64::from(PFX_CORE_ASSET)],
            )
        }
        .map(|r| (r[0] & 0xFF) != 0)
        .unwrap_or(false);
        if !loaded {
            if natives.exists(REQUEST_NAMED_PTFX_ASSET) {
                unsafe {
                    natives.call_void(
                        REQUEST_NAMED_PTFX_ASSET,
                        &[u64::from(PFX_CORE_ASSET)],
                    );
                }
            }
            return 0;
        }
        unsafe {
            natives.call_void(
                USE_PARTICLE_FX_ASSET,
                &[u64::from(PFX_CORE_ASSET)],
            );
        }
        let o = pack_vec3(offset[0], offset[1], offset[2]);
        let r = pack_vec3(0.0, 0.0, 0.0);
        // (fxHash, Entity, local offset Vec3, local rot Vec3, scale,
        //  p5..p8 BOOLs [p8 is a skipped legacy slot], p9=0).
        let cells = unsafe {
            natives.call::<1>(
                START_PTFX_LOOPED_ON_ENTITY,
                &[
                    u64::from(PFX_FIRE_TORCH),
                    v[0],
                    v[1],
                    o[0],
                    o[1],
                    r[0],
                    r[1],
                    u64::from(THRUSTER_FLAME_SCALE.to_bits()),
                    0,
                    0,
                    0,
                    0,
                    0,
                ],
            )
        };
        cells
            .map(|r| r[0] as u32 as i32)
            .filter(|&h| h > 0)
            .unwrap_or(0)
    }

    fn thruster_flame_exists(&self, handle: i32) -> bool {
        if handle <= 0 {
            return false;
        }
        let natives = self.host.natives();
        if !natives.exists(DOES_PARTICLE_FX_LOOPED_EXIST) {
            return true;
        }
        unsafe {
            natives.call::<1>(
                DOES_PARTICLE_FX_LOOPED_EXIST,
                &[u64::from(handle as u32)],
            )
        }
        .map(|r| (r[0] & 0xFF) != 0)
        .unwrap_or(true)
    }

    /// Two rear flames attached to the car while its thrusters fire.
    fn ensure_thruster_fx(&mut self, v: Handle, model: u64) {
        let fp = self.footprint_for(model);
        let offsets = [
            [
                -fp.half_wid * 0.55,
                -fp.half_len + 0.15,
                -fp.bottom * 0.55,
            ],
            [
                fp.half_wid * 0.55,
                -fp.half_len + 0.15,
                -fp.bottom * 0.55,
            ],
        ];
        for i in 0..self.thruster_fx.len() {
            let handle = self.thruster_fx[i];
            if handle > 0 && self.thruster_flame_exists(handle) {
                continue;
            }
            let h = self.start_thruster_flame(v, offsets[i]);
            self.thruster_fx[i] = h;
        }
    }

    fn stop_thruster_fx(&mut self, remove: bool) {
        let handles = self.thruster_fx;
        self.thruster_fx = [0; 2];
        let natives = self.host.natives();
        for h in handles {
            if h <= 0 {
                continue;
            }
            if natives.exists(STOP_PARTICLE_FX_LOOPED) {
                unsafe {
                    natives.call_void(
                        STOP_PARTICLE_FX_LOOPED,
                        &[u64::from(h as u32), 0],
                    );
                }
            }
            if remove && natives.exists(REMOVE_PARTICLE_FX) {
                unsafe {
                    natives.call_void(
                        REMOVE_PARTICLE_FX,
                        &[u64::from(h as u32), 0],
                    );
                }
            }
        }
    }

    fn reset_thrusters(&mut self) {
        self.stop_thruster_fx(true);
        self.thrusters_armed = false;
        self.thrusters_vehicle = None;
        self.thrusters_prev_basis = None;
        self.thrusters_last_timer = None;
        self.thrusters_firing = false;
    }

    fn game_timer(&self) -> Option<u32> {
        let natives = self.host.natives();
        if !natives.exists(GET_GAME_TIMER) {
            return None;
        }
        unsafe { natives.call::<1>(GET_GAME_TIMER, &[]) }.map(|r| r[0] as u32)
    }

    fn auto_disarm_thrusters(&mut self, reason: &str) -> String {
        let was_firing = self.thrusters_firing;
        self.reset_thrusters();
        self.host.log(
            LogLevel::Info,
            &format!(
                "Xenon: thrusters off ({reason}{})",
                if was_firing { ", was firing" } else { "" }
            ),
        );
        format!("Thrusters off — {reason}")
    }

    fn arm_thrusters(&mut self, fire_binding: &str) -> String {
        if !self.thrust_natives_ready() {
            return "Thruster physics natives unavailable".to_string();
        }
        let Some(ped) = self.ped_handle() else {
            return "Player not ready".to_string();
        };
        let Some(veh) = self.vehicle_in_use(ped) else {
            return "Enter a road vehicle first".to_string();
        };
        if !self.is_driver(ped, veh) {
            return "Sit in the driver's seat first".to_string();
        }
        let model = self.entity_model(veh).unwrap_or(0);
        if !self.is_thruster_vehicle(model) {
            return "Thrusters only fit road vehicles".to_string();
        }
        self.stop_thruster_fx(true);
        self.thrusters_armed = true;
        self.thrusters_vehicle = Some(veh);
        self.thrusters_prev_basis = None;
        self.thrusters_last_timer = self.game_timer();
        self.thrusters_firing = false;
        let binding = if fire_binding.trim().is_empty() {
            "E"
        } else {
            fire_binding.trim()
        };
        self.host.log(
            LogLevel::Info,
            &format!("Xenon: thrusters armed on model {model:#x}; hold {binding} to fire"),
        );
        format!("Thrusters armed — hold {binding} to fire")
    }

    /// Runs every tick while thrusters are armed. Fires only when `fire_requested`
    /// (menu closed + action held), from the driver seat of a road vehicle.
    /// Stops immediately when firing stops; auto-disarms on exit, vehicle change,
    /// deletion/death, non-road vehicle, or player loss.
    pub fn tick_thrusters(
        &mut self,
        dt: f64,
        fire_requested: bool,
        player_ready: bool,
    ) -> Option<String> {
        if !self.thrusters_armed {
            return None;
        }
        if !player_ready {
            return Some(self.auto_disarm_thrusters("player not ready"));
        }
        let Some(ped) = self.ped_handle() else {
            return Some(self.auto_disarm_thrusters("player not ready"));
        };
        let Some(veh) = self.vehicle_in_use(ped) else {
            return Some(self.auto_disarm_thrusters("left the vehicle"));
        };
        match self.thrusters_vehicle {
            Some(armed) if armed != veh => {
                return Some(self.auto_disarm_thrusters("vehicle changed"));
            }
            None => self.thrusters_vehicle = Some(veh),
            _ => {}
        }
        if self.entity_dead(ped) || self.entity_dead(veh) {
            return Some(self.auto_disarm_thrusters("vehicle wrecked"));
        }
        if !self.is_driver(ped, veh) {
            return Some(self.auto_disarm_thrusters("left the driver's seat"));
        }
        let model = self.entity_model(veh).unwrap_or(0);
        if !self.is_thruster_vehicle(model) {
            return Some(self.auto_disarm_thrusters("not a road vehicle"));
        }
        // Track the game clock on every armed tick (idle frames too) so the
        // first frame of the next press has a real step instead of a skipped
        // unknown step.
        let timer = self.game_timer();
        let mut timer_seen = false;
        let mut timer_step = None;
        if let Some(now) = timer {
            timer_seen = true;
            timer_step = self.thrusters_last_timer.map(|prev| now.wrapping_sub(prev));
            self.thrusters_last_timer = Some(now);
        } else {
            self.thrusters_last_timer = None;
        }
        if !fire_requested {
            self.stop_thruster_fx(false);
            if self.thrusters_firing {
                self.thrusters_firing = false;
                self.host.log(LogLevel::Info, "Xenon: thrusters released");
            }
            self.thrusters_prev_basis = None;
            return None;
        }
        if !self.thrust_natives_ready() {
            return Some(self.auto_disarm_thrusters("physics natives unavailable"));
        }
        // Use the game's own clock so a paused frame (timer stood) or a frame
        // after a load (large gap) cannot pile impulses onto the car.
        let dt = if timer_seen {
            match timer_step {
                Some(step) if step > 0 && step <= 250 => {
                    (step as f32 / 1000.0).min(MAX_TICK_DT)
                }
                _ => {
                    self.thrusters_prev_basis = None;
                    return None;
                }
            }
        } else {
            if !(dt.is_finite() && dt > 0.0) {
                return None;
            }
            (dt as f32).min(MAX_TICK_DT)
        };
        let Some(basis) = self.vehicle_basis(veh) else {
            return None;
        };
        let Some(velocity) = self.entity_speed_vector(veh) else {
            return None;
        };
        let input = self.flight_input();
        let airborne = self.entity_in_air(veh);
        let output = compute_thrust(
            input,
            basis,
            self.thrusters_prev_basis,
            dt,
            velocity,
            airborne,
        );
        self.apply_com_impulse(veh, output.com_impulse);
        if airborne {
            for pair in output.couples {
                if pair.force[0].abs() + pair.force[1].abs() + pair.force[2].abs() < 1e-5 {
                    continue;
                }
                self.apply_force_at_offset(veh, pair.force, pair.offset);
                let opposite = opposite_pair(pair);
                self.apply_force_at_offset(veh, opposite.force, opposite.offset);
            }
        }
        self.ensure_thruster_fx(veh, model);
        self.thrusters_prev_basis = Some(basis);
        if !self.thrusters_firing {
            self.thrusters_firing = true;
            self.host.log(
                LogLevel::Info,
                &format!(
                    "Xenon: thrusters firing on model {model:#x} (throttle={:.2}, steer={:.2}, {})",
                    input.climb,
                    input.steer,
                    if airborne { "airborne" } else { "grounded" }
                ),
            );
        }
        None
    }

    pub fn apply_tune(&mut self, action: TuneAction, fire_binding: &str) -> String {
        if action == TuneAction::Thrusters {
            if self.thrusters_armed {
                self.reset_thrusters();
                self.host.log(LogLevel::Info, "Xenon: thrusters off");
                return "Thrusters off".to_string();
            }
            return self.arm_thrusters(fire_binding);
        }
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
            TuneAction::Thrusters => unreachable!("handled above"),
        }
    }

    pub fn shutdown(&mut self) {
        self.reset_thrusters();
        self.host.log(LogLevel::Info, "Xenon: thrusters off (shutdown)");
        self.release_freeze(None);
        self.watches.clear();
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
    fn vec3_pack_unpack_round_trips() {
        let cells = pack_vec3(-123.5, 456.25, 78.75);
        let (x, y, z) = unpack_vec3(cells);
        assert_eq!(x, -123.5);
        assert_eq!(y, 456.25);
        assert_eq!(z, 78.75);
    }

    #[test]
    fn footprint_parses_game_dimensions_and_rejects_implausible_ones() {
        let fp = Footprint::from_bounds([-1.0, -2.5, -1.0], [1.0, 2.5, 1.5]).unwrap();
        assert!((fp.half_wid - 1.0).abs() < 1e-5);
        assert!((fp.half_len - 2.5).abs() < 1e-5);
        assert!((fp.bottom - 1.0).abs() < 1e-5);

        // Origin below its base (or at it), absurd size, NaN: rejected.
        assert!(Footprint::from_bounds([-1.0, -2.5, 0.0], [1.0, 2.5, 1.5]).is_none());
        assert!(Footprint::from_bounds([-0.01, -2.5, -1.0], [0.01, 2.5, 1.5]).is_none());
        assert!(Footprint::from_bounds([-1.0, -2.5, -1.0], [f32::NAN, 2.5, 1.5]).is_none());
    }

    #[test]
    fn overlap_uses_footprints_gap_and_height_level() {
        let a = Box2 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
            heading: 0.0,
            half_len: 2.5,
            half_wid: 1.0,
        };
        let mut b = a;
        assert!(boxes_overlap(&a, &b, GAP));
        // Nose to tail: 2.5 + 2.5 + 1.2 = 6.2 m centre distance clears it.
        b.y = 6.1;
        assert!(boxes_overlap(&a, &b, GAP));
        b.y = 6.3;
        assert!(!boxes_overlap(&a, &b, GAP));
        // Another level (over a bridge) never overlaps.
        b.y = 0.0;
        b.z = 4.0;
        assert!(!boxes_overlap(&a, &b, GAP));
        // Side by side: 1.0 + 1.0 + 1.2 = 3.2 m.
        b.z = 0.0;
        b.x = 3.3;
        assert!(!boxes_overlap(&a, &b, GAP));
        b.x = 3.1;
        assert!(boxes_overlap(&a, &b, GAP));
    }

    #[test]
    fn local_candidates_start_past_your_front_then_beside() {
        let rf = Footprint::PED;
        let fp = Footprint::DEFAULT;
        let ahead = rf.half_len + GAP + 0.8 + fp.half_len;
        let beside = rf.half_wid + GAP + 0.6 + fp.half_wid;
        let straight = local_candidates(&rf, &fp, false);
        assert_eq!(straight[0], (0.0, ahead));
        // Row 0 holds the centre, 3 side pairs and then beside-you; row 1
        // starts right after it.
        assert_eq!(straight[1], (fp.half_wid * 2.0 + GAP + 0.6, ahead));
        assert_eq!(straight[7], (beside, 0.0));
        assert_eq!(straight[8], (-beside, 0.0));
        assert_eq!(straight[9], (0.0, ahead + fp.half_len * 2.0 + GAP + 0.8));
        let moving = local_candidates(&rf, &fp, true);
        assert_eq!(moving[0], (beside, 0.0));
        assert_eq!(moving[1], (-beside, 0.0));
    }

    #[test]
    fn node_heading_accepts_degrees_or_radians() {
        let deg = normalize_node_heading(90.0);
        assert!((deg - core::f32::consts::FRAC_PI_2).abs() < 1e-4);
        assert!((normalize_node_heading(1.25) - 1.25).abs() < 1e-6);
    }
}
