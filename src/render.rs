//! Frosted horizontal carousel ribbon renderer — the original Xenon GUI,
//! anchored to the top of the screen, full width left to right.
//!
//! Left rail: VEHICLE / TUNE. Carousel: square gradient cards anchored on
//! the left and flowing left to right in order (the active card is the
//! leftmost card, never centered, and following cards sit to its right),
//! each showing the vehicle's own picture from the game files (see
//! `pictures.rs`) over its make/model label; the active card swaps to the
//! Vice magenta-to-gold gradient with a double highlight border. Right:
//! (X) SPAWN VEHICLE / APPLY. Below the cards the L1/R1 category scrubber
//! with the active category name beside it, then the left-aligned readout:
//! name, action hint, position.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use pengvin_mod::overlay::Overlay;

use crate::catalog::{CATEGORIES, Mode, TUNE_CARDS, TuneAction, VehicleEntry};
use crate::pictures::PictureService;
use crate::state::UiState;

const LOGO_PNG: &[u8] = include_bytes!("../assets/xenon_logo.png");
const LOGO_KEY: u64 = 0x5845_4E4F_4E5F_4C4F; // "XENON_LO"
/// Picture canvases kept on the GPU; the carousel shows ~7 at a time.
const MAX_CANVASES: usize = 28;

static LOGO_LOADED: AtomicBool = AtomicBool::new(false);

fn with_alpha(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], (c[3] * a).clamp(0.0, 1.0)]
}

fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

fn lerp_color(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    [
        lerp(a[0], b[0], t),
        lerp(a[1], b[1], t),
        lerp(a[2], b[2], t),
        lerp(a[3], b[3], t),
    ]
}

fn vertical_grad(o: &Overlay, x: f32, y: f32, w: f32, h: f32, top: [f32; 4], bot: [f32; 4]) {
    o.rect_gradient(x, y, w, h, &[top, top, bot, bot]);
}

fn horizontal_grad(o: &Overlay, x: f32, y: f32, w: f32, h: f32, left: [f32; 4], right: [f32; 4]) {
    o.rect_gradient(x, y, w, h, &[left, right, right, left]);
}

/// Offset of card `i` to the right of the left-anchored active slot,
/// wrapped so the row is endless: the active card sits at the left edge
/// (offset 0) and following cards flow left to right (1, 2, 3...). During
/// a wrap step the card leaving the active slot slides out to the left.
fn forward_offset(i: usize, scroll: f32, len: usize) -> f32 {
    let len = len as f32;
    if len <= 1.0 {
        return 0.0;
    }
    let d = (i as f32 - scroll).rem_euclid(len);
    if d > len - 1.0 { d - len } else { d }
}

/// Font scale for `px` pixels at ribbon scale `s`.
fn ts(o: &Overlay, px: f32, s: f32) -> f32 {
    o.text_scale(px * s / o.height)
}

/// Card colors rotate per vehicle, like the goal design — red, blue,
/// brown, teal, green, grey — instead of one flat category color. The
/// active card still swaps to magenta-to-gold via focus.
fn card_palette(i: usize) -> ([f32; 4], [f32; 4]) {
    const PALETTE: [([f32; 4], [f32; 4]); 8] = [
        ([0.72, 0.14, 0.20, 0.94], [0.20, 0.04, 0.08, 0.97]),
        ([0.10, 0.28, 0.66, 0.94], [0.04, 0.08, 0.24, 0.97]),
        ([0.42, 0.26, 0.14, 0.94], [0.14, 0.08, 0.04, 0.97]),
        ([0.08, 0.44, 0.50, 0.94], [0.03, 0.14, 0.18, 0.97]),
        ([0.34, 0.52, 0.12, 0.94], [0.10, 0.16, 0.04, 0.97]),
        ([0.30, 0.32, 0.38, 0.94], [0.10, 0.11, 0.14, 0.97]),
        ([0.48, 0.16, 0.58, 0.94], [0.14, 0.05, 0.20, 0.97]),
        ([0.76, 0.42, 0.10, 0.94], [0.22, 0.11, 0.03, 0.97]),
    ];
    PALETTE[i % PALETTE.len()]
}

/// Shrink `scale` until `text` fits `max_w`, instead of truncating it.
fn fit_scale(o: &Overlay, text: &str, scale: f32, max_w: f32) -> f32 {
    let (w, _) = o.measure(text, scale);
    if w > max_w && w > 0.0 {
        scale * (max_w / w)
    } else {
        scale
    }
}

struct CanvasEntry {
    id: u32,
    last_used: u64,
}

pub struct Renderer {
    data_dir: String,
    pictures: PictureService,
    canvases: HashMap<String, CanvasEntry>,
    frame: u64,
    missing_images: HashSet<String>,
    found_images: HashMap<String, String>,
}

impl Renderer {
    pub fn new(title_dir: String, data_dir: String) -> Self {
        Self {
            pictures: PictureService::new(title_dir, data_dir.clone()),
            data_dir,
            canvases: HashMap::new(),
            frame: 0,
            missing_images: HashSet::new(),
            found_images: HashMap::new(),
        }
    }

    pub fn picture_status(&self) -> Option<String> {
        self.pictures.status()
    }

    pub fn shutdown(&mut self) {
        self.pictures.shutdown();
    }

    /// Optional user picture in `<data_dir>/images/<model>.png`, used only
    /// when the game itself has no picture of that vehicle.
    fn custom_image_path(&mut self, model: &str) -> Option<String> {
        if let Some(p) = self.found_images.get(model) {
            return Some(p.clone());
        }
        if self.missing_images.contains(model) {
            return None;
        }
        let dir = Path::new(&self.data_dir).join("images");
        for ext in ["png", "webp", "jpg", "jpeg"] {
            let p = dir.join(format!("{model}.{ext}"));
            if p.is_file()
                && let Some(s) = p.to_str()
            {
                self.found_images.insert(model.to_string(), s.to_string());
                return Some(s.to_string());
            }
        }
        self.missing_images.insert(model.to_string());
        None
    }

    /// The GPU canvas holding a vehicle's game picture, uploading it the
    /// first time a decoded picture is ready. `None` while it loads or
    /// when the game has no picture of this vehicle.
    fn picture_canvas(&mut self, o: &Overlay, model: &str) -> Option<u32> {
        self.pictures.request(model);
        if let Some(entry) = self.canvases.get_mut(model) {
            entry.last_used = self.frame;
            return Some(entry.id);
        }
        let pic = self.pictures.take(model)?;
        let Some(id) = o.canvas_create(pic.width, pic.height) else {
            self.pictures.forget(model);
            return None;
        };
        if !o.canvas_update(id, &pic.rgba, pic.width * 4) {
            o.canvas_destroy(id);
            self.pictures.forget(model);
            return None;
        }
        if self.canvases.len() >= MAX_CANVASES
            && let Some(old) = self
                .canvases
                .iter()
                .min_by_key(|(_, e)| e.last_used)
                .map(|(m, _)| m.clone())
            && let Some(entry) = self.canvases.remove(&old)
        {
            o.canvas_destroy(entry.id);
            self.pictures.forget(&old);
        }
        self.canvases.insert(
            model.to_string(),
            CanvasEntry {
                id,
                last_used: self.frame,
            },
        );
        Some(id)
    }

    pub fn draw(
        &mut self,
        o: &Overlay,
        state: &UiState,
        thrusters_armed: bool,
        thrust_binding: &str,
    ) {
        let a = state.open_anim();
        if a <= 0.005 || o.width <= 1.0 || o.height <= 1.0 {
            return;
        }
        self.frame += 1;
        self.pictures.poll();

        let (w, h) = (o.width, o.height);
        // Sized off the screen width (the handheld is the reference
        // display), capped so the ribbon never eats the screen height.
        // Height-based scaling made the cards and text tiny inside a
        // big empty band on a wide, short screen.
        let s = (w / 1280.0).min(h / 800.0 * 1.15).clamp(0.75, 1.7);
        // The ribbon runs the full width of the screen, left to right,
        // anchored to the top — never centered, never a floating panel.
        let strip_x = 0.0;
        let strip_w = w;
        let strip_h = 280.0 * s;
        let strip_y = 46.0 * s - (1.0 - a) * 24.0 * s;
        let fade_w = strip_w * 0.10;

        if !LOGO_LOADED.load(Ordering::Acquire)
            && o.image_load_memory(LOGO_KEY, LOGO_PNG).is_some()
        {
            LOGO_LOADED.store(true, Ordering::Release);
        }

        // 1. Frosted fading horizontal glass ribbon.
        let glass_core = with_alpha([0.30, 0.34, 0.40, 0.84], a);
        let glass_edge = [0.30, 0.34, 0.40, 0.0];
        horizontal_grad(o, strip_x, strip_y, fade_w, strip_h, glass_edge, glass_core);
        o.rect(
            strip_x + fade_w,
            strip_y,
            strip_w - fade_w * 2.0,
            strip_h,
            glass_core,
            0.0,
        );
        horizontal_grad(
            o,
            strip_x + strip_w - fade_w,
            strip_y,
            fade_w,
            strip_h,
            glass_core,
            glass_edge,
        );

        // Subtle cool-dark depth tint inside the glass for high contrast.
        let tint_core = with_alpha([0.05, 0.07, 0.11, 0.52], a);
        let tint_edge = [0.08, 0.10, 0.15, 0.0];
        horizontal_grad(o, strip_x, strip_y, fade_w, strip_h, tint_edge, tint_core);
        o.rect(
            strip_x + fade_w,
            strip_y,
            strip_w - fade_w * 2.0,
            strip_h,
            tint_core,
            0.0,
        );
        horizontal_grad(
            o,
            strip_x + strip_w - fade_w,
            strip_y,
            fade_w,
            strip_h,
            tint_core,
            tint_edge,
        );

        // Top & bottom translucent hairline accents.
        let hair = with_alpha([1.0, 1.0, 1.0, 0.24], a);
        let hair_edge = [1.0, 1.0, 1.0, 0.0];
        let line_h = (1.5 * s).max(1.0);
        horizontal_grad(o, strip_x, strip_y, fade_w, line_h, hair_edge, hair);
        o.rect(strip_x + fade_w, strip_y, strip_w - fade_w * 2.0, line_h, hair, 0.0);
        horizontal_grad(
            o,
            strip_x + strip_w - fade_w,
            strip_y,
            fade_w,
            line_h,
            hair,
            hair_edge,
        );
        let by = strip_y + strip_h - line_h;
        horizontal_grad(o, strip_x, by, fade_w, line_h, hair_edge, hair);
        o.rect(strip_x + fade_w, by, strip_w - fade_w * 2.0, line_h, hair, 0.0);
        horizontal_grad(o, strip_x + strip_w - fade_w, by, fade_w, line_h, hair, hair_edge);

        // 2. Vice-italic XENON neon wordmark above the strip, at the top.
        let logo_h = 52.0 * s;
        let logo_w = logo_h * 4.0;
        if LOGO_LOADED.load(Ordering::Acquire) {
            let _ = o.image_draw_memory(
                LOGO_KEY,
                w * 0.5 - logo_w * 0.5,
                strip_y - logo_h * 0.88,
                logo_w,
                logo_h,
                [1.0, 1.0, 1.0, a],
                false,
            );
        }

        // 3. Left two-mode rail: VEHICLE | TUNE (no radio, no on demand).
        let rail_x = strip_x + strip_w * 0.105;
        let rail_mid_y = strip_y + 100.0 * s;
        let rail_gap = 54.0 * s;
        let node_x = rail_x + 18.0 * s;
        let veh_y = rail_mid_y - rail_gap * 0.5;
        let tune_y = rail_mid_y + rail_gap * 0.5;
        o.line(
            node_x,
            veh_y,
            node_x,
            tune_y,
            with_alpha([0.85, 0.90, 0.96, 0.38], a),
            (2.0 * s).max(1.0),
        );
        let rail_scale = ts(o, 20.0, s);
        draw_rail_item(
            o,
            "VEHICLE",
            rail_x,
            node_x,
            veh_y,
            state.mode() == Mode::Vehicle,
            rail_scale,
            s,
            a,
        );
        draw_rail_item(
            o,
            "TUNE",
            rail_x,
            node_x,
            tune_y,
            state.mode() == Mode::Tune,
            rail_scale,
            s,
            a,
        );

        // 4. Carousel region (clipped smoothly between chevrons).
        let car_x = node_x + 48.0 * s;
        let right_hint_w = 196.0 * s;
        let car_w = (strip_x + strip_w - right_hint_w - car_x).max(280.0 * s);
        let card_center_y = strip_y + 100.0 * s;
        let card_base = 148.0 * s;
        let card_active = 174.0 * s;
        let card_pitch = 164.0 * s;
        // Left anchor: the active card's left edge sits at `car_x`; the row
        // runs left to right from there, never centered on the strip.
        let veh_anchor_x = car_x + card_active * 0.5;
        let tune_anchor_x = car_x + card_active * 1.05 * 0.5;

        let chev_col = with_alpha([0.92, 0.95, 1.0, 0.52], a);
        draw_chevron(
            o,
            car_x - 20.0 * s,
            card_center_y,
            9.0 * s,
            false,
            chev_col,
            (2.2 * s).max(1.2),
        );
        draw_chevron(
            o,
            car_x + car_w + 18.0 * s,
            card_center_y,
            9.0 * s,
            true,
            chev_col,
            (2.2 * s).max(1.2),
        );

        let label_make_scale = ts(o, 13.0, s);
        let label_title_scale = ts(o, 18.0, s);
        let active_make_scale = ts(o, 15.0, s);
        let active_title_scale = ts(o, 21.0, s);
        // Category switch: the row slides in from the direction pressed.
        let slide = (1.0 - state.category_anim()) * 26.0 * s * state.category_dir() as f32;
        let row_alpha = a * (0.35 + 0.65 * state.category_anim());

        o.push_clip(
            car_x - 10.0 * s,
            strip_y + 6.0 * s,
            car_w + 20.0 * s,
            strip_h - 60.0 * s,
        );
        let scroll = state.scroll_pos();
        match state.mode() {
            Mode::Vehicle => {
                let cat = state.active_category();
                let len = cat.vehicles.len();
                // Prefetch pictures in the visible left-to-right window
                // and the first few of each neighbouring category; never
                // request the whole list.
                let max_slot = (car_w / card_pitch).max(1.0);
                for (i, veh) in cat.vehicles.iter().enumerate() {
                    let offset = forward_offset(i, scroll, len);
                    if (-1.5..=max_slot + 1.0).contains(&offset) {
                        self.pictures.request(veh.model);
                    }
                }
                for step in [-1isize, 1] {
                    let idx = (state.category_index() as isize + step)
                        .rem_euclid(CATEGORIES.len() as isize) as usize;
                    for veh in CATEGORIES[idx].vehicles.iter().take(3) {
                        self.pictures.request(veh.model);
                    }
                }
                let fade_start = (max_slot - 0.9).max(0.0);
                for (i, veh) in cat.vehicles.iter().enumerate() {
                    let offset = forward_offset(i, scroll, len);
                    if offset < -1.2 || offset > max_slot + 0.5 {
                        continue;
                    }
                    let dist = offset.abs();
                    let focus = (1.0 - dist.min(1.0)).powf(1.6);
                    let size = lerp(card_base, card_active, focus);
                    let cx = veh_anchor_x + offset * card_pitch + slide;
                    let edge_fade = (1.0 - ((offset - fade_start) / 0.9).max(0.0)).clamp(0.0, 1.0);
                    let card_a = row_alpha * edge_fade;
                    if card_a <= 0.01 {
                        continue;
                    }
                    let (accent_top, accent_bottom) = card_palette(i);
                    self.draw_vehicle_card(
                        o,
                        veh,
                        accent_top,
                        accent_bottom,
                        cx - size * 0.5,
                        card_center_y - size * 0.5,
                        size,
                        focus,
                        i == state.selected_index(),
                        if i == state.selected_index() {
                            active_make_scale
                        } else {
                            label_make_scale
                        },
                        if i == state.selected_index() {
                            active_title_scale
                        } else {
                            label_title_scale
                        },
                        s,
                        card_a,
                    );
                }
            }
            Mode::Tune => {
                let selected = state.selected_index();
                let tune_pitch = 200.0 * s;
                let tune_len = TUNE_CARDS.len();
                for (i, card) in TUNE_CARDS.iter().enumerate() {
                    let offset = forward_offset(i, scroll, tune_len);
                    if offset < -1.2 || offset > 2.5 {
                        continue;
                    }
                    let focus = (1.0 - offset.abs().min(1.0)).powf(1.6);
                    let size = lerp(card_base * 1.04, card_active * 1.05, focus);
                    let cx = tune_anchor_x + offset * tune_pitch;
                    let subtitle = if card.action == TuneAction::Thrusters {
                        let state_label = if thrusters_armed { "ARMED" } else { "OFF" };
                        format!("{state_label} • HOLD {thrust_binding} TO FIRE")
                    } else {
                        card.subtitle.to_string()
                    };
                    draw_tune_card(
                        o,
                        card.title,
                        card.make,
                        &subtitle,
                        card.accent_top,
                        card.accent_bottom,
                        cx - size * 0.5,
                        card_center_y - size * 0.5,
                        size,
                        focus,
                        i == selected,
                        label_make_scale,
                        label_title_scale,
                        s,
                        a,
                    );
                }
            }
        }
        o.pop_clip();

        // 5. Right-side action hint: (X) SPAWN VEHICLE / APPLY / ARM
        let action_label = match state.mode() {
            Mode::Vehicle => "SPAWN VEHICLE",
            Mode::Tune => match state.active_tune().action {
                TuneAction::Thrusters if thrusters_armed => "DISARM",
                TuneAction::Thrusters => "ARM THRUSTERS",
                _ => "APPLY",
            },
        };
        let hint_x = car_x + car_w + 46.0 * s;
        let btn_r = 12.5 * s;
        o.circle(
            hint_x,
            card_center_y,
            btn_r,
            with_alpha([0.92, 0.94, 0.98, 0.72], a),
            0.0,
        );
        o.text(
            hint_x,
            card_center_y - 7.5 * s,
            "X",
            ts(o, 15.0, s),
            with_alpha([0.12, 0.14, 0.20, 0.95], a),
            1,
        );
        let label_x = hint_x + btn_r + 10.0 * s;
        let label_max_w = (w - 10.0 * s - label_x).max(40.0 * s);
        o.text(
            label_x,
            card_center_y - 9.0 * s,
            action_label,
            fit_scale(o, action_label, ts(o, 17.0, s), label_max_w),
            with_alpha([0.96, 0.97, 1.0, 0.92], a),
            0,
        );

        // 6. L1 / R1 category scrubber bar and the active category name
        // (VEHICLE mode only), left-aligned under the card row.
        let bar_y = card_center_y + card_active * 0.5 + 14.0 * s;
        if state.mode() == Mode::Vehicle {
            let cat = state.active_category();
            let track_h = (3.0 * s).max(2.0);
            let badge_cy = bar_y + track_h * 0.5;
            let l1_cx = car_x + 16.0 * s;
            draw_bumper_badge(o, l1_cx, badge_cy, "L1", s, a);
            let track_x = car_x + 40.0 * s;
            let track_w = (car_w * 0.30).clamp(180.0 * s, 340.0 * s);
            o.rect(
                track_x,
                bar_y,
                track_w,
                track_h,
                with_alpha([0.12, 0.14, 0.20, 0.55], a),
                track_h * 0.5,
            );
            let thumb_w = 34.0 * s;
            let thumb_h = 8.0 * s;
            let thumb_x = track_x + (track_w - thumb_w) * state.category_progress();
            o.rect(
                thumb_x,
                bar_y - (thumb_h - track_h) * 0.5,
                thumb_w,
                thumb_h,
                with_alpha([0.96, 0.97, 1.0, 0.92], a),
                thumb_h * 0.5,
            );
            let r1_cx = track_x + track_w + 24.0 * s;
            draw_bumper_badge(o, r1_cx, badge_cy, "R1", s, a);
            let cat_x = r1_cx + 34.0 * s;
            let cat_max_w = (car_x + car_w - cat_x).max(80.0 * s);
            let cat_scale = ts(o, 15.0, s);
            o.circle(
                cat_x - 8.0 * s,
                badge_cy,
                2.5 * s,
                with_alpha([1.0, 0.40, 0.72, 0.95], a),
                0.0,
            );
            o.text(
                cat_x,
                bar_y - 7.0 * s,
                cat.label,
                fit_scale(o, cat.label, cat_scale, cat_max_w),
                with_alpha([1.0, 1.0, 1.0, 0.96], a),
                0,
            );
        }

        // 7. Left-aligned readout: name, action hint, position / status.
        let title_y = bar_y + 14.0 * s;
        let text_x = car_x;
        let (big_title, sub1, sub2) = match state.mode() {
            Mode::Vehicle => {
                let v = state.active_vehicle();
                let cat = state.active_category();
                (
                    v.full_name(),
                    if v.preset != 0 {
                        "FACTORY PRESET VARIANT • PRESS X TO SPAWN".to_string()
                    } else {
                        "PRESS X TO SPAWN".to_string()
                    },
                    format!(
                        "{} / {}",
                        state.selected_index() + 1,
                        cat.vehicles.len()
                    ),
                )
            }
            Mode::Tune => {
                let t = state.active_tune();
                if t.action == TuneAction::Thrusters {
                    let sub1 = if thrusters_armed {
                        format!(
                            "ARMED • HOLD {thrust_binding} TO LIFT • W THRUST • S DESCEND • A/D STEER"
                        )
                    } else {
                        format!("OFF • PRESS X TO ARM • HOLD {thrust_binding} TO FIRE")
                    };
                    (t.title.to_string(), sub1, t.subtitle.to_string())
                } else {
                    (
                        t.title.to_string(),
                        "VEHICLE CARE • PRESS X TO APPLY".to_string(),
                        t.subtitle.to_string(),
                    )
                }
            }
        };
        o.text(
            text_x,
            title_y,
            &big_title,
            fit_scale(o, &big_title, ts(o, 26.0, s), car_w),
            with_alpha([1.0, 1.0, 1.0, 0.98], a),
            0,
        );
        o.text(
            text_x,
            title_y + 28.0 * s,
            &sub1,
            fit_scale(o, &sub1, ts(o, 15.0, s), car_w),
            with_alpha([0.92, 0.95, 0.99, 0.92], a),
            0,
        );
        let (sub2_text, sub2_col) = match state.status_text() {
            Some(status) => (status, [1.0, 0.86, 0.44, 0.98]),
            None => (sub2.as_str(), [0.82, 0.87, 0.94, 0.78]),
        };
        o.text(
            text_x,
            title_y + 46.0 * s,
            sub2_text,
            fit_scale(o, sub2_text, ts(o, 13.0, s), car_w),
            with_alpha(sub2_col, a),
            0,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_vehicle_card(
        &mut self,
        o: &Overlay,
        veh: &VehicleEntry,
        accent_top: [f32; 4],
        accent_bottom: [f32; 4],
        x: f32,
        y: f32,
        size: f32,
        focus: f32,
        is_active: bool,
        make_scale: f32,
        title_scale: f32,
        s: f32,
        a: f32,
    ) {
        card_backdrop(o, x, y, size, focus, is_active, accent_top, accent_bottom, s, a);

        // The vehicle's own picture from the game files, inset at the
        // top of the card (512x256 studio picture, 2:1).
        let img_pad = size * 0.04;
        let img_w = size - img_pad * 2.0;
        let img_h = img_w * 0.5;
        let img_x = x + img_pad;
        let img_y = y + size * 0.06;
        let canvas = self.picture_canvas(o, veh.model);
        let drew = match canvas {
            Some(id) => o.canvas_draw(id, img_x, img_y, img_w, img_h, [1.0, 1.0, 1.0, a]),
            None => {
                let custom = if self.pictures.is_missing(veh.model) {
                    self.custom_image_path(veh.model)
                } else {
                    None
                };
                custom
                    .as_deref()
                    .map(|p| o.image(p, img_x, img_y, img_w, img_h, [1.0, 1.0, 1.0, a]))
                    .unwrap_or(false)
            }
        };
        if !drew {
            // No fake art: a plain plate saying why there is no picture.
            o.rect(
                img_x,
                img_y,
                img_w,
                img_h,
                with_alpha([0.09, 0.11, 0.16, 0.85], a),
                6.0 * s,
            );
            let why = if self.pictures.is_missing(veh.model) {
                "NO PICTURE"
            } else {
                "LOADING"
            };
            o.text(
                x + size * 0.5,
                img_y + img_h * 0.5 - 6.0 * s,
                why,
                ts(o, 14.0, s),
                with_alpha([0.75, 0.80, 0.90, 0.9], a),
                1,
            );
        }

        card_labels(o, x, y, size, veh.make, veh.title, make_scale, title_scale, s, a);
    }
}

/// Square gradient card with glossy sheen, dark label band, active
/// magenta-to-gold swap, glow and double highlight border.
#[allow(clippy::too_many_arguments)]
fn card_backdrop(
    o: &Overlay,
    x: f32,
    y: f32,
    size: f32,
    focus: f32,
    is_active: bool,
    accent_top: [f32; 4],
    accent_bottom: [f32; 4],
    s: f32,
    a: f32,
) {
    let r = 12.0 * s;
    if focus > 0.08 {
        let glow_pad = (6.0 + 4.0 * focus) * s;
        o.outline(
            x - glow_pad,
            y - glow_pad,
            size + glow_pad * 2.0,
            size + glow_pad * 2.0,
            with_alpha([1.0, 0.26, 0.66, 0.40 * focus], a),
            r + glow_pad * 0.6,
            (4.0 * s).max(2.0),
        );
    }
    let tl = lerp_color(accent_top, [1.0, 0.16, 0.60, 0.96], focus * 0.92);
    let tr = lerp_color(accent_top, [1.0, 0.56, 0.34, 0.96], focus * 0.92);
    let bl = lerp_color(accent_bottom, [0.46, 0.10, 0.30, 0.98], focus * 0.72);
    let br = lerp_color(accent_bottom, [0.96, 0.72, 0.24, 0.96], focus * 0.85);
    o.rect_gradient(
        x,
        y,
        size,
        size,
        &[
            with_alpha(tl, a),
            with_alpha(tr, a),
            with_alpha(br, a),
            with_alpha(bl, a),
        ],
    );
    // Top glossy sheen strip.
    vertical_grad(
        o,
        x + 2.0 * s,
        y + 2.0 * s,
        size - 4.0 * s,
        size * 0.38,
        with_alpha([1.0, 1.0, 1.0, 0.20], a),
        [1.0, 1.0, 1.0, 0.0],
    );
    // Bottom dark legibility band for make / model typography.
    vertical_grad(
        o,
        x,
        y + size * 0.56,
        size,
        size * 0.44,
        [0.02, 0.03, 0.06, 0.0],
        with_alpha([0.04, 0.04, 0.09, 0.80], a),
    );
    if is_active {
        o.outline(
            x - 1.5 * s,
            y - 1.5 * s,
            size + 3.0 * s,
            size + 3.0 * s,
            with_alpha([1.0, 0.92, 0.66, 0.98], a),
            r + 1.5 * s,
            (2.8 * s).max(1.5),
        );
        o.outline(
            x + 2.0 * s,
            y + 2.0 * s,
            size - 4.0 * s,
            size - 4.0 * s,
            with_alpha([1.0, 1.0, 1.0, 0.72], a),
            r - 2.0 * s,
            (1.4 * s).max(1.0),
        );
    } else {
        o.outline(
            x,
            y,
            size,
            size,
            with_alpha([1.0, 1.0, 1.0, 0.24], a),
            r,
            (1.3 * s).max(1.0),
        );
    }
}

/// Make small + model bold, centered at the card's bottom, sized to fit.
#[allow(clippy::too_many_arguments)]
fn card_labels(
    o: &Overlay,
    x: f32,
    y: f32,
    size: f32,
    make: &str,
    title: &str,
    make_scale: f32,
    title_scale: f32,
    s: f32,
    a: f32,
) {
    let cx = x + size * 0.5;
    if !make.is_empty() {
        o.text(
            cx,
            y + size - 42.0 * s,
            make,
            fit_scale(o, make, make_scale, size - 12.0 * s),
            with_alpha([0.92, 0.95, 1.0, 0.86], a),
            1,
        );
    }
    o.text(
        cx,
        y + size - 23.0 * s,
        title,
        fit_scale(o, title, title_scale, size - 12.0 * s),
        with_alpha([1.0, 1.0, 1.0, 0.98], a),
        1,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_tune_card(
    o: &Overlay,
    title: &str,
    make: &str,
    subtitle: &str,
    accent_top: [f32; 4],
    accent_bottom: [f32; 4],
    x: f32,
    y: f32,
    size: f32,
    focus: f32,
    is_active: bool,
    make_scale: f32,
    title_scale: f32,
    s: f32,
    a: f32,
) {
    card_backdrop(o, x, y, size, focus, is_active, accent_top, accent_bottom, s, a);
    // Typographic card: the action is the art.
    let big = title.strip_prefix("CAR ").unwrap_or(title);
    o.text(
        x + size * 0.5,
        y + size * 0.30,
        big,
        fit_scale(o, big, ts(o, 34.0, s), size - 16.0 * s),
        with_alpha([1.0, 1.0, 1.0, 0.98], a),
        1,
    );
    card_labels(o, x, y, size, make, subtitle, make_scale, title_scale * 0.8, s, a);
}

#[allow(clippy::too_many_arguments)]
fn draw_rail_item(
    o: &Overlay,
    label: &str,
    label_right_edge: f32,
    node_x: f32,
    y: f32,
    active: bool,
    scale: f32,
    s: f32,
    a: f32,
) {
    if active {
        o.circle(node_x, y, 11.5 * s, with_alpha([0.98, 0.40, 0.72, 0.28], a), 0.0);
        o.circle(
            node_x,
            y,
            8.5 * s,
            with_alpha([1.0, 1.0, 1.0, 0.92], a),
            (1.8 * s).max(1.0),
        );
        o.circle(node_x, y, 4.5 * s, with_alpha([1.0, 0.92, 0.96, 1.0], a), 0.0);
    } else {
        o.circle(node_x, y, 5.2 * s, with_alpha([0.75, 0.80, 0.88, 0.42], a), 0.0);
    }
    let col = if active {
        with_alpha([1.0, 1.0, 1.0, 0.98], a)
    } else {
        with_alpha([0.80, 0.84, 0.90, 0.56], a)
    };
    o.text(label_right_edge - 4.0 * s, y - 10.0 * s, label, scale, col, 2);
}

fn draw_bumper_badge(o: &Overlay, cx: f32, cy: f32, label: &str, s: f32, a: f32) {
    let bw = 32.0 * s;
    let bh = 20.0 * s;
    o.rect(
        cx - bw * 0.5,
        cy - bh * 0.5,
        bw,
        bh,
        with_alpha([0.94, 0.96, 0.99, 0.84], a),
        5.0 * s,
    );
    o.text(
        cx,
        cy - 7.0 * s,
        label,
        ts(o, 14.0, s),
        with_alpha([0.12, 0.14, 0.20, 0.95], a),
        1,
    );
}

fn draw_chevron(
    o: &Overlay,
    cx: f32,
    cy: f32,
    size: f32,
    right: bool,
    color: [f32; 4],
    thickness: f32,
) {
    let dir = if right { 1.0 } else { -1.0 };
    o.line(cx - dir * size * 0.45, cy - size, cx + dir * size * 0.45, cy, color, thickness);
    o.line(cx + dir * size * 0.45, cy, cx - dir * size * 0.45, cy + size, color, thickness);
}

#[cfg(test)]
mod tests {
    use super::forward_offset;

    #[test]
    fn carousel_flows_left_to_right_and_wraps_at_the_seam() {
        // Active card at the left anchor; following cards go right.
        assert_eq!(forward_offset(0, 0.0, 6), 0.0);
        assert_eq!(forward_offset(1, 0.0, 6), 1.0);
        assert_eq!(forward_offset(5, 0.0, 6), 5.0);
        // Mid-step from the last card to the first across the seam: the
        // old card slides out to the left, the new one enters at the anchor.
        assert!((forward_offset(0, 5.5, 6) - 0.5).abs() < 0.001);
        assert!((forward_offset(5, 5.5, 6) + 0.5).abs() < 0.001);
        assert!((forward_offset(1, 5.5, 6) - 1.5).abs() < 0.001);
        // Mid-step backwards from the first card to the last.
        assert!((forward_offset(0, -0.5, 6) - 0.5).abs() < 0.001);
        assert!((forward_offset(5, -0.5, 6) + 0.5).abs() < 0.001);
        // Three-card Tune row and the single-card edge case.
        assert_eq!(forward_offset(1, 0.0, 3), 1.0);
        assert_eq!(forward_offset(2, 0.0, 3), 2.0);
        assert_eq!(forward_offset(0, 0.0, 1), 0.0);
    }
}
