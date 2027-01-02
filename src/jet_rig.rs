//! Host side of the thrusters: arming, forces, particle effects and HUD state.
//! Native hashes and argument layouts match the verified 1.0.2.1 calls in `game.rs`.

use pengvin_mod::{Host, LogLevel};

use crate::catalog::is_road_model_key;
use crate::game::{Footprint, pack_vec3, unpack_vec3};
use crate::jet::{self, Bank, Jets, Mode, NOZZLES, Style, Tank, joaat};
use crate::thrusters::{
    Basis, DriverInput, MAX_TICK_DT, basis_from_forward_right, opposite_pair,
};

type Handle = [u64; 2];

const GET_PLAYER_PED: u64 = 0x2DFE_46C8_D8A0_DAA1;
const GET_VEHICLE_PED_IS_USING: u64 = 0xE5D1_5782_9F6B_52FE;
const DOES_ENTITY_EXIST: u64 = 0xD1F0_E988_2BD4_2914;
const GET_ENTITY_MODEL: u64 = 0x6DEF_2C9A_2589_560C;
const GET_PED_IN_VEHICLE_SEAT: u64 = 0x8F49_AC99_44BF_22DD;
const GET_MODEL_DIMENSIONS: u64 = 0x2FAB_5818_2347_222A;
const GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS: u64 = 0x4F1E_D7B7_E766_0CD7;
const GET_ENTITY_FORWARD_VECTOR: u64 = 0xA44F_6468_DBED_263F;
const GET_ENTITY_SPEED_VECTOR: u64 = 0x95BE_623A_0D24_F67E;
const IS_ENTITY_IN_AIR: u64 = 0xB68D_FF49_7791_C813;
const APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS: u64 = 0xACCB_24C8_CE25_8313;
const APPLY_FORCE_TO_ENTITY: u64 = 0xCCC0_F63B_0EA1_70A2;
const GET_GAME_TIMER: u64 = 0x582C_0998_B098_1713;
const GET_CONTROL_UNBOUND_NORMAL: u64 = 0x13AD_F63A_A47B_2F63;
const INPUT_STEER: u32 = 0xF1E2_852C;
const INPUT_ACCELERATE: u32 = 0x5B9F_D4E2;
const INPUT_BRAKE: u32 = 0x6E1F_639B;
const HAS_NAMED_PTFX_ASSET_LOADED: u64 = 0x6EC7_0A29_9A44_8D0D;
const REQUEST_NAMED_PTFX_ASSET: u64 = 0x43F2_B170_0D4D_CAC4;
const USE_PARTICLE_FX_ASSET: u64 = 0x3DCB_22ED_5EF2_4F80;
const START_PTFX_LOOPED_ON_ENTITY: u64 = 0x5841_BD56_08DD_AE5F;
const STOP_PARTICLE_FX_LOOPED: u64 = 0xF774_ECC4_DD68_F0C5;
const REMOVE_PARTICLE_FX: u64 = 0x8636_76D6_BA6A_670A;
const DOES_PARTICLE_FX_LOOPED_EXIST: u64 = 0x9E17_70D5_622A_500A;

/// Non-road model tests (same verified hashes as `game.rs`).
const NOT_ROAD_MODEL_NATIVES: [u64; 5] = [
    0xA48B_C4EA_8663_0383, // BOAT
    0xB987_4E62_FB53_9C94, // JETSKI
    0x6241_EB3F_464A_92E9, // HELI
    0x5350_7852_9427_C5E3, // PLANE
    0x3E12_0E8B_03F7_3707, // TRAIN
];

const ASSET: u32 = joaat("core");
const AIR_FX: u32 = joaat("veh_engine_smoke_plane_prop");
const FLAME_FX: u32 = joaat("ent_amb_fire_flare");
const DUST_FX: u32 = joaat("veh_air_downwash_dirt");

/// Flames cover the rear and down nozzles only.
const FLAMES: usize = 8;
const DUST_SLOT: usize = NOZZLES + FLAMES;
const SLOTS: usize = DUST_SLOT + 1;

#[derive(Clone, Copy)]
pub struct Hud {
    pub level: f32,
    pub mode: Mode,
    pub style: Style,
}

pub struct Rig {
    host: Host,
    armed: bool,
    vehicle: Handle,
    footprint: Footprint,
    mode: Mode,
    style: Style,
    tank: Tank,
    jets: Jets,
    prev_basis: Option<Basis>,
    last_timer: Option<i32>,
    was_empty: bool,
    fx: [i32; SLOTS],
    fx_warned: bool,
}

impl Rig {
    pub fn new(host: Host) -> Self {
        Self {
            host,
            armed: false,
            vehicle: [0; 2],
            footprint: Footprint::DEFAULT,
            mode: Mode::Thrust,
            style: Style::Air,
            tank: Tank::FULL,
            jets: Jets::default(),
            prev_basis: None,
            last_timer: None,
            was_empty: false,
            fx: [0; SLOTS],
            fx_warned: false,
        }
    }

    pub fn armed(&self) -> bool {
        self.armed
    }

    /// Still needs ticking: armed, or the tank is refilling.
    pub fn needs_tick(&self) -> bool {
        self.armed || self.tank.level < 1.0
    }

    pub fn hud(&self) -> Option<Hud> {
        self.armed.then_some(Hud {
            level: self.tank.level,
            mode: self.mode,
            style: self.style,
        })
    }

    pub fn cycle_mode(&mut self) -> String {
        self.mode = match self.mode {
            Mode::Thrust => Mode::Rocket,
            Mode::Rocket => Mode::Thrust,
        };
        self.release();
        format!("Thruster mode: {:?}", self.mode)
    }

    pub fn cycle_style(&mut self) -> String {
        self.style = match self.style {
            Style::Air => Style::Boost,
            Style::Boost => Style::Air,
        };
        self.release();
        format!("Thruster style: {:?}", self.style)
    }

    pub fn toggle(&mut self, binding: &str) -> String {
        if self.armed {
            return self.disarm("toggled");
        }
        let natives = self.host.natives();
        let required = [
            GET_PLAYER_PED,
            GET_VEHICLE_PED_IS_USING,
            GET_PED_IN_VEHICLE_SEAT,
            GET_ENTITY_MODEL,
            GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS,
            APPLY_FORCE_TO_ENTITY,
            APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS,
        ];
        if !required.iter().all(|&hash| natives.exists(hash)) {
            return "Thrusters unavailable: missing game natives".to_string();
        }
        let Some(car) = self.driver_vehicle() else {
            return "Drive a road vehicle first".to_string();
        };
        if !self.is_road(car) {
            return "Thrusters only fit road vehicles".to_string();
        }
        self.armed = true;
        self.vehicle = car;
        self.footprint = self.measure(car);
        self.fx_warned = false;
        self.asset_ready();
        format!("Thrusters armed: hold {binding} (LB + D-pad left: mode, right: flames)")
    }

    pub fn shutdown(&mut self) {
        if self.armed {
            let _ = self.disarm("shutdown");
        }
    }

    pub fn tick(&mut self, dt: f64, fire: bool, player_ready: bool) -> Option<String> {
        let step = self.clock_step(dt);
        if !self.armed {
            self.tank.recharge(step);
            return None;
        }
        if !player_ready {
            return Some(self.disarm("no player"));
        }
        let Some(car) = self.driver_vehicle() else {
            return Some(self.disarm("left the driver seat"));
        };
        if car != self.vehicle {
            return Some(self.disarm("switched vehicle"));
        }
        if !fire {
            self.release();
            self.tank.recharge(step);
            return None;
        }
        if step <= 0.0 {
            return None;
        }
        if !self.exists(car) {
            return Some(self.disarm("vehicle gone"));
        }
        let Some(basis) = self.basis(car) else {
            self.release();
            return None;
        };
        let input = self.driver_input();
        let airborne = self.airborne(car);
        let velocity = self.velocity(car);
        let out = jet::step(
            self.mode,
            &mut self.jets,
            &mut self.tank,
            input,
            basis,
            self.prev_basis,
            step,
            velocity,
            airborne,
            jet::mass_scale(&self.footprint),
        );
        self.prev_basis = Some(basis);

        self.push_center(car, out.impulse);
        for pair in out.couples {
            if pair.force[0].abs() + pair.force[1].abs() + pair.force[2].abs() < 1e-5 {
                continue;
            }
            let opposite = opposite_pair(pair);
            self.push_at(car, pair.force, pair.offset);
            self.push_at(car, opposite.force, opposite.offset);
        }
        self.effects(car, input.steer, airborne);

        let empty = self.tank.level <= 0.0;
        let newly_empty = empty && !self.was_empty;
        self.was_empty = empty;
        newly_empty.then(|| "Air tank empty: release to recharge".to_string())
    }

    fn disarm(&mut self, reason: &str) -> String {
        self.release();
        self.armed = false;
        self.vehicle = [0; 2];
        format!("Thrusters off ({reason})")
    }

    /// Closes the valves and removes every effect.
    fn release(&mut self) {
        for slot in 0..SLOTS {
            self.stop(slot);
        }
        self.jets = Jets::default();
        self.prev_basis = None;
    }

    fn clock_step(&mut self, dt: f64) -> f32 {
        let natives = self.host.natives();
        if natives.exists(GET_GAME_TIMER) {
            // SAFETY: GET_GAME_TIMER takes no arguments and returns one cell.
            if let Some(out) = unsafe { natives.call::<1>(GET_GAME_TIMER, &[]) } {
                let now = out[0] as u32 as i32;
                let previous = self.last_timer.replace(now);
                if let Some(previous) = previous {
                    let elapsed = i64::from(now) - i64::from(previous);
                    if !(0..=250).contains(&elapsed) {
                        return 0.0;
                    }
                    return (elapsed as f32 / 1000.0).min(MAX_TICK_DT);
                }
            }
        }
        (dt as f32).clamp(0.0, MAX_TICK_DT)
    }

    fn driver_vehicle(&self) -> Option<Handle> {
        let natives = self.host.natives();
        // SAFETY: player index 0 in, a two-cell entity handle out.
        let ped = unsafe { natives.call::<2>(GET_PLAYER_PED, &[0]) }?;
        if !valid(ped) {
            return None;
        }
        // SAFETY: ped handle plus a flag in, a two-cell vehicle handle out.
        let car =
            unsafe { natives.call::<2>(GET_VEHICLE_PED_IS_USING, &[ped[0], ped[1], 0]) }?;
        if !valid(car) || !self.exists(car) {
            return None;
        }
        // SAFETY: vehicle handle plus seat -1 (driver) in, a two-cell ped handle out.
        let seat = u64::from((-1i32) as u32);
        let driver =
            unsafe { natives.call::<2>(GET_PED_IN_VEHICLE_SEAT, &[car[0], car[1], seat]) }?;
        (driver == ped).then_some(car)
    }

    fn exists(&self, entity: Handle) -> bool {
        if !valid(entity) {
            return false;
        }
        let natives = self.host.natives();
        !natives.exists(DOES_ENTITY_EXIST)
            // SAFETY: entity handle in, one cell out.
            || unsafe { natives.call::<1>(DOES_ENTITY_EXIST, &[entity[0], entity[1]]) }
                .is_some_and(|out| (out[0] & 0xFF) != 0)
    }

    fn model(&self, car: Handle) -> u64 {
        // SAFETY: entity handle in, one cell out.
        unsafe {
            self.host
                .natives()
                .call::<1>(GET_ENTITY_MODEL, &[car[0], car[1]])
        }
        .map_or(0, |out| out[0])
    }

    fn is_road(&self, car: Handle) -> bool {
        let model = self.model(car);
        if model == 0 || !is_road_model_key(model) {
            return false;
        }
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

    fn measure(&self, car: Handle) -> Footprint {
        let natives = self.host.natives();
        let model = self.model(car);
        if model == 0 || !natives.exists(GET_MODEL_DIMENSIONS) {
            return Footprint::DEFAULT;
        }
        let mut mn = [0.0f32; 8];
        let mut mx = [0.0f32; 8];
        let mn_ptr = mn.as_mut_ptr() as u64;
        let mx_ptr = mx.as_mut_ptr() as u64;
        // SAFETY: both out-pointers address live float buffers for this synchronous call.
        let called = unsafe { natives.call_void(GET_MODEL_DIMENSIONS, &[model, mn_ptr, mx_ptr]) };
        if !called {
            return Footprint::DEFAULT;
        }
        Footprint::from_bounds([mn[0], mn[1], mn[2]], [mx[0], mx[1], mx[2]])
            .unwrap_or(Footprint::DEFAULT)
    }

    fn world_offset(&self, car: Handle, local: [f32; 3]) -> Option<[f32; 3]> {
        let offset = pack_vec3(local[0], local[1], local[2]);
        // SAFETY: entity handle plus a packed vector in, a packed vector out.
        let out = unsafe {
            self.host.natives().call::<2>(
                GET_OFFSET_FROM_ENTITY_IN_WORLD_COORDS,
                &[car[0], car[1], offset[0], offset[1]],
            )
        }?;
        let (x, y, z) = unpack_vec3(out);
        (x.is_finite() && y.is_finite() && z.is_finite()).then_some([x, y, z])
    }

    fn basis(&self, car: Handle) -> Option<Basis> {
        if let (Some(origin), Some(forward), Some(right)) = (
            self.world_offset(car, [0.0, 0.0, 0.0]),
            self.world_offset(car, [0.0, 1.0, 0.0]),
            self.world_offset(car, [1.0, 0.0, 0.0]),
        ) {
            if let Some(basis) = basis_from_forward_right(
                std::array::from_fn(|i| forward[i] - origin[i]),
                std::array::from_fn(|i| right[i] - origin[i]),
            ) {
                return Some(basis);
            }
        }
        let natives = self.host.natives();
        if !natives.exists(GET_ENTITY_FORWARD_VECTOR) {
            return None;
        }
        // SAFETY: entity handle in, a packed forward vector out.
        let out =
            unsafe { natives.call::<2>(GET_ENTITY_FORWARD_VECTOR, &[car[0], car[1]]) }?;
        let (fx, fy, fz) = unpack_vec3(out);
        if !(fx.is_finite() && fy.is_finite() && fz.is_finite()) {
            return None;
        }
        basis_from_forward_right([fx, fy, fz], [fy, -fx, 0.0])
    }

    fn control(&self, control: u32) -> f32 {
        let natives = self.host.natives();
        if !natives.exists(GET_CONTROL_UNBOUND_NORMAL) {
            return 0.0;
        }
        // SAFETY: pad index and control hash in, one float cell out.
        unsafe {
            natives.call::<1>(
                GET_CONTROL_UNBOUND_NORMAL,
                &[0, u64::from(control)],
            )
        }
        .map(|out| f32::from_bits(out[0] as u32))
        .filter(|v| v.is_finite())
        .unwrap_or(0.0)
    }

    fn driver_input(&self) -> DriverInput {
        DriverInput {
            climb: (self.control(INPUT_ACCELERATE).clamp(0.0, 1.0)
                - self.control(INPUT_BRAKE).clamp(0.0, 1.0))
            .clamp(-1.0, 1.0),
            steer: self.control(INPUT_STEER).clamp(-1.0, 1.0),
        }
    }

    fn airborne(&self, car: Handle) -> bool {
        let natives = self.host.natives();
        natives.exists(IS_ENTITY_IN_AIR)
            // SAFETY: entity handle in, one cell out.
            && unsafe { natives.call::<1>(IS_ENTITY_IN_AIR, &[car[0], car[1]]) }
                .is_some_and(|out| (out[0] & 0xFF) != 0)
    }

    fn velocity(&self, car: Handle) -> [f32; 3] {
        let natives = self.host.natives();
        if !natives.exists(GET_ENTITY_SPEED_VECTOR) {
            return [0.0; 3];
        }
        // SAFETY: entity handle and a relative flag in, a packed vector out.
        unsafe {
            natives.call::<2>(GET_ENTITY_SPEED_VECTOR, &[car[0], car[1], 0])
        }
        .map_or([0.0; 3], |out| {
            let (x, y, z) = unpack_vec3(out);
            if x.is_finite() && y.is_finite() && z.is_finite() {
                [x, y, z]
            } else {
                [0.0; 3]
            }
        })
    }

    fn push_center(&self, car: Handle, impulse: [f32; 3]) {
        if impulse.iter().any(|v| !v.is_finite()) {
            return;
        }
        if impulse.iter().all(|&v| v == 0.0) {
            return;
        }
        let natives = self.host.natives();
        if !natives.exists(APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS) {
            return;
        }
        let vector = pack_vec3(impulse[0], impulse[1], impulse[2]);
        // SAFETY: verified nine-cell center-of-mass force layout.
        unsafe {
            natives.call_void(
                APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS,
                &[car[0], car[1], 1, vector[0], vector[1], 0, 0, 1, 0],
            );
        }
    }

    fn push_at(&self, car: Handle, force: [f32; 3], offset: [f32; 3]) {
        if force.iter().any(|v| !v.is_finite()) || offset.iter().any(|v| !v.is_finite()) {
            return;
        }
        let natives = self.host.natives();
        if !natives.exists(APPLY_FORCE_TO_ENTITY) {
            return;
        }
        let force = pack_vec3(force[0], force[1], force[2]);
        let offset = pack_vec3(offset[0], offset[1], offset[2]);
        // SAFETY: verified thirteen-cell offset-force layout.
        unsafe {
            natives.call_void(
                APPLY_FORCE_TO_ENTITY,
                &[
                    car[0], car[1], 1, force[0], force[1], offset[0], offset[1], 0, 0, 1, 1, 0, 1,
                ],
            );
        }
    }

    fn asset_ready(&self) -> bool {
        let natives = self.host.natives();
        if !natives.exists(HAS_NAMED_PTFX_ASSET_LOADED) {
            return false;
        }
        // SAFETY: one asset hash in, one cell out.
        let loaded = unsafe {
            natives.call::<1>(HAS_NAMED_PTFX_ASSET_LOADED, &[u64::from(ASSET)])
        }
        .is_some_and(|out| (out[0] & 0xFF) != 0);
        if !loaded && natives.exists(REQUEST_NAMED_PTFX_ASSET) {
            // SAFETY: one asset hash in.
            unsafe { natives.call_void(REQUEST_NAMED_PTFX_ASSET, &[u64::from(ASSET)]) };
        }
        loaded
    }

    fn effects(&mut self, car: Handle, steer: f32, airborne: bool) {
        let yawing = self.mode == Mode::Rocket && airborne && self.tank.level > 0.0;
        let jets = self.jets;
        let flames = self.style == Style::Boost;
        for (i, nozzle) in jet::nozzles(&self.footprint).iter().enumerate() {
            let firing = jet::bank_firing(nozzle.bank, jets, steer, yawing);
            let side = matches!(nozzle.bank, Bank::NoseLeft | Bank::NoseRight);
            self.drive(i, firing, car, AIR_FX, nozzle.pos, nozzle.rot, 0.7);
            if i < FLAMES && !side {
                self.drive(
                    NOZZLES + i,
                    firing && flames,
                    car,
                    FLAME_FX,
                    nozzle.pos,
                    nozzle.rot,
                    0.8,
                );
            }
        }
        let dust = !airborne && (jets.lift > 1.0 || jets.rear > 1.0);
        let under = [0.0, 0.0, -self.footprint.bottom];
        self.drive(DUST_SLOT, dust, car, DUST_FX, under, [0.0; 3], 1.0);
    }

    /// Starts or stops one looped emitter so it matches `on`.
    #[allow(clippy::too_many_arguments)]
    fn drive(
        &mut self,
        slot: usize,
        on: bool,
        car: Handle,
        effect: u32,
        pos: [f32; 3],
        rot: [f32; 3],
        scale: f32,
    ) {
        if !on {
            self.stop(slot);
            return;
        }
        let natives = self.host.natives();
        if !natives.exists(START_PTFX_LOOPED_ON_ENTITY)
            || !natives.exists(USE_PARTICLE_FX_ASSET)
            || !self.asset_ready()
        {
            return;
        }
        let handle = self.fx[slot];
        if handle > 0
            && (!natives.exists(DOES_PARTICLE_FX_LOOPED_EXIST)
                // SAFETY: one particle handle in, one cell out.
                || unsafe {
                    natives.call::<1>(
                        DOES_PARTICLE_FX_LOOPED_EXIST,
                        &[u64::from(handle as u32)],
                    )
                }
                .is_some_and(|out| (out[0] & 0xFF) != 0))
        {
            return;
        }
        // SAFETY: one asset hash in.
        unsafe { natives.call_void(USE_PARTICLE_FX_ASSET, &[u64::from(ASSET)]) };
        let p = pack_vec3(pos[0], pos[1], pos[2]);
        let r = pack_vec3(rot[0], rot[1], rot[2]);
        // SAFETY: verified thirteen-cell looped entity PTFX layout.
        let started = unsafe {
            natives.call::<1>(
                START_PTFX_LOOPED_ON_ENTITY,
                &[
                    u64::from(effect),
                    car[0],
                    car[1],
                    p[0],
                    p[1],
                    r[0],
                    r[1],
                    u64::from(scale.to_bits()),
                    0,
                    0,
                    0,
                    0,
                    0,
                ],
            )
        };
        let handle = started.map_or(0, |out| out[0] as u32 as i32);
        self.fx[slot] = if handle > 0 { handle } else { 0 };
        if self.fx[slot] <= 0 && !self.fx_warned {
            self.fx_warned = true;
            self.host.log(
                LogLevel::Info,
                &format!("Xenon: thruster effect {effect:#010X} did not start"),
            );
        }
    }

    fn stop(&mut self, slot: usize) {
        let handle = std::mem::take(&mut self.fx[slot]);
        if handle <= 0 {
            return;
        }
        let natives = self.host.natives();
        for hash in [STOP_PARTICLE_FX_LOOPED, REMOVE_PARTICLE_FX] {
            if natives.exists(hash) {
                // SAFETY: particle handle and a flag.
                unsafe { natives.call_void(hash, &[u64::from(handle as u32), 0]) };
            }
        }
    }
}

fn valid(h: Handle) -> bool {
    h[0] != 0 || h[1] != 0
}
