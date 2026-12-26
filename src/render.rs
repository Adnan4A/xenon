//! Frosted horizontal carousel ribbon renderer with embedded Vice-italic `XENON` logo.

use std::collections::HashSet;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use pengvin_mod::overlay::Overlay;

use crate::catalog::{Mode, Silhouette, TUNE_CARDS};
use crate::state::UiState;

const LOGO_PNG: &[u8] = include_bytes!("../assets/xenon_logo.png");
const LOGO_KEY: u64 = 0x5845_4E4F_4E5F_4C4F; // "XENON_LO"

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

/// Manages cached optional artwork lookup and embedded logo lifetime.
pub struct Renderer {
    data_dir: String,
    missing_images: HashSet<String>,
    found_images: std::collections::HashMap<String, String>,
}

impl Renderer {
    pub fn new(data_dir: String) -> Self {
        Self {
            data_dir,
            missing_images: HashSet::new(),
            found_images: std::collections::HashMap::new(),
        }
    }

    fn custom_image_path(&mut self, model: &str) -> Option<&str> {
        if self.found_images.contains_key(model) {
            return self.found_images.get(model).map(String::as_str);
        }
        if self.missing_images.contains(model) {
            return None;
        }
        let dir = Path::new(&self.data_dir).join("images");
        for ext in ["png", "webp", "jpg", "jpeg"] {
            let p = dir.join(format!("{model}.{ext}"));
            if p.is_file() {
                if let Some(s) = p.to_str() {
                    self.found_images.insert(model.to_string(), s.to_string());
                    return self.found_images.get(model).map(String::as_str);
                }
            }
        }
        self.missing_images.insert(model.to_string());
        None
    }

    pub fn draw(&mut self, o: &Overlay, state: &UiState) {
        let a = state.open_anim();
        if a <= 0.005 {
            return;
        }
        let w = o.width;
        let h = o.height;
        if w <= 1.0 || h <= 1.0 {
            return;
        }

        // Responsive sizing anchored to 1080p proportions.
        let s = (h / 1080.0).clamp(0.55, 2.5);
        let strip_h = 332.0 * s;
        let strip_y = h * 0.50 - strip_h * 0.5;
        let strip_x = w * 0.035;
        let strip_w = w * 0.93;
        let fade_w = strip_w * 0.10;

        // Ensure Vice-italic logo is uploaded to GPU memory once.
        if !LOGO_LOADED.load(Ordering::Acquire) {
            if o.image_load_memory(LOGO_KEY, LOGO_PNG).is_some() {
                LOGO_LOADED.store(true, Ordering::Release);
            }
        }

        // 1. Frosted fading horizontal glass ribbon.
        let glass_core = with_alpha([0.46, 0.50, 0.56, 0.72], a);
        let glass_edge = [0.46, 0.50, 0.56, 0.0];
        horizontal_grad(o, strip_x, strip_y, fade_w, strip_h, glass_edge, glass_core);
        o.rect(strip_x + fade_w, strip_y, strip_w - fade_w * 2.0, strip_h, glass_core, 0.0);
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
        let tint_core = with_alpha([0.08, 0.10, 0.15, 0.42], a);
        let tint_edge = [0.08, 0.10, 0.15, 0.0];
        horizontal_grad(o, strip_x, strip_y, fade_w, strip_h, tint_edge, tint_core);
        o.rect(strip_x + fade_w, strip_y, strip_w - fade_w * 2.0, strip_h, tint_core, 0.0);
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
        horizontal_grad(o, strip_x + strip_w - fade_w, strip_y, fade_w, line_h, hair, hair_edge);

        let by = strip_y + strip_h - line_h;
        horizontal_grad(o, strip_x, by, fade_w, line_h, hair_edge, hair);
        o.rect(strip_x + fade_w, by, strip_w - fade_w * 2.0, line_h, hair, 0.0);
        horizontal_grad(o, strip_x + strip_w - fade_w, by, fade_w, line_h, hair, hair_edge);

        // 2. Vice-italic XENON neon wordmark floating above the strip.
        let logo_h = 84.0 * s;
        let logo_w = logo_h * 4.0;
        let logo_x = w * 0.5 - logo_w * 0.5;
        let logo_y = strip_y - logo_h * 0.84;
        if LOGO_LOADED.load(Ordering::Acquire) {
            let _ = o.image_draw_memory(
                LOGO_KEY,
                logo_x,
                logo_y,
                logo_w,
                logo_h,
                [1.0, 1.0, 1.0, a],
                false,
            );
        }

        // 3. Left two-mode rail: VEHICLE | TUNE
        let rail_x = strip_x + strip_w * 0.125;
        let rail_mid_y = strip_y + strip_h * 0.36;
        let rail_gap = 48.0 * s;
        let node_x = rail_x + 16.0 * s;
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

        let rail_scale = o.text_scale(0.0175);
        draw_rail_item(o, "VEHICLE", rail_x, node_x, veh_y, state.mode() == Mode::Vehicle, rail_scale, s, a);
        draw_rail_item(o, "TUNE", rail_x, node_x, tune_y, state.mode() == Mode::Tune, rail_scale, s, a);

        // 4. Carousel region (clipped smoothly between chevrons).
        let car_x = node_x + 56.0 * s;
        let right_hint_w = 215.0 * s;
        let car_w = (strip_x + strip_w - right_hint_w - car_x).max(280.0 * s);
        let car_center_x = car_x + car_w * 0.5;
        let card_center_y = strip_y + strip_h * 0.39;

        let card_base = 122.0 * s;
        let card_active = 148.0 * s;
        let card_pitch = 140.0 * s;

        // Flanking chevrons `<` and `>`
        let chev_col = with_alpha([0.92, 0.95, 1.0, 0.52], a);
        draw_chevron(o, car_x - 20.0 * s, card_center_y, 9.0 * s, false, chev_col, (2.2 * s).max(1.2));
        draw_chevron(o, car_x + car_w + 18.0 * s, card_center_y, 9.0 * s, true, chev_col, (2.2 * s).max(1.2));

        let label_make_scale = o.text_scale(0.0095);
        let label_title_scale = o.text_scale(0.0135);
        let active_make_scale = o.text_scale(0.0110);
        let active_title_scale = o.text_scale(0.0155);

        o.push_clip(car_x - 10.0 * s, strip_y + 6.0 * s, car_w + 20.0 * s, strip_h - 60.0 * s);

        let scroll = state.scroll_pos();
        match state.mode() {
            Mode::Vehicle => {
                let cat = state.active_category();
                let count = cat.vehicles.len();
                let selected = state.selected_index();
                for (i, veh) in cat.vehicles.iter().enumerate() {
                    let offset = i as f32 - scroll;
                    let dist = offset.abs();
                    if dist > 4.2 {
                        continue;
                    }
                    let focus = (1.0 - dist.min(1.0)).powf(1.6);
                    let size = lerp(card_base, card_active, focus);
                    let cx = car_center_x + offset * card_pitch;
                    let x = cx - size * 0.5;
                    let y = card_center_y - size * 0.5;
                    let edge_fade = (1.0 - ((dist - 2.6).max(0.0) / 1.5)).clamp(0.0, 1.0);
                    let card_a = a * edge_fade;
                    if card_a <= 0.01 {
                        continue;
                    }

                    let custom = self.custom_image_path(veh.model).map(str::to_owned);
                    let is_active = i == selected;
                    draw_card(
                        o,
                        x,
                        y,
                        size,
                        focus,
                        is_active,
                        cat.accent_top,
                        cat.accent_bottom,
                        veh.silhouette,
                        custom.as_deref(),
                        veh.make,
                        veh.title,
                        if is_active { active_make_scale } else { label_make_scale },
                        if is_active { active_title_scale } else { label_title_scale },
                        s,
                        card_a,
                    );
                }
                let _ = count;
            }
            Mode::Tune => {
                let selected = state.selected_index();
                let tune_pitch = 200.0 * s;
                for (i, card) in TUNE_CARDS.iter().enumerate() {
                    let offset = i as f32 - scroll;
                    let dist = offset.abs();
                    let focus = (1.0 - dist.min(1.0)).powf(1.6);
                    let size = lerp(card_base * 1.04, card_active * 1.05, focus);
                    let cx = car_center_x + offset * tune_pitch;
                    let x = cx - size * 0.5;
                    let y = card_center_y - size * 0.5;
                    let is_active = i == selected;
                    draw_card(
                        o,
                        x,
                        y,
                        size,
                        focus,
                        is_active,
                        card.accent_top,
                        card.accent_bottom,
                        card.silhouette,
                        None,
                        card.make,
                        card.title,
                        if is_active { active_make_scale } else { label_make_scale },
                        if is_active { active_title_scale } else { label_title_scale },
                        s,
                        a,
                    );
                }
            }
        }
        o.pop_clip();

        // 5. Right-side action hint: (X) SPAWN VEHICLE / (X) APPLY
        let action_label = match state.mode() {
            Mode::Vehicle => "SPAWN VEHICLE",
            Mode::Tune => "APPLY",
        };
        let hint_x = car_x + car_w + 46.0 * s;
        let btn_r = 12.5 * s;
        o.circle(hint_x, card_center_y, btn_r, with_alpha([0.92, 0.94, 0.98, 0.72], a), 0.0);
        let btn_scale = o.text_scale(0.012);
        o.text(
            hint_x,
            card_center_y - 7.5 * s,
            "X",
            btn_scale,
            with_alpha([0.12, 0.14, 0.20, 0.95], a),
            1,
        );
        let hint_scale = o.text_scale(0.0145);
        o.text(
            hint_x + btn_r + 10.0 * s,
            card_center_y - 9.0 * s,
            action_label,
            hint_scale,
            with_alpha([0.96, 0.97, 1.0, 0.85], a),
            0,
        );

        // 6. L1 / R1 category scrubber bar (VEHICLE mode only).
        let bar_y = card_center_y + card_active * 0.5 + 24.0 * s;
        if state.mode() == Mode::Vehicle {
            let track_w = (car_w * 0.44).clamp(240.0 * s, 460.0 * s);
            let track_x = car_center_x - track_w * 0.5;
            let track_h = (3.0 * s).max(2.0);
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
            draw_bumper_badge(o, track_x - 36.0 * s, bar_y + track_h * 0.5, "L1", s, a);
            draw_bumper_badge(o, track_x + track_w + 36.0 * s, bar_y + track_h * 0.5, "R1", s, a);
        }

        // 7. Bottom detail readout (matching photo-1.png hierarchy).
        let title_y = bar_y + 22.0 * s;
        let title_scale = o.text_scale(0.0235);
        let sub1_scale = o.text_scale(0.0145);
        let sub2_scale = o.text_scale(0.0128);

        let (big_title, sub1, sub2) = match state.mode() {
            Mode::Vehicle => {
                let v = state.active_vehicle();
                let cat = state.active_category();
                (
                    v.full_name(),
                    format!("{} • PRESS X TO SPAWN", cat.label),
                    v.subtitle.to_string(),
                )
            }
            Mode::Tune => {
                let t = state.active_tune();
                (
                    t.title.to_string(),
                    "VEHICLE CARE • PRESS X TO APPLY".to_string(),
                    t.subtitle.to_string(),
                )
            }
        };

        o.text(
            car_center_x,
            title_y,
            &big_title,
            title_scale,
            with_alpha([1.0, 1.0, 1.0, 0.98], a),
            1,
        );
        o.text(
            car_center_x,
            title_y + 30.0 * s,
            &sub1,
            sub1_scale,
            with_alpha([0.92, 0.95, 0.99, 0.88], a),
            1,
        );
        if let Some(status) = state.status_text() {
            o.text(
                car_center_x,
                title_y + 52.0 * s,
                status,
                sub2_scale,
                with_alpha([1.0, 0.86, 0.44, 0.98], a),
                1,
            );
        } else {
            o.text(
                car_center_x,
                title_y + 52.0 * s,
                &sub2,
                sub2_scale,
                with_alpha([0.82, 0.87, 0.94, 0.78], a),
                1,
            );
        }
    }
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
        o.circle(node_x, y, 8.5 * s, with_alpha([1.0, 1.0, 1.0, 0.92], a), (1.8 * s).max(1.0));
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
    let x = cx - bw * 0.5;
    let y = cy - bh * 0.5;
    o.rect(x, y, bw, bh, with_alpha([0.94, 0.96, 0.99, 0.84], a), 5.0 * s);
    let sc = o.text_scale(0.0108);
    o.text(cx, cy - 7.0 * s, label, sc, with_alpha([0.12, 0.14, 0.20, 0.95], a), 1);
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

#[allow(clippy::too_many_arguments)]
fn draw_card(
    o: &Overlay,
    x: f32,
    y: f32,
    size: f32,
    focus: f32,
    is_active: bool,
    accent_top: [f32; 4],
    accent_bottom: [f32; 4],
    silhouette: Silhouette,
    custom_image: Option<&str>,
    make: &str,
    title: &str,
    make_scale: f32,
    title_scale: f32,
    s: f32,
    a: f32,
) {
    let r = 12.0 * s;
    // Active Vice pink-to-gold gradient halo matching photo-1.png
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

    // Active card swaps to vibrant Vice magenta -> sunset gold fill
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

    // Top subtle glossy sheen strip.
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

    // Optional user-supplied image; fallback to sleek vector silhouette.
    let img_pad = size * 0.09;
    let img_w = size - img_pad * 2.0;
    let img_h = size * 0.56;
    let drew_custom = custom_image
        .map(|p| o.image(p, x + img_pad, y + size * 0.09, img_w, img_h, [1.0, 1.0, 1.0, a]))
        .unwrap_or(false);
    if !drew_custom {
        draw_silhouette(
            o,
            silhouette,
            x + size * 0.5,
            y + size * 0.41,
            size * 0.62,
            with_alpha([1.0, 1.0, 1.0, if is_active { 0.96 } else { 0.84 }], a),
        );
    }

    // Double highlight border on active card (white inner + warm gold outer).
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

    // Card labels (make small + model bold).
    let cx = x + size * 0.5;
    o.text(
        cx,
        y + size - 36.0 * s,
        make,
        make_scale,
        with_alpha([0.92, 0.95, 1.0, 0.86], a),
        1,
    );
    let shown_title = truncate_label(title, 14);
    o.text(
        cx,
        y + size - 21.0 * s,
        shown_title,
        title_scale,
        with_alpha([1.0, 1.0, 1.0, 0.98], a),
        1,
    );
}

fn truncate_label(s: &str, max: usize) -> &str {
    if s.len() <= max {
        s
    } else {
        &s[..max]
    }
}

/// Crisp minimalist vector silhouettes drawn directly on the overlay surface.
fn draw_silhouette(o: &Overlay, kind: Silhouette, cx: f32, cy: f32, w: f32, col: [f32; 4]) {
    let shadow = [0.0, 0.0, 0.0, col[3] * 0.28];
    let hw = w * 0.5;
    match kind {
        Silhouette::Super | Silhouette::Sports | Silhouette::Classic | Silhouette::Muscle => {
            let h = w * if matches!(kind, Silhouette::Muscle) { 0.26 } else { 0.22 };
            let base_y = cy + h * 0.55;
            // Ground shadow
            o.rect(cx - hw * 0.95, base_y + h * 0.12, w * 0.95, h * 0.18, shadow, h * 0.09);
            // Lower body
            o.rect(cx - hw, base_y - h * 0.45, w, h * 0.55, col, h * 0.20);
            // Low slung cabin profile
            let roof_l = match kind {
                Silhouette::Super => cx - hw * 0.42,
                Silhouette::Muscle => cx - hw * 0.50,
                _ => cx - hw * 0.36,
            };
            let roof_r = match kind {
                Silhouette::Super => cx + hw * 0.32,
                Silhouette::Muscle => cx + hw * 0.28,
                _ => cx + hw * 0.26,
            };
            o.triangle(roof_l - w * 0.14, base_y - h * 0.42, roof_l, base_y - h * 1.05, roof_r, base_y - h * 1.05, col);
            o.triangle(roof_l - w * 0.14, base_y - h * 0.42, roof_r, base_y - h * 1.05, roof_r + w * 0.22, base_y - h * 0.42, col);
            // Wheel arches
            let wr = h * 0.42;
            o.circle(cx - hw * 0.56, base_y + h * 0.02, wr * 1.15, shadow, 0.0);
            o.circle(cx + hw * 0.54, base_y + h * 0.02, wr * 1.15, shadow, 0.0);
            o.circle(cx - hw * 0.56, base_y + h * 0.02, wr * 0.62, col, 0.0);
            o.circle(cx + hw * 0.54, base_y + h * 0.02, wr * 0.62, col, 0.0);
        }
        Silhouette::Sedan | Silhouette::Suv => {
            let h = w * if matches!(kind, Silhouette::Suv) { 0.36 } else { 0.29 };
            let base_y = cy + h * 0.42;
            o.rect(cx - hw * 0.94, base_y + h * 0.12, w * 0.94, h * 0.15, shadow, h * 0.08);
            o.rect(cx - hw, base_y - h * 0.44, w, h * 0.52, col, h * 0.16);
            let cab_w = if matches!(kind, Silhouette::Suv) { w * 0.68 } else { w * 0.56 };
            o.rect(cx - cab_w * 0.52, base_y - h * 0.96, cab_w, h * 0.56, col, h * 0.18);
            let wr = h * 0.32;
            o.circle(cx - hw * 0.55, base_y + h * 0.04, wr * 1.18, shadow, 0.0);
            o.circle(cx + hw * 0.55, base_y + h * 0.04, wr * 1.18, shadow, 0.0);
            o.circle(cx - hw * 0.55, base_y + h * 0.04, wr * 0.60, col, 0.0);
            o.circle(cx + hw * 0.55, base_y + h * 0.04, wr * 0.60, col, 0.0);
        }
        Silhouette::Bike => {
            let r = w * 0.21;
            let wy = cy + r * 0.55;
            o.circle(cx - hw * 0.56, wy, r, col, (w * 0.075).max(2.0));
            o.circle(cx + hw * 0.56, wy, r, col, (w * 0.075).max(2.0));
            o.line(cx - hw * 0.56, wy, cx, wy - r * 1.25, col, (w * 0.09).max(2.5));
            o.line(cx, wy - r * 1.25, cx + hw * 0.56, wy, col, (w * 0.08).max(2.2));
            o.line(cx - hw * 0.18, wy - r * 0.95, cx + hw * 0.36, wy - r * 1.45, col, (w * 0.10).max(2.5));
        }
        Silhouette::Heli => {
            let t = (w * 0.06).max(2.0);
            o.line(cx - hw * 0.95, cy - w * 0.26, cx + hw * 0.72, cy - w * 0.26, col, t);
            o.line(cx - hw * 0.12, cy - w * 0.26, cx - hw * 0.12, cy - w * 0.08, col, t);
            o.rect(cx - hw * 0.55, cy - w * 0.08, w * 0.68, w * 0.26, col, w * 0.12);
            o.line(cx + hw * 0.08, cy + w * 0.02, cx + hw * 0.90, cy - w * 0.06, col, t * 1.2);
            o.line(cx - hw * 0.56, cy + w * 0.26, cx + hw * 0.14, cy + w * 0.26, col, t);
            o.line(cx - hw * 0.34, cy + w * 0.16, cx - hw * 0.34, cy + w * 0.26, col, t);
            o.line(cx - hw * 0.02, cy + w * 0.16, cx - hw * 0.02, cy + w * 0.26, col, t);
        }
        Silhouette::Plane => {
            o.rect(cx - hw * 0.92, cy - w * 0.07, w * 1.84, w * 0.14, col, w * 0.07);
            o.triangle(cx - hw * 0.18, cy - w * 0.04, cx + hw * 0.26, cy - w * 0.04, cx + hw * 0.06, cy - w * 0.38, col);
            o.triangle(cx + hw * 0.52, cy - w * 0.04, cx + hw * 0.92, cy - w * 0.04, cx + hw * 0.88, cy - w * 0.28, col);
            o.triangle(cx - hw * 0.92, cy, cx - hw * 0.64, cy - w * 0.09, cx - hw * 0.64, cy + w * 0.09, col);
        }
        Silhouette::Boat => {
            let hull_y = cy + w * 0.08;
            o.triangle(cx - hw, hull_y - w * 0.08, cx + hw, hull_y - w * 0.06, cx + hw * 0.72, hull_y + w * 0.16, col);
            o.triangle(cx - hw, hull_y - w * 0.08, cx + hw * 0.72, hull_y + w * 0.16, cx - hw * 0.68, hull_y + w * 0.16, col);
            o.triangle(cx - hw * 0.38, hull_y - w * 0.08, cx + hw * 0.08, hull_y - w * 0.28, cx + hw * 0.42, hull_y - w * 0.08, col);
            o.line(cx - hw * 0.88, hull_y + w * 0.24, cx + hw * 0.88, hull_y + w * 0.24, with_alpha(col, 0.55), (w * 0.04).max(1.5));
        }
        Silhouette::Wrench => {
            let t = (w * 0.16).max(4.5);
            // Diagonal handle shaft
            o.line(cx - hw * 0.56, cy + hw * 0.50, cx + hw * 0.28, cy - hw * 0.34, col, t);
            // Open C-jaw formed by two crisp angled prongs (transparent inside)
            let jx = cx + hw * 0.26;
            let jy = cy - hw * 0.32;
            o.line(jx - hw * 0.10, jy - hw * 0.10, jx + hw * 0.28, jy - hw * 0.38, col, t * 0.72);
            o.line(jx + hw * 0.10, jy + hw * 0.10, jx + hw * 0.42, jy - hw * 0.20, col, t * 0.72);
            o.line(jx - hw * 0.12, jy - hw * 0.12, jx + hw * 0.12, jy + hw * 0.12, col, t * 0.90);
            // Rounded pommel cap
            o.circle(cx - hw * 0.56, cy + hw * 0.50, w * 0.10, col, 0.0);
        }
        Silhouette::Droplet => {
            let r = w * 0.28;
            let base_y = cy + r * 0.42;
            o.circle(cx, base_y, r, col, 0.0);
            o.triangle(cx - r * 0.94, base_y - r * 0.18, cx + r * 0.94, base_y - r * 0.18, cx, cy - r * 1.48, col);
            o.circle(cx - r * 0.34, base_y - r * 0.08, r * 0.22, with_alpha([1.0, 1.0, 1.0, 0.45], col[3]), 0.0);
        }
    }
}
