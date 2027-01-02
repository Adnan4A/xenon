//! Host side of the thrusters: arming, forces, particle effects and HUD state.
//! Native hashes and argument layouts match the ones already used in `game.rs`.

use pengvin_mod::{Host, LogLevel};

use crate::catalog::is_road_model_key;
use crate::game::{Footprint, pack_vec3, unpack_vec3};
use crate::jet::{self, Bank, Jets, Mode, NOZZLES, Style, Tank, joaat};
use crate::thrusters::{
    Basis, DriverInput, MAX_TICK_DT, basis_from_forward_right, opposite_pair,
};

const PLAYER_PED_ID: u64 = 0x01B83FEBEBB4CFD6;
const DOES_ENTITY_EXIST: u64 = 0x4D2C8637A6D47BF1;
const GET_ENTITY_MODEL: u64 = 0x93D01A2E60D12B74;
const GET_VEHICLE_PED_IS_IN: u64 = 0x9E45F9F75D6F1C99;
const GET_PED_IN_VEHICLE_SEAT: u64 = 0xF68A1DA6FCD70A89;
const GET_MODEL_DIMENSIONS: u64 = 0x9C3AAE3C60CC3F8E;
const GET_OFFSET_FROM_ENTITY: u64 = 0x11C23699B4F60826;
const GET_ENTITY_SPEED_VECTOR: u64 = 0x3D0AA47555F1EF47;
const IS_ENTITY_IN_AIR: u64 = 0x24B70869C5D42D4B;
const NETWORK_HAS_CONTROL: u64 = 0xEB63F26D07A6DF17;
const NETWORK_REQUEST_CONTROL: u64 = 0xD81606B9D175DFBE;
const APPLY_FORCE: u64 = 0xF01BDF6E8BFF80DC;
const APPLY_FORCE_COM: u64 = 0x5CDB5F7CDE47EBF7;
const GET_GAME_TIMER: u64 = 0x6EB4D01B9C0AFDF6;
const GET_CONTROL_NORMAL: u64 = 0xB30E0D4CCCA58EB9;
const CONTROL_STEER: u64 = 59;
const CONTROL_ACCELERATE: u64 = 71;
const CONTROL_BRAKE: u64 = 72;
const HAS_PTFX_LOADED: u64 = 0xC74A3F21C4A60F7A;
const REQUEST_PTFX: u64 = 0xFFA7BEAD6DA8B1EF;
const USE_PTFX: u64 = 0x2CF9C27BEE58EBA7;
const START_PTFX: u64 = 0xDFA4ED4CA4A0BD7B;
const STOP_PTFX: u64 = 0x2EA7FCBE9BA87EC2;
const REMOVE_PTFX: u64 = 0x86CB37D69FF2D9D8;
const PTFX_EXISTS: u64 = 0xC8BFBD1B9A7C664E;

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
    vehicle: i32,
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
            vehicle: 0,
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
            PLAYER_PED_ID,
            GET_VEHICLE_PED_IS_IN,
            GET_PED_IN_VEHICLE_SEAT,
            GET_ENTITY_MODEL,
            GET_OFFSET_FROM_ENTITY,
            APPLY_FORCE,
            APPLY_FORCE_COM,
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
        if step <= 0.0 || !self.have_control(car) {
            return None;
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
            if pair.impulse == 0.0 {
                continue;
            }
            for (force, offset) in opposite_pair(pair, basis) {
                self.push_at(car, force, offset);
            }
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
        self.vehicle = 0;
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

    fn driver_vehicle(&self) -> Option<i32> {
        let natives = self.host.natives();
        // SAFETY: natives take the listed script cells and return one cell.
        let ped = unsafe { natives.call::<1>(PLAYER_PED_ID, &[]) }?[0] as u32 as i32;
        if ped <= 0 {
            return None;
        }
        // SAFETY: as above.
        let car = unsafe { natives.call::<1>(GET_VEHICLE_PED_IS_IN, &[ped as u64, 0]) }?[0] as u32
            as i32;
        if car <= 0 || !self.exists(car) {
            return None;
        }
        // SAFETY: as above; seat -1 is the driver.
        let driver =
            unsafe { natives.call::<1>(GET_PED_IN_VEHICLE_SEAT, &[car as u64, -1_i64 as u64]) }?
                [0] as u32 as i32;
        (driver == ped).then_some(car)
    }

    fn exists(&self, entity: i32) -> bool {
        let natives = self.host.natives();
        !natives.exists(DOES_ENTITY_EXIST)
            // SAFETY: one entity handle in, one cell out.
            || unsafe { natives.call::<1>(DOES_ENTITY_EXIST, &[entity as u64]) }
                .is_some_and(|out| out[0] != 0)
    }

    fn model(&self, car: i32) -> u64 {
        // SAFETY: one entity handle in, one cell out.
        unsafe { self.host.natives().call::<1>(GET_ENTITY_MODEL, &[car as u64]) }
            .map_or(0, |out| out[0])
    }

    fn is_road(&self, car: i32) -> bool {
        let model = self.model(car);
        model != 0 && is_road_model_key(model)
    }

    fn measure(&self, car: i32) -> Footprint {
        let natives = self.host.natives();
        let model = self.model(car);
        if model == 0 || !natives.exists(GET_MODEL_DIMENSIONS) {
            return Footprint::DEFAULT;
        }
        let mut out = [0u64; 4];
        let base = out.as_mut_ptr() as u64;
        // SAFETY: both out-pointers address two live cells for this synchronous call.
        if unsafe { !natives.call_void(GET_MODEL_DIMENSIONS, &[model, base, base + 16]) } {
            return Footprint::DEFAULT;
        }
        Footprint::from_bounds(unpack_vec3(out[0], out[1]), unpack_vec3(out[2], out[3]))
    }

    fn have_control(&self, car: i32) -> bool {
        let natives = self.host.natives();
        if !natives.exists(NETWORK_HAS_CONTROL) {
            return true;
        }
        // SAFETY: one entity handle in, one cell out.
        let owned = unsafe { natives.call::<1>(NETWORK_HAS_CONTROL, &[car as u64]) }
            .is_some_and(|out| out[0] != 0);
        if !owned && natives.exists(NETWORK_REQUEST_CONTROL) {
            // SAFETY: one entity handle in.
            let _ = unsafe { natives.invoke(NETWORK_REQUEST_CONTROL, &[car as u64]) };
        }
        owned
    }

    fn world_offset(&self, car: i32, local: [f32; 3]) -> Option<[f32; 3]> {
        let offset = pack_vec3(local[0], local[1], local[2]);
        // SAFETY: entity plus a packed vector in, a vector out.
        let out = unsafe {
            self.host
                .natives()
                .call::<2>(GET_OFFSET_FROM_ENTITY, &[car as u64, offset[0], offset[1]])
        }?;
        let (x, y, z) = unpack_vec3(out[0], out[1]);
        (x.is_finite() && y.is_finite() && z.is_finite()).then_some([x, y, z])
    }

    fn basis(&self, car: i32) -> Option<Basis> {
        let origin = self.world_offset(car, [0.0, 0.0, 0.0])?;
        let forward = self.world_offset(car, [0.0, 1.0, 0.0])?;
        let right = self.world_offset(car, [1.0, 0.0, 0.0])?;
        basis_from_forward_right(
            std::array::from_fn(|i| forward[i] - origin[i]),
            std::array::from_fn(|i| right[i] - origin[i]),
        )
    }

    fn control(&self, control: u64) -> f32 {
        let natives = self.host.natives();
        if !natives.exists(GET_CONTROL_NORMAL) {
            return 0.0;
        }
        // SAFETY: pad index and control index in, one float cell out.
        unsafe { natives.call::<1>(GET_CONTROL_NORMAL, &[0, control]) }
            .map_or(0.0, |out| f32::from_bits(out[0] as u32))
    }

    fn driver_input(&self) -> DriverInput {
        DriverInput {
            climb: (self.control(CONTROL_ACCELERATE).clamp(0.0, 1.0)
                - self.control(CONTROL_BRAKE).clamp(0.0, 1.0))
            .clamp(-1.0, 1.0),
            steer: self.control(CONTROL_STEER).clamp(-1.0, 1.0),
        }
    }

    fn airborne(&self, car: i32) -> bool {
        let natives = self.host.natives();
        natives.exists(IS_ENTITY_IN_AIR)
            // SAFETY: one entity handle in, one cell out.
            && unsafe { natives.call::<1>(IS_ENTITY_IN_AIR, &[car as u64]) }
                .is_some_and(|out| out[0] != 0)
    }

    fn velocity(&self, car: i32) -> [f32; 3] {
        let natives = self.host.natives();
        if !natives.exists(GET_ENTITY_SPEED_VECTOR) {
            return [0.0; 3];
        }
        // SAFETY: entity and a relative flag in, a vector out.
        unsafe { natives.call::<2>(GET_ENTITY_SPEED_VECTOR, &[car as u64, 0]) }.map_or(
            [0.0; 3],
            |out| {
                let (x, y, z) = unpack_vec3(out[0], out[1]);
                [x, y, z]
            },
        )
    }

    fn push_center(&self, car: i32, impulse: [f32; 3]) {
        if impulse.iter().any(|v| !v.is_finite()) {
            return;
        }
        let vector = pack_vec3(impulse[0], impulse[1], impulse[2]);
        let center = pack_vec3(0.0, 0.0, 0.0);
        // SAFETY: same ten-cell layout as the existing center-of-mass call.
        let _ = unsafe {
            self.host.natives().invoke(
                APPLY_FORCE_COM,
                &[
                    car as u64, 1, vector[0], vector[1], center[0], center[1], 0, 0, 1, 0,
                ],
            )
        };
    }

    fn push_at(&self, car: i32, force: [f32; 3], offset: [f32; 3]) {
        let force = pack_vec3(force[0], force[1], force[2]);
        let offset = pack_vec3(offset[0], offset[1], offset[2]);
        // SAFETY: same thirteen-cell layout as the existing offset-force call.
        let _ = unsafe {
            self.host.natives().invoke(
                APPLY_FORCE,
                &[
                    car as u64, 1, force[0], force[1], offset[0], offset[1], 0, 0, 1, 1, 0, 1,
                ],
            )
        };
    }

    fn asset_ready(&self) -> bool {
        let natives = self.host.natives();
        if !natives.exists(HAS_PTFX_LOADED) {
            return false;
        }
        // SAFETY: one asset hash in, one cell out.
        let loaded = unsafe { natives.call::<1>(HAS_PTFX_LOADED, &[u64::from(ASSET)]) }
            .is_some_and(|out| out[0] != 0);
        if !loaded && natives.exists(REQUEST_PTFX) {
            // SAFETY: one asset hash in.
            unsafe { natives.call_void(REQUEST_PTFX, &[u64::from(ASSET)]) };
        }
        loaded
    }

    fn effects(&mut self, car: i32, steer: f32, airborne: bool) {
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
        car: i32,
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
        if !natives.exists(START_PTFX) || !self.asset_ready() {
            return;
        }
        let handle = self.fx[slot];
        if handle > 0
            && (!natives.exists(PTFX_EXISTS)
                // SAFETY: one particle handle in, one cell out.
                || unsafe { natives.call::<1>(PTFX_EXISTS, &[handle as u64]) }
                    .is_some_and(|out| out[0] != 0))
        {
            return;
        }
        if natives.exists(USE_PTFX) {
            // SAFETY: one asset hash in.
            unsafe { natives.call_void(USE_PTFX, &[u64::from(ASSET)]) };
        }
        let p = pack_vec3(pos[0], pos[1], pos[2]);
        let r = pack_vec3(rot[0], rot[1], rot[2]);
        // SAFETY: effect, entity, two vectors, scale, four flags and one int.
        let started = unsafe {
            natives.call::<1>(
                START_PTFX,
                &[
                    u64::from(effect),
                    car as u64,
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
        self.fx[slot] = started.map_or(0, |out| out[0] as u32 as i32);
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
        for hash in [STOP_PTFX, REMOVE_PTFX] {
            if natives.exists(hash) {
                // SAFETY: particle handle and a flag.
                unsafe { natives.call_void(hash, &[handle as u64, 0]) };
            }
        }
    }
}
