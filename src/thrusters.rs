//! Pure flight/thruster force model (no host dependencies, unit-tested).
//!
//! Everything here is turned into real impulses by `game.rs` through the
//! title's `APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS` and
//! `APPLY_FORCE_TO_ENTITY` natives: gravity stays on, position/rotation are
//! never written, and releasing fire simply stops the forces so the car falls
//! and lands under the game's own physics.
//!
//! Axes: world is X east, Y north, Z up (right-handed). Vehicle local axes are
//! right (+X), forward (+Y), up (+Z), so `right × forward = up`.

pub type Vec3 = [f32; 3];

/// Kerosene caps physics steps at 0.1 s so a hitch cannot apply a huge kick.
pub const MAX_TICK_DT: f32 = 0.1;

/// Upward lift acceleration with no throttle input. Well above 1 g, with
/// enough margin that the car unloads its springs and leaves the ground
/// instead of sitting on its suspension while the thrusters run.
pub const LIFT_ACCEL: f32 = 30.0;
/// Throttle/brake shift the lifters: W adds lift, S cuts it (below 1 g, so
/// S descends while the thrusters are still firing).
pub const LIFT_AUTHORITY: f32 = 24.0;

/// Above `CLIMB_SOFT_SPEED` along the car's local up axis the lifters taper,
/// reaching zero at `CLIMB_HARD_SPEED` so the car cannot climb forever.
pub const CLIMB_SOFT_SPEED: f32 = 2.0;
pub const CLIMB_HARD_SPEED: f32 = 12.0;

/// Rear rocket thrust along the car's nose, driven only by W (throttle) and
/// tapered to zero near max speed. Firing with no throttle input never adds
/// forward thrust, so the fire button alone only lifts.
pub const FORWARD_ACCEL: f32 = 22.0;
pub const SPEED_SOFT_CAP: f32 = 50.0;
pub const SPEED_HARD_CAP: f32 = 64.0;

/// Throttle/brake command the pitch force couple (W noses up / climbs, S
/// noses down / descends); steer commands yaw rate. Roll self-levels.
pub const MAX_PITCH_RAD: f32 = 12.0 * core::f32::consts::PI / 180.0;
pub const MAX_YAW_RATE: f32 = 1.1;
pub const MAX_ANGULAR_RATE: f32 = 12.0;

pub const KP_PITCH: f32 = 5.0;
pub const KD_PITCH: f32 = 3.2;
pub const KP_ROLL: f32 = 3.2;
pub const KD_ROLL: f32 = 2.6;
pub const KP_YAW: f32 = 3.0;

/// Typical car radius of gyration squared (m²), converting a desired angular
/// acceleration into the torque impulse per unit mass the couples apply.
pub const INERTIA_RADIUS_SQ: f32 = 2.1;
/// Half-width / half-length-style levers for the two force couples (metres).
/// Force magnitudes divide by these, so the couple's torque is independent of
/// the chosen lever; only the local offsets change.
pub const SIDE_LEVER: f32 = 1.0;
pub const PITCH_LEVER: f32 = 2.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Basis {
    pub right: Vec3,
    pub forward: Vec3,
    pub up: Vec3,
}

impl Default for Basis {
    fn default() -> Self {
        Self {
            right: [1.0, 0.0, 0.0],
            forward: [0.0, 1.0, 0.0],
            up: [0.0, 0.0, 1.0],
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DriverInput {
    /// `throttle - brake` in `-1..=1`: W (positive) lights the rear rockets,
    /// adds lift and noses up; S (negative) cuts lift, noses down and descends.
    pub climb: f32,
    /// `INPUT_VEH_MOVE_LR` in `-1..=1`: positive steers right.
    pub steer: f32,
}

impl DriverInput {
    pub fn from_axes(steer: f32, throttle: f32, brake: f32) -> Self {
        let clean = |v: f32| if v.is_finite() { v } else { 0.0 };
        let steer = clean(steer).clamp(-1.0, 1.0);
        let throttle = clean(throttle).clamp(0.0, 1.0);
        let brake = clean(brake).clamp(0.0, 1.0);
        Self {
            climb: (throttle - brake).clamp(-1.0, 1.0),
            steer,
        }
    }

    fn sanitized(self) -> Self {
        Self::from_axes(self.steer, self.climb.max(0.0), (-self.climb).max(0.0))
    }
}

/// A force pair applies `+force` at `+offset` and `-force` at `-offset` in
/// world space; the couple produces torque `2 * offset × force` and no net
/// linear impulse.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ForcePair {
    pub offset: Vec3,
    pub force: Vec3,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ThrustOutput {
    /// World-space Δv impulse for `APPLY_FORCE_TO_ENTITY_CENTER_OF_MASS`.
    pub com_impulse: Vec3,
    /// Two torque couples: side (roll + yaw) and fore/aft (pitch).
    pub couples: [ForcePair; 2],
}

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub fn len(v: Vec3) -> f32 {
    dot(v, v).sqrt()
}

fn finite3(v: Vec3) -> bool {
    v[0].is_finite() && v[1].is_finite() && v[2].is_finite()
}

fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(v: Vec3, k: f32) -> Vec3 {
    [v[0] * k, v[1] * k, v[2] * k]
}

fn neg(v: Vec3) -> Vec3 {
    scale(v, -1.0)
}

fn normalize(v: Vec3) -> Option<Vec3> {
    if !finite3(v) {
        return None;
    }
    let l = len(v);
    (l > 1e-5 && l.is_finite()).then(|| scale(v, 1.0 / l))
}

/// Builds an orthonormal vehicle basis from the game's forward vector and a
/// local +X (right) offset hint. Falls back to `forward × world_up` when the
/// hint is missing or parallel, so a level car always gets the right axes.
pub fn basis_from_forward_right(forward_hint: Vec3, right_hint: Vec3) -> Option<Basis> {
    let forward = normalize(forward_hint)?;
    let right_flat = if finite3(right_hint) {
        sub(right_hint, scale(forward, dot(right_hint, forward)))
    } else {
        [0.0; 3]
    };
    let right = normalize(right_flat)
        .or_else(|| normalize(cross(forward, [0.0, 0.0, 1.0])))
        .or_else(|| {
            let axis = if forward[0].abs() < 0.9 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            normalize(cross(forward, axis))
        })?;
    let up = normalize(cross(right, forward))?;
    Some(Basis { right, forward, up })
}

/// World angular velocity from the previous and current orthonormal basis.
/// The rotation log is recovered from the axis-angle pair:
/// `Σ (prev_axis × cur_axis) = 2 sin(θ) n` and
/// `Σ dot(prev_axis, cur_axis) = 1 + 2 cos(θ)`.
pub fn angular_velocity(prev: &Basis, cur: &Basis, dt: f32) -> Vec3 {
    if !(dt.is_finite() && dt > 0.0) {
        return [0.0; 3];
    }
    let sum = add(
        add(
            cross(prev.right, cur.right),
            cross(prev.forward, cur.forward),
        ),
        cross(prev.up, cur.up),
    );
    let cross_len = len(sum);
    if !cross_len.is_finite() || cross_len < 1e-6 {
        return [0.0; 3];
    }
    let trace = dot(prev.right, cur.right)
        + dot(prev.forward, cur.forward)
        + dot(prev.up, cur.up);
    let cos_theta = ((trace - 1.0) * 0.5).clamp(-1.0, 1.0);
    let sin_theta = 0.5 * cross_len;
    let theta = sin_theta.atan2(cos_theta);
    scale(sum, theta / (cross_len * dt))
}

/// Lift multiplier from the car's speed along its own up axis: full thrust at
/// or below `CLIMB_SOFT_SPEED`, zero at or above `CLIMB_HARD_SPEED`.
pub fn vertical_thrust_scale(v_up: f32) -> f32 {
    if !v_up.is_finite() {
        return 1.0;
    }
    ((CLIMB_HARD_SPEED - v_up) / (CLIMB_HARD_SPEED - CLIMB_SOFT_SPEED)).clamp(0.0, 1.0)
}

/// Forward thrust multiplier: full thrust up to `SPEED_SOFT_CAP`, tapering
/// linearly to zero at `SPEED_HARD_CAP`.
pub fn speed_thrust_scale(speed: f32) -> f32 {
    if !speed.is_finite() {
        return 0.0;
    }
    ((SPEED_HARD_CAP - speed) / (SPEED_HARD_CAP - SPEED_SOFT_CAP)).clamp(0.0, 1.0)
}

/// Computes one tick's force output.
///
/// `dt` is clamped to [`MAX_TICK_DT`]; `prev` is the previous tick's basis
/// (used only while airborne to estimate angular velocity and damp the
/// attitude controller).
pub fn compute_thrust(
    input: DriverInput,
    basis: Basis,
    prev: Option<Basis>,
    dt: f32,
    velocity: Vec3,
    airborne: bool,
) -> ThrustOutput {
    if !(dt.is_finite() && dt > 0.0) || !finite3(velocity) {
        return ThrustOutput::default();
    }
    let dt = dt.min(MAX_TICK_DT);
    let input = input.sanitized();
    let speed = len(velocity);
    let up_speed = dot(velocity, basis.up);

    // Underbody thrusters fire along the car's own up axis, not world +Z, so
    // lift stays physically aligned with a pitched or rolled chassis.
    let lift_base = (LIFT_ACCEL + input.climb * LIFT_AUTHORITY).max(0.0);
    let lift_accel = lift_base * vertical_thrust_scale(up_speed);

    // W lights the rear rockets along the nose; S only cuts lift to descend.
    // Firing with no throttle input has no forward component, so the fire
    // button alone lifts without driving the car forward.
    let throttle = input.climb.max(0.0);
    let forward_accel = throttle * FORWARD_ACCEL * speed_thrust_scale(speed);

    let com_impulse = add(
        scale(basis.up, lift_accel * dt),
        scale(basis.forward, forward_accel * dt),
    );

    let mut couples = [ForcePair::default(); 2];
    if airborne {
        let omega = prev
            .map(|p| angular_velocity(&p, &basis, dt))
            .unwrap_or([0.0; 3]);
        let pitch_rate = dot(omega, basis.right).clamp(-MAX_ANGULAR_RATE, MAX_ANGULAR_RATE);
        let roll_rate = dot(omega, basis.forward).clamp(-MAX_ANGULAR_RATE, MAX_ANGULAR_RATE);
        let yaw_rate = dot(omega, basis.up).clamp(-MAX_ANGULAR_RATE, MAX_ANGULAR_RATE);

        // Nose-up pitch is positive about the local right axis.
        let pitch_now = basis.forward[2].clamp(-1.0, 1.0).asin();
        let pitch_target = input.climb * MAX_PITCH_RAD;
        let pitch_accel = KP_PITCH * (pitch_target - pitch_now) - KD_PITCH * pitch_rate;

        // Right-side-down roll makes right.z negative; a negative roll
        // acceleration (about local forward) lifts the right side back up.
        let roll_accel = KP_ROLL * basis.right[2].clamp(-1.0, 1.0).asin()
            - KD_ROLL * roll_rate;

        // Steering right is a clockwise (negative about local up) yaw rate.
        let yaw_target = -input.steer * MAX_YAW_RATE;
        let yaw_accel = KP_YAW * (yaw_target - yaw_rate);

        // Torque impulses per unit mass, then the force-pair magnitudes.
        let t_roll = roll_accel * INERTIA_RADIUS_SQ * dt;
        let t_yaw = yaw_accel * INERTIA_RADIUS_SQ * dt;
        let t_pitch = pitch_accel * INERTIA_RADIUS_SQ * dt;

        // Side pair: +offset = right * SIDE_LEVER.
        // 2 * (d right × f_roll up) = -2 d f_roll forward = t_roll forward.
        // 2 * (d right × f_yaw forward) = +2 d f_yaw up = t_yaw up.
        let f_roll = -t_roll / (2.0 * SIDE_LEVER);
        let f_yaw = t_yaw / (2.0 * SIDE_LEVER);
        couples[0] = ForcePair {
            offset: scale(basis.right, SIDE_LEVER),
            force: add(scale(basis.up, f_roll), scale(basis.forward, f_yaw)),
        };

        // Pitch pair: +offset = forward * PITCH_LEVER.
        // 2 * (d forward × f_pitch up) = 2 d f_pitch right = t_pitch right.
        let f_pitch = t_pitch / (2.0 * PITCH_LEVER);
        couples[1] = ForcePair {
            offset: scale(basis.forward, PITCH_LEVER),
            force: scale(basis.up, f_pitch),
        };
    }

    ThrustOutput {
        com_impulse,
        couples,
    }
}

/// The opposite half of a force pair.
pub fn opposite_pair(pair: ForcePair) -> ForcePair {
    ForcePair {
        offset: neg(pair.offset),
        force: neg(pair.force),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn level() -> Basis {
        basis_from_forward_right([0.0, 1.0, 0.0], [1.0, 0.0, 0.0]).unwrap()
    }

    fn rotate(v: Vec3, axis: Vec3, angle: f32) -> Vec3 {
        let c = angle.cos();
        let s = angle.sin();
        let term1 = scale(v, c);
        let term2 = scale(cross(axis, v), s);
        let term3 = scale(axis, dot(axis, v) * (1.0 - c));
        add(add(term1, term2), term3)
    }

    fn rotate_basis(b: Basis, axis: Vec3, angle: f32) -> Basis {
        Basis {
            right: rotate(b.right, axis, angle),
            forward: rotate(b.forward, axis, angle),
            up: rotate(b.up, axis, angle),
        }
    }

    fn approx(a: f32, b: f32) {
        assert!((a - b).abs() < 1e-3, "{a} != {b}");
    }

    fn torque(pair: ForcePair) -> Vec3 {
        // Both halves contribute equally: 2 * offset × force.
        scale(cross(pair.offset, pair.force), 2.0)
    }

    #[test]
    fn driver_input_sanitizes_axes() {
        let i = DriverInput::from_axes(2.0, 1.0, 0.25);
        approx(i.steer, 1.0);
        approx(i.climb, 0.75);
        let i = DriverInput::from_axes(f32::NAN, f32::NAN, 0.5);
        approx(i.steer, 0.0);
        approx(i.climb, -0.5);
        let i = DriverInput::from_axes(-5.0, 0.6, 0.2);
        approx(i.steer, -1.0);
        approx(i.climb, 0.4);
    }

    #[test]
    fn basis_is_orthonormal_and_falls_back_when_needed() {
        let b = basis_from_forward_right([0.0, 1.0, 0.0], [1.0, 0.0, 0.0]).unwrap();
        approx(dot(b.right, b.right), 1.0);
        approx(dot(b.forward, b.forward), 1.0);
        approx(dot(b.up, b.up), 1.0);
        approx(dot(b.right, b.forward), 0.0);
        approx(dot(b.right, b.up), 0.0);
        approx(dot(b.forward, b.up), 0.0);
        let handed = cross(b.right, b.forward);
        approx(handed[2], 1.0);

        // A parallel/absent right hint still yields a level right axis.
        let fallback = basis_from_forward_right([0.0, 1.0, 0.0], [0.0, 2.0, 0.0]).unwrap();
        approx(fallback.right[0], 1.0);
        approx(fallback.up[2], 1.0);
        assert!(basis_from_forward_right([0.0, 0.0, 0.0], [1.0, 0.0, 0.0]).is_none());
        assert!(basis_from_forward_right([f32::NAN, 1.0, 0.0], [1.0, 0.0, 0.0]).is_none());
    }

    #[test]
    fn angular_velocity_recovers_small_rotations() {
        let base = level();
        let yawed = rotate_basis(base, [0.0, 0.0, 1.0], 0.15);
        let w = angular_velocity(&base, &yawed, 0.15);
        approx(w[0], 0.0);
        approx(w[1], 0.0);
        approx(w[2], 1.0);

        let pitched = rotate_basis(base, [1.0, 0.0, 0.0], 0.1);
        let w = angular_velocity(&base, &pitched, 0.1);
        approx(w[0], 1.0);
        approx(w[1], 0.0);
        approx(w[2], 0.0);
    }

    #[test]
    fn lift_fires_along_local_up_and_fire_alone_has_no_forward_thrust() {
        let b = level();
        let input = DriverInput::default();
        let dt = 0.05;

        let still = compute_thrust(input, b, None, dt, [0.0, 0.0, 0.0], false);
        approx(still.com_impulse[2], LIFT_ACCEL * dt);
        approx(still.com_impulse[0], 0.0);
        approx(still.com_impulse[1], 0.0);
        approx(dot(still.com_impulse, b.up), LIFT_ACCEL * dt);
        approx(dot(still.com_impulse, b.forward), 0.0);

        // A tilted chassis gets its lift along its own up axis, not world +Z.
        let rolled = rotate_basis(b, b.forward, 0.5);
        let pitched = rotate_basis(b, b.right, 0.35);
        for tilted in [rolled, pitched] {
            // Moving along the nose has no local-up speed, so lift stays full;
            // with no throttle input it still adds no forward component.
            let out = compute_thrust(
                input,
                tilted,
                Some(tilted),
                dt,
                scale(tilted.forward, 12.0),
                true,
            );
            approx(dot(out.com_impulse, tilted.up), LIFT_ACCEL * dt);
            approx(dot(out.com_impulse, tilted.forward), 0.0);
            approx(dot(out.com_impulse, tilted.right), 0.0);
            assert!(dot(out.com_impulse, b.up) < LIFT_ACCEL * dt - 1e-3);
        }
    }

    #[test]
    fn climb_lift_tapers_with_local_up_speed_and_throttle_controls_lift() {
        let b = level();
        let input = DriverInput::default();
        let dt = 0.05;

        // Climbing fast along local up tapers the lift to zero.
        let fast_climb = compute_thrust(
            input,
            b,
            None,
            dt,
            scale(b.up, CLIMB_HARD_SPEED),
            false,
        );
        approx(dot(fast_climb.com_impulse, b.up), 0.0);
        let mid = (CLIMB_SOFT_SPEED + CLIMB_HARD_SPEED) * 0.5;
        let mid_climb = compute_thrust(input, b, None, dt, scale(b.up, mid), false);
        approx(dot(mid_climb.com_impulse, b.up), LIFT_ACCEL * 0.5 * dt);

        // W adds lift and lights the rear rockets; S cuts lift below gravity
        // (so it descends) and adds no forward thrust.
        let climb = compute_thrust(
            DriverInput::from_axes(0.0, 1.0, 0.0),
            b,
            None,
            dt,
            [0.0; 3],
            false,
        );
        approx(
            dot(climb.com_impulse, b.up),
            (LIFT_ACCEL + LIFT_AUTHORITY) * dt,
        );
        approx(dot(climb.com_impulse, b.forward), FORWARD_ACCEL * dt);

        let descend = compute_thrust(
            DriverInput::from_axes(0.0, 0.0, 1.0),
            b,
            None,
            dt,
            [0.0; 3],
            false,
        );
        approx(
            dot(descend.com_impulse, b.up),
            (LIFT_ACCEL - LIFT_AUTHORITY) * dt,
        );
        approx(dot(descend.com_impulse, b.forward), 0.0);
        assert!(LIFT_ACCEL > 9.81);
        assert!(LIFT_ACCEL - LIFT_AUTHORITY < 9.81);

        // W's forward thrust follows the nose and tapers to zero at max speed.
        let throttle = DriverInput::from_axes(0.0, 1.0, 0.0);
        for (speed, expected) in [
            (0.0, FORWARD_ACCEL),
            (SPEED_SOFT_CAP, FORWARD_ACCEL),
            (
                57.0,
                FORWARD_ACCEL * (SPEED_HARD_CAP - 57.0) / (SPEED_HARD_CAP - SPEED_SOFT_CAP),
            ),
            (SPEED_HARD_CAP, 0.0),
            (100.0, 0.0),
        ] {
            let out = compute_thrust(
                throttle,
                b,
                None,
                dt,
                scale(b.forward, speed),
                false,
            );
            approx(dot(out.com_impulse, b.forward), expected * dt);
        }
    }

    #[test]
    fn dt_is_clamped_and_bad_input_is_ignored() {
        let b = level();
        let input = DriverInput::default();
        let out = compute_thrust(input, b, None, 10.0, [0.0; 3], false);
        approx(out.com_impulse[2], LIFT_ACCEL * MAX_TICK_DT);
        assert_eq!(
            compute_thrust(input, b, None, 0.0, [0.0; 3], false),
            ThrustOutput::default()
        );
        assert_eq!(
            compute_thrust(input, b, None, 0.016, [f32::NAN, 0.0, 0.0], false),
            ThrustOutput::default()
        );
    }

    #[test]
    fn grounded_thrust_has_no_attitude_couples() {
        let b = level();
        let input = DriverInput::from_axes(1.0, 1.0, 0.0);
        let out = compute_thrust(input, b, None, 0.016, [0.0; 3], false);
        assert_eq!(out.couples[0], ForcePair::default());
        assert_eq!(out.couples[1], ForcePair::default());
    }

    #[test]
    fn pitch_couple_points_nose_up_with_w_and_levels_when_released() {
        let b = level();
        let dt = 0.016;

        let up = compute_thrust(
            DriverInput::from_axes(0.0, 1.0, 0.0),
            b,
            Some(b),
            dt,
            [0.0; 3],
            true,
        );
        assert!(dot(torque(up.couples[1]), b.right) > 0.0);

        let down = compute_thrust(
            DriverInput::from_axes(0.0, 0.0, 1.0),
            b,
            Some(b),
            dt,
            [0.0; 3],
            true,
        );
        assert!(dot(torque(down.couples[1]), b.right) < 0.0);

        // Nose already up with no input: the pitch couple noses it back down.
        let nose_up = basis_from_forward_right(
            [0.0, 12.0_f32.to_radians().cos(), 12.0_f32.to_radians().sin()],
            [1.0, 0.0, 0.0],
        )
        .unwrap();
        let leveling = compute_thrust(
            DriverInput::default(),
            nose_up,
            Some(nose_up),
            dt,
            [0.0; 3],
            true,
        );
        assert!(dot(torque(leveling.couples[1]), nose_up.right) < 0.0);

        // A level, centred car with no input gets no attitude kick.
        let idle = compute_thrust(DriverInput::default(), b, Some(b), dt, [0.0; 3], true);
        assert!(len(idle.couples[0].force) < 1e-5);
        assert!(len(idle.couples[1].force) < 1e-5);
    }

    #[test]
    fn steer_right_yaws_right_and_roll_self_levels() {
        let b = level();
        let dt = 0.016;

        let right = compute_thrust(
            DriverInput::from_axes(1.0, 0.0, 0.0),
            b,
            Some(b),
            dt,
            [0.0; 3],
            true,
        );
        // Clockwise yaw (right turn) is negative about the local up axis.
        assert!(dot(torque(right.couples[0]), b.up) < 0.0);

        let left = compute_thrust(
            DriverInput::from_axes(-1.0, 0.0, 0.0),
            b,
            Some(b),
            dt,
            [0.0; 3],
            true,
        );
        assert!(dot(torque(left.couples[0]), b.up) > 0.0);

        // Right side down: right.z < 0, and the roll torque lifts it back up
        // (negative about the forward axis).
        let rolled = rotate_basis(b, b.forward, 0.25);
        assert!(rolled.right[2] < 0.0);
        let leveling = compute_thrust(
            DriverInput::default(),
            rolled,
            Some(rolled),
            dt,
            [0.0; 3],
            true,
        );
        assert!(dot(torque(leveling.couples[0]), rolled.forward) < 0.0);

        // Positive roll rate (rolling right) is damped by a negative torque.
        let w = angular_velocity(&b, &rolled, dt);
        assert!(dot(w, b.forward) > 0.0);
        let damping = compute_thrust(DriverInput::default(), rolled, Some(b), dt, [0.0; 3], true);
        assert!(dot(torque(damping.couples[0]), rolled.forward) < 0.0);
    }

    #[test]
    fn couple_halves_cancel_to_zero_net_force() {
        let b = level();
        let out = compute_thrust(
            DriverInput::from_axes(0.7, 0.8, 0.0),
            b,
            Some(b),
            0.016,
            [0.0; 3],
            true,
        );
        for pair in out.couples {
            let opposite = opposite_pair(pair);
            approx(pair.offset[0] + opposite.offset[0], 0.0);
            approx(pair.force[0] + opposite.force[0], 0.0);
            approx(pair.force[1] + opposite.force[1], 0.0);
            approx(pair.force[2] + opposite.force[2], 0.0);
        }
    }
}
