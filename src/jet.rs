//! Pure cold-gas thruster model: tank, valve lag, per-mode forces and nozzle layout.
//! No host calls, so it is unit-testable.

use crate::game::Footprint;
use crate::thrusters::{Basis, DriverInput, ForcePair, Vec3, compute_thrust};

pub const GRAVITY: f32 = 9.81;
/// Rear jets alone: 0-60 mph in about 1.1 s, quicker with the tyres helping.
pub const THRUST_ACCEL: f32 = 25.0;
/// Fan suction while planted in Thrust mode. Electric, so it uses no gas.
pub const SUCTION_ACCEL: f32 = 4.9;
pub const LIFT_MAX: f32 = 20.0;
pub const ROCKET_FORWARD_ACCEL: f32 = 12.0;
const CLIMB_SPEED: f32 = 5.0;
const DESCEND_SPEED: f32 = -2.0;
const CLIMB_GAIN: f32 = 3.0;
/// Valve opening lag.
const SPOOL_SECS: f32 = 0.1;
/// Seconds of gas at full flow.
pub const TANK_SECS: f32 = 5.0;
/// Gameplay compromise: a real compressor would take far longer.
pub const RECHARGE_SECS: f32 = 30.0;
/// Below this level the regulator can no longer hold full pressure.
const LOW_PRESSURE: f32 = 0.2;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Thrust,
    Rocket,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    Air,
    Boost,
}

#[derive(Clone, Copy, Debug)]
pub struct Tank {
    pub level: f32,
}

impl Tank {
    pub const FULL: Self = Self { level: 1.0 };

    pub fn pressure_scale(self) -> f32 {
        if self.level <= 0.0 {
            0.0
        } else if self.level >= LOW_PRESSURE {
            1.0
        } else {
            0.5 + 0.5 * self.level / LOW_PRESSURE
        }
    }

    pub fn drain(&mut self, flow: f32, dt: f32) {
        self.level = (self.level - flow * dt / TANK_SECS).max(0.0);
    }

    pub fn recharge(&mut self, dt: f32) {
        self.level = (self.level + dt / RECHARGE_SECS).min(1.0);
    }
}

/// Spooled jet output as vehicle acceleration (m/s^2).
#[derive(Clone, Copy, Debug, Default)]
pub struct Jets {
    pub lift: f32,
    pub rear: f32,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Output {
    /// World velocity change for this step, applied at the center of mass.
    pub impulse: Vec3,
    /// Attitude couples, Rocket mode in the air only.
    pub couples: [ForcePair; 2],
}

/// Fixed nozzle force means heavier vehicles accelerate less. Mass is estimated
/// from the footprint area because no mass reading is available.
pub fn mass_scale(footprint: &Footprint) -> f32 {
    let area = 4.0 * footprint.half_len * footprint.half_wid;
    (10.0 / area.max(0.1)).clamp(0.3, 1.5)
}

#[allow(clippy::too_many_arguments)]
pub fn step(
    mode: Mode,
    jets: &mut Jets,
    tank: &mut Tank,
    input: DriverInput,
    basis: Basis,
    prev: Option<Basis>,
    dt: f32,
    velocity: Vec3,
    airborne: bool,
    mass: f32,
) -> Output {
    let mut out = Output::default();
    if dt <= 0.0 {
        return out;
    }
    let braking = input.climb < -0.1;
    let (mut lift, mut rear) = match mode {
        Mode::Thrust => (0.0, if braking { 0.0 } else { THRUST_ACCEL * mass }),
        Mode::Rocket => {
            let target = if braking { DESCEND_SPEED } else { CLIMB_SPEED };
            let wanted = GRAVITY + CLIMB_GAIN * (target - velocity[2]);
            // Jets are fixed to the body: they only push along the car's up axis.
            let lift = if basis.up[2] < 0.3 {
                0.0
            } else {
                (wanted / basis.up[2].max(0.5)).clamp(0.0, LIFT_MAX * mass.min(1.0))
            };
            let forward = if input.climb > 0.1 {
                ROCKET_FORWARD_ACCEL * mass
            } else {
                0.0
            };
            (lift, forward)
        }
    };
    let pressure = tank.pressure_scale();
    lift *= pressure;
    rear *= pressure;

    let alpha = dt / (SPOOL_SECS + dt);
    jets.lift += (lift - jets.lift) * alpha;
    jets.rear += (rear - jets.rear) * alpha;
    if pressure <= 0.0 {
        *jets = Jets::default();
    }

    // Gas flow follows nozzle force, not the acceleration a given car gets from it.
    let reference = match mode {
        Mode::Thrust => THRUST_ACCEL,
        Mode::Rocket => LIFT_MAX,
    };
    tank.drain((jets.lift + jets.rear) / mass / reference, dt);

    let suction = if mode == Mode::Thrust && !airborne {
        SUCTION_ACCEL
    } else {
        0.0
    };
    out.impulse = std::array::from_fn(|i| {
        (basis.up[i] * (jets.lift - suction) + basis.forward[i] * jets.rear) * dt
    });

    if mode == Mode::Rocket && airborne && tank.level > 0.0 {
        let level = DriverInput {
            climb: 0.0,
            steer: input.steer,
        };
        out.couples = compute_thrust(level, basis, prev, dt, [0.0; 3], true).couples;
    }
    out
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bank {
    Rear,
    Down,
    NoseLeft,
    NoseRight,
}

/// A nozzle in entity space: +x right, +y forward, +z up. `rot` aims the effect
/// (which points up by default) along the exhaust direction.
#[derive(Clone, Copy, Debug)]
pub struct Nozzle {
    pub bank: Bank,
    pub pos: Vec3,
    pub rot: Vec3,
}

pub const NOZZLES: usize = 10;

/// Order: four rear, four down, nose left, nose right. All sit just outside the body.
pub fn nozzles(fp: &Footprint) -> [Nozzle; NOZZLES] {
    let rear = |x: f32| Nozzle {
        bank: Bank::Rear,
        pos: [x * fp.half_wid, -(fp.half_len + 0.2), -fp.bottom * 0.45],
        rot: [90.0, 0.0, 0.0],
    };
    let down = |x: f32, y: f32| Nozzle {
        bank: Bank::Down,
        pos: [x * (fp.half_wid + 0.15), y * fp.half_len, -fp.bottom * 0.7],
        rot: [180.0, 0.0, 0.0],
    };
    let nose = |bank: Bank, x: f32, yaw: f32| Nozzle {
        bank,
        pos: [x * (fp.half_wid + 0.15), fp.half_len * 0.9, -fp.bottom * 0.4],
        rot: [0.0, yaw, 0.0],
    };
    [
        rear(-0.45),
        rear(-0.15),
        rear(0.15),
        rear(0.45),
        down(-1.0, -0.6),
        down(1.0, -0.6),
        down(-1.0, 0.6),
        down(1.0, 0.6),
        nose(Bank::NoseLeft, -1.0, -90.0),
        nose(Bank::NoseRight, 1.0, 90.0),
    ]
}

/// A nose jet exhausting left pushes the nose right, and the reverse.
pub fn bank_firing(bank: Bank, jets: Jets, steer: f32, yawing: bool) -> bool {
    match bank {
        Bank::Rear => jets.rear > 1.0,
        Bank::Down => jets.lift > 1.0,
        Bank::NoseLeft => yawing && steer > 0.15,
        Bank::NoseRight => yawing && steer < -0.15,
    }
}

pub const fn joaat(name: &str) -> u32 {
    let bytes = name.as_bytes();
    let mut hash = 0u32;
    let mut i = 0;
    while i < bytes.len() {
        hash = hash.wrapping_add(bytes[i].to_ascii_lowercase() as u32);
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
        i += 1;
    }
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash.wrapping_add(hash << 15)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::thrusters::basis_from_forward_right;

    fn level() -> Basis {
        basis_from_forward_right([0.0, 1.0, 0.0], [1.0, 0.0, 0.0]).expect("level basis")
    }

    fn run(mode: Mode, climb: f32, mass: f32, steps: usize) -> (Jets, Tank, Output) {
        let mut jets = Jets::default();
        let mut tank = Tank::FULL;
        let mut out = Output::default();
        let input = DriverInput { climb, steer: 0.0 };
        for _ in 0..steps {
            out = step(
                mode, &mut jets, &mut tank, input, level(), None, 0.05, [0.0; 3], false, mass,
            );
        }
        (jets, tank, out)
    }

    #[test]
    fn thrust_mode_pushes_forward_and_presses_down() {
        let (jets, _, out) = run(Mode::Thrust, 0.0, 1.0, 20);
        assert!((jets.rear - THRUST_ACCEL).abs() < 0.1);
        assert!(out.impulse[1] > 0.0 && out.impulse[2] < 0.0);
    }

    #[test]
    fn braking_cuts_the_rear_jets_and_saves_gas() {
        let (jets, tank, _) = run(Mode::Thrust, -1.0, 1.0, 20);
        assert_eq!(jets.rear, 0.0);
        assert_eq!(tank.level, 1.0);
    }

    #[test]
    fn tank_runs_dry() {
        let (jets, tank, _) = run(Mode::Thrust, 0.0, 1.0, 200);
        assert_eq!(tank.level, 0.0);
        assert_eq!(jets.rear, 0.0);
    }

    #[test]
    fn rocket_lifts_a_car_but_not_a_truck() {
        let (car, _, _) = run(Mode::Rocket, 0.0, 1.0, 20);
        let (truck, _, _) = run(Mode::Rocket, 0.0, 0.48, 20);
        assert!(car.lift > GRAVITY);
        assert!(truck.lift < GRAVITY);
    }

    #[test]
    fn effect_hashes_match_known_values() {
        assert_eq!(joaat("core"), 0xC27BFEA1);
        assert_eq!(joaat("ent_amb_fire_torch"), 0x64C8155A);
    }
}
