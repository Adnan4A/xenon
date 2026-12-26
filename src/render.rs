//! Top-anchored carousel panel renderer.
//!
//! Layout, top to bottom: logo + VEHICLE/TUNE mode pills + action hint,
//! a labeled category tab row (L1/R1), the vehicle picture carousel, and
//! a readout of the selected vehicle. Cards show the game's own vehicle
//! pictures (see `pictures.rs`) full-bleed on a dark card; the category
//! color appears only on its tab and thin accents, never as a card fill,
//! so every vehicle reads apart at a glance. The panel sits at the top
//! of the screen and leaves the game visible underneath.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};

use pengvin_mod::overlay::Overlay;

use crate::catalog::{CATEGORIES, Mode, TUNE_CARDS};
use crate::pictures::PictureService;
use crate::state::UiState;

const LOGO_PNG: &[u8] = include_bytes!("../assets/xenon_logo.png");
const LOGO_KEY: u64 = 0x5845_4E4F_4E5F_4C4F; // "XENON_LO"
/// Picture canvases kept on the GPU; the carousel shows ~6 at a time.
const MAX_CANVASES: usize = 28;

static LOGO_LOADED: AtomicBool = AtomicBool::new(false);

fn with_alpha(c: [f32; 4], a: f32) -> [f32; 4] {
    [c[0], c[1], c[2], (c[3] * a).clamp(0.0, 1.0)]
}

/// Offset of card `i` from the carousel center, wrapped so the row is
/// endless: at the first card the last ones sit on the left, and stepping
/// past either end slides one step instead of rewinding.
fn wrapped_offset(i: usize, scroll: f32, len: usize) -> f32 {
    let len = len as f32;
    (i as f32 - scroll + len * 0.5).rem_euclid(len) - len * 0.5
}

struct CanvasEntry {
    id: u32,
    last_used: u64,
}

/// Font scales for one frame, computed once (measuring is not free).
struct Fonts {
    small: f32, // 11px at 1080p
    label: f32, // 12.5px
    body: f32,  // 14px
    title: f32, // 17px
    big: f32,   // 24px
    px_small: f32,
    px_label: f32,
    px_body: f32,
    px_big: f32,
}

impl Fonts {
    fn new(o: &Overlay, s: f32) -> Self {
        let px = |n: f32| n * s;
        let scale = |n: f32| o.text_scale(px(n) / o.height);
        Self {
            small: scale(11.0),
            label: scale(12.5),
            body: scale(14.0),
            title: scale(17.0),
            big: scale(24.0),
            px_small: px(11.0),
            px_label: px(12.5),
            px_body: px(14.0),
            px_big: px(24.0),
        }
    }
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

    pub fn draw(&mut self, o: &Overlay, state: &UiState) {
        let a = state.open_anim();
        if a <= 0.005 || o.width <= 1.0 || o.height <= 1.0 {
            return;
        }
        self.frame += 1;
        self.pictures.poll();

        let (w, h) = (o.width, o.height);
        let s = (h / 1080.0).clamp(0.55, 2.0);
        let fonts = Fonts::new(o, s);

        // Panel geometry: anchored to the top, never centered.
        let panel_w = (w * 0.94).min(1780.0 * s);
        let panel_x = (w - panel_w) * 0.5;
        let pad = 20.0 * s;
        let header_h = 42.0 * s;
        let tabs_h = 34.0 * s;
        let gap = 9.0 * s;
        let card_w = ((panel_w - pad * 2.0) / 5.35).clamp(150.0 * s, 300.0 * s);
        let photo_h = card_w * 0.5; // game pictures are 512x256
        let label_h = 42.0 * s;
        let card_h = photo_h + label_h;
        let readout_h = 50.0 * s;
        let panel_h = pad + header_h + gap + tabs_h + gap + card_h + gap + readout_h + pad * 0.6;
        // Slides down from the top edge as it opens.
        let panel_y = 16.0 * s - (1.0 - a) * 30.0 * s;

        let accent = match state.mode() {
            Mode::Vehicle => state.active_category().accent,
            Mode::Tune => state.active_tune().accent,
        };

        // Panel: near-black, one border, category hairline on top.
        o.rect(
            panel_x,
            panel_y,
            panel_w,
            panel_h,
            with_alpha([0.035, 0.045, 0.07, 0.90], a),
            16.0 * s,
        );
        o.outline(
            panel_x,
            panel_y,
            panel_w,
            panel_h,
            with_alpha([1.0, 1.0, 1.0, 0.16], a),
            16.0 * s,
            (1.2 * s).max(1.0),
        );
        o.rect(
            panel_x + 16.0 * s,
            panel_y,
            panel_w - 32.0 * s,
            (3.0 * s).max(2.0),
            with_alpha(accent, a),
            0.0,
        );

        let inner_x = panel_x + pad;
        let inner_w = panel_w - pad * 2.0;
        let header_y = panel_y + pad;

        // Header: logo, mode pills, action hint.
        if !LOGO_LOADED.load(Ordering::Acquire) && o.image_load_memory(LOGO_KEY, LOGO_PNG).is_some()
        {
            LOGO_LOADED.store(true, Ordering::Release);
        }
        let logo_h = 34.0 * s;
        let logo_w = logo_h * 4.0;
        if LOGO_LOADED.load(Ordering::Acquire) {
            let _ = o.image_draw_memory(
                LOGO_KEY,
                inner_x,
                header_y + (header_h - logo_h) * 0.5,
                logo_w,
                logo_h,
                [1.0, 1.0, 1.0, a],
                false,
            );
        }
        let pill_y = header_y + (header_h - 32.0 * s) * 0.5;
        let mut pill_x = inner_x + logo_w + 22.0 * s;
        for (mode, label, pill_w) in [
            (Mode::Vehicle, "VEHICLE", 108.0 * s),
            (Mode::Tune, "TUNE", 78.0 * s),
        ] {
            draw_pill(
                o,
                pill_x,
                pill_y,
                pill_w,
                32.0 * s,
                label,
                state.mode() == mode,
                &fonts,
                s,
                a,
            );
            pill_x += pill_w + 8.0 * s;
        }

        let action = match state.mode() {
            Mode::Vehicle => "SPAWN VEHICLE",
            Mode::Tune => "APPLY",
        };
        let (action_w, _) = o.measure(action, fonts.body);
        let hint_w = 30.0 * s + action_w + 18.0 * s;
        let hint_x = inner_x + inner_w - hint_w;
        let hint_cy = header_y + header_h * 0.5;
        o.circle(
            hint_x + 13.0 * s,
            hint_cy,
            13.0 * s,
            with_alpha([0.95, 0.96, 0.99, 0.95], a),
            0.0,
        );
        o.text(
            hint_x + 13.0 * s,
            hint_cy - fonts.px_body * 0.5,
            "X",
            fonts.body,
            with_alpha([0.08, 0.09, 0.13, 1.0], a),
            1,
        );
        o.text(
            hint_x + 34.0 * s,
            hint_cy - fonts.px_body * 0.5,
            action,
            fonts.body,
            with_alpha([0.96, 0.97, 1.0, 0.95], a),
            0,
        );
        // Position in the category, left of the action hint.
        if state.mode() == Mode::Vehicle {
            let pos = format!(
                "{} / {}",
                state.selected_index() + 1,
                state.active_category().vehicles.len()
            );
            o.text(
                hint_x - 16.0 * s,
                hint_cy - fonts.px_label * 0.5,
                &pos,
                fonts.label,
                with_alpha([0.75, 0.79, 0.87, 0.85], a),
                2,
            );
        }

        // Category tabs: every category named, the active one filled with
        // its color. This row is the category selector — L1/R1 move it.
        let tabs_y = header_y + header_h + gap;
        let badge_w = 40.0 * s;
        let badge_alpha = if state.mode() == Mode::Vehicle {
            a
        } else {
            a * 0.4
        };
        draw_badge(
            o,
            inner_x,
            tabs_y,
            badge_w,
            tabs_h,
            "L1",
            &fonts,
            s,
            badge_alpha,
        );
        draw_badge(
            o,
            inner_x + inner_w - badge_w,
            tabs_y,
            badge_w,
            tabs_h,
            "R1",
            &fonts,
            s,
            badge_alpha,
        );
        let tabs_x = inner_x + badge_w + 8.0 * s;
        let tabs_w = inner_w - (badge_w + 8.0 * s) * 2.0;
        let tab_w = tabs_w / CATEGORIES.len() as f32;
        let in_vehicle = state.mode() == Mode::Vehicle;
        for (i, cat) in CATEGORIES.iter().enumerate() {
            let x = tabs_x + tab_w * i as f32;
            let active = in_vehicle && i == state.category_index();
            let dim = if in_vehicle { 1.0 } else { 0.4 };
            if active {
                o.rect(
                    x + 2.0 * s,
                    tabs_y,
                    tab_w - 4.0 * s,
                    tabs_h,
                    with_alpha(cat.accent, a),
                    8.0 * s,
                );
            } else {
                o.rect(
                    x + 2.0 * s,
                    tabs_y,
                    tab_w - 4.0 * s,
                    tabs_h,
                    with_alpha([1.0, 1.0, 1.0, 0.06 * dim], a),
                    8.0 * s,
                );
            }
            let scale = fit_scale(o, cat.short_label, fonts.label, tab_w - 10.0 * s);
            o.text(
                x + tab_w * 0.5,
                tabs_y + (tabs_h - fonts.px_label) * 0.5,
                cat.short_label,
                scale,
                with_alpha(
                    if active {
                        [1.0, 1.0, 1.0, 1.0]
                    } else {
                        [0.78, 0.82, 0.90, 0.85 * dim]
                    },
                    a,
                ),
                1,
            );
        }

        // Carousel.
        let cards_y = tabs_y + tabs_h + gap;
        let center_x = panel_x + panel_w * 0.5;
        let pitch = card_w + 14.0 * s;
        // Category switch: the row slides in from the direction pressed.
        let cat_anim = state.category_anim();
        let slide = (1.0 - cat_anim) * 26.0 * s * state.category_dir() as f32;
        let row_alpha = a * (0.35 + 0.65 * cat_anim);

        o.push_clip(
            inner_x - 4.0 * s,
            cards_y - 10.0 * s,
            inner_w + 8.0 * s,
            card_h + 20.0 * s,
        );
        match state.mode() {
            Mode::Vehicle => {
                let cat = state.active_category();
                let len = cat.vehicles.len();
                let mut order: Vec<usize> = (0..len).collect();
                order.sort_by(|&x, &y| {
                    wrapped_offset(x, state.scroll_pos(), len)
                        .abs()
                        .total_cmp(&wrapped_offset(y, state.scroll_pos(), len).abs())
                });
                for i in order {
                    self.pictures.request(cat.vehicles[i].model);
                }
                for step in [-1isize, 1] {
                    let idx = (state.category_index() as isize + step)
                        .rem_euclid(CATEGORIES.len() as isize)
                        as usize;
                    for veh in CATEGORIES[idx].vehicles.iter().take(3) {
                        self.pictures.request(veh.model);
                    }
                }
                for (i, veh) in cat.vehicles.iter().enumerate() {
                    let offset = wrapped_offset(i, state.scroll_pos(), len);
                    if offset.abs() > 3.4 {
                        continue;
                    }
                    let focus = (1.0 - offset.abs().min(1.0)).powf(1.5);
                    let cx = center_x + offset * pitch + slide;
                    let edge = (1.0 - ((offset.abs() - 2.55).max(0.0) / 0.8)).clamp(0.0, 1.0);
                    self.draw_vehicle_card(
                        o,
                        veh,
                        cat.accent,
                        cx,
                        cards_y,
                        card_w,
                        photo_h,
                        label_h,
                        focus,
                        i == state.selected_index(),
                        &fonts,
                        s,
                        row_alpha * edge,
                    );
                }
            }
            Mode::Tune => {
                for (i, card) in TUNE_CARDS.iter().enumerate() {
                    let cx = center_x + (i as f32 - 0.5) * pitch;
                    let active = i == state.selected_index();
                    draw_tune_card(
                        o,
                        card.title,
                        card.make,
                        card.subtitle,
                        card.accent,
                        cx,
                        cards_y,
                        card_w,
                        photo_h,
                        label_h,
                        active,
                        &fonts,
                        s,
                        a,
                    );
                }
            }
        }
        o.pop_clip();

        // Readout: selected vehicle, its spec or a status, and the keys.
        let readout_y = cards_y + card_h + gap;
        let (name, detail) = match state.mode() {
            Mode::Vehicle => {
                let v = state.active_vehicle();
                // Subtitle only: the tab row already names the category.
                (v.full_name(), v.subtitle.to_string())
            }
            Mode::Tune => {
                let t = state.active_tune();
                (
                    t.title.to_string(),
                    "APPLIES TO YOUR CURRENT VEHICLE".to_string(),
                )
            }
        };
        let name_scale = fit_scale(o, &name, fonts.big, inner_w * 0.52);
        o.text(
            inner_x,
            readout_y + 2.0 * s,
            &name,
            name_scale,
            with_alpha([1.0, 1.0, 1.0, 0.98], a),
            0,
        );
        let (detail_text, detail_col) = match state.status_text() {
            Some(status) => (status.to_string(), [1.0, 0.84, 0.42, 0.98]),
            None => (detail, [0.78, 0.82, 0.90, 0.9]),
        };
        let detail_scale = fit_scale(o, &detail_text, fonts.label, inner_w * 0.52);
        o.text(
            inner_x,
            readout_y + fonts.px_big + 6.0 * s,
            &detail_text,
            detail_scale,
            with_alpha(detail_col, a),
            0,
        );
        let keys = match state.mode() {
            Mode::Vehicle => "D-PAD BROWSE   B CLOSE",
            Mode::Tune => "D-PAD CHOOSE   B CLOSE",
        };
        let keys_scale = fit_scale(o, keys, fonts.small, inner_w * 0.44);
        o.text(
            inner_x + inner_w,
            readout_y + readout_h - fonts.px_small - 2.0 * s,
            keys,
            keys_scale,
            with_alpha([0.62, 0.67, 0.76, 0.85], a),
            2,
        );
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_vehicle_card(
        &mut self,
        o: &Overlay,
        veh: &crate::catalog::HighEndVehicle,
        accent: [f32; 4],
        cx: f32,
        y: f32,
        card_w: f32,
        photo_h: f32,
        label_h: f32,
        focus: f32,
        active: bool,
        fonts: &Fonts,
        s: f32,
        a: f32,
    ) {
        if a <= 0.01 {
            return;
        }
        let scale = 1.0 + 0.045 * focus;
        let w = card_w * scale;
        let ph = photo_h * scale;
        let lh = label_h * scale;
        let x = cx - w * 0.5;
        let top = y - (ph + lh - photo_h - label_h) * 0.5;
        let r = 5.0 * s;

        // Card body and label band.
        o.rect(
            x,
            top,
            w,
            ph + lh,
            with_alpha([0.05, 0.06, 0.09, 0.97], a),
            r,
        );
        // The game's own picture, full-bleed. Inactive cards dim a little
        // so the selected one stands out without washing the photo out.
        let canvas = self.picture_canvas(o, veh.model);
        match canvas {
            Some(id) => {
                let dim = 0.74 + 0.26 * focus;
                let _ = o.canvas_draw(id, x, top, w, ph, [dim, dim, dim, a]);
            }
            None => {
                let custom = if self.pictures.is_missing(veh.model) {
                    self.custom_image_path(veh.model)
                } else {
                    None
                };
                let drew_custom = custom
                    .as_deref()
                    .map(|p| o.image(p, x, top, w, ph, [1.0, 1.0, 1.0, a]))
                    .unwrap_or(false);
                if !drew_custom {
                    // No fake art and no repeated name (the label band
                    // below has it): a plain plate saying why.
                    o.rect(x, top, w, ph, with_alpha([0.09, 0.11, 0.16, 0.97], a), r);
                    let why = if self.pictures.is_missing(veh.model) {
                        "NO PICTURE IN GAME FILES"
                    } else {
                        "LOADING PICTURE"
                    };
                    o.text(
                        cx,
                        top + ph * 0.5 - fonts.px_small * 0.5,
                        why,
                        fonts.small,
                        with_alpha([0.60, 0.65, 0.75, 0.9], a),
                        1,
                    );
                }
            }
        }
        // Square off the photo's bottom corners over the label band.
        o.rect(
            x,
            top + ph - r,
            w,
            r,
            with_alpha([0.05, 0.06, 0.09, 0.97], a),
            0.0,
        );

        // Make + model, left-aligned, sized to fit (never truncated).
        let text_x = x + 12.0 * s;
        o.text(
            text_x,
            top + ph + 5.0 * s,
            veh.make,
            fonts.small,
            with_alpha(accent, a * 0.95),
            0,
        );
        let title_scale = fit_scale(o, veh.title, fonts.title, w - 24.0 * s);
        o.text(
            text_x,
            top + ph + 5.0 * s + fonts.px_small + 2.0 * s,
            veh.title,
            title_scale,
            with_alpha([1.0, 1.0, 1.0, 0.98], a),
            0,
        );

        // Selection: white border + category bar. Nothing else changes,
        // so the picture itself is what differs between cards.
        if active {
            o.outline(
                x - 1.5 * s,
                top - 1.5 * s,
                w + 3.0 * s,
                ph + lh + 3.0 * s,
                with_alpha([1.0, 1.0, 1.0, 0.98], a),
                r + 1.5 * s,
                (2.6 * s).max(1.5),
            );
            o.rect(
                x + 10.0 * s,
                top + ph + lh - (4.0 * s).max(2.5),
                w - 20.0 * s,
                (4.0 * s).max(2.5),
                with_alpha(accent, a),
                0.0,
            );
        } else {
            o.outline(
                x,
                top,
                w,
                ph + lh,
                with_alpha([1.0, 1.0, 1.0, 0.14], a),
                r,
                (1.2 * s).max(1.0),
            );
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_tune_card(
    o: &Overlay,
    title: &str,
    make: &str,
    subtitle: &str,
    accent: [f32; 4],
    cx: f32,
    y: f32,
    card_w: f32,
    photo_h: f32,
    label_h: f32,
    active: bool,
    fonts: &Fonts,
    s: f32,
    a: f32,
) {
    let scale = if active { 1.045 } else { 1.0 };
    let w = card_w * scale;
    let ph = photo_h * scale;
    let lh = label_h * scale;
    let x = cx - w * 0.5;
    let top = y - (ph + lh - photo_h - label_h) * 0.5;
    let r = 5.0 * s;
    let dim = if active { 1.0 } else { 0.72 };

    o.rect(
        x,
        top,
        w,
        ph + lh,
        with_alpha([0.07, 0.09, 0.13, 0.97], a),
        r,
    );
    o.rect(
        x,
        top,
        w,
        (5.0 * s).max(3.0),
        with_alpha(accent, a * dim),
        0.0,
    );
    // Typographic card: the action is the art.
    let big = title.strip_prefix("CAR ").unwrap_or(title);
    let big_scale = fit_scale(o, big, fonts.big * 1.5, w - 24.0 * s);
    o.text(
        cx,
        top + ph * 0.5 - fonts.px_big * 0.75,
        big,
        big_scale,
        with_alpha([1.0, 1.0, 1.0, 0.98 * dim], a),
        1,
    );
    o.text(
        x + 12.0 * s,
        top + ph + 5.0 * s,
        make,
        fonts.small,
        with_alpha(accent, a * dim),
        0,
    );
    let subtitle_scale = fit_scale(o, subtitle, fonts.title, w - 24.0 * s);
    o.text(
        x + 12.0 * s,
        top + ph + 5.0 * s + fonts.px_small + 2.0 * s,
        subtitle,
        subtitle_scale,
        with_alpha([1.0, 1.0, 1.0, 0.98 * dim], a),
        0,
    );
    if active {
        o.outline(
            x - 1.5 * s,
            top - 1.5 * s,
            w + 3.0 * s,
            ph + lh + 3.0 * s,
            with_alpha([1.0, 1.0, 1.0, 0.98], a),
            r + 1.5 * s,
            (2.6 * s).max(1.5),
        );
    } else {
        o.outline(
            x,
            top,
            w,
            ph + lh,
            with_alpha([1.0, 1.0, 1.0, 0.14], a),
            r,
            (1.2 * s).max(1.0),
        );
    }
}

#[allow(clippy::too_many_arguments)]
fn draw_pill(
    o: &Overlay,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    active: bool,
    fonts: &Fonts,
    s: f32,
    a: f32,
) {
    if active {
        o.rect(x, y, w, h, with_alpha([0.96, 0.97, 0.99, 0.97], a), h * 0.5);
    } else {
        o.outline(
            x,
            y,
            w,
            h,
            with_alpha([1.0, 1.0, 1.0, 0.28], a),
            h * 0.5,
            (1.2 * s).max(1.0),
        );
    }
    o.text(
        x + w * 0.5,
        y + (h - fonts.px_label) * 0.5,
        label,
        fonts.label,
        with_alpha(
            if active {
                [0.08, 0.09, 0.13, 1.0]
            } else {
                [0.80, 0.84, 0.91, 0.9]
            },
            a,
        ),
        1,
    );
}

#[allow(clippy::too_many_arguments)]
fn draw_badge(
    o: &Overlay,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    label: &str,
    fonts: &Fonts,
    s: f32,
    a: f32,
) {
    o.rect(x, y, w, h, with_alpha([0.94, 0.96, 0.99, 0.92], a), 8.0 * s);
    o.text(
        x + w * 0.5,
        y + (h - fonts.px_label) * 0.5,
        label,
        fonts.label,
        with_alpha([0.08, 0.09, 0.13, 1.0], a),
        1,
    );
}

#[cfg(test)]
mod tests {
    use super::wrapped_offset;

    #[test]
    fn carousel_offsets_wrap_at_both_ends() {
        // First card selected: the last card sits one step to its left.
        assert_eq!(wrapped_offset(0, 0.0, 6), 0.0);
        assert_eq!(wrapped_offset(5, 0.0, 6), -1.0);
        assert_eq!(wrapped_offset(1, 0.0, 6), 1.0);
        // Mid-animation past the end (scroll 5.5 of 6): card 0 is half a
        // step right of center, card 5 half a step left.
        assert_eq!(wrapped_offset(0, 5.5, 6), 0.5);
        assert_eq!(wrapped_offset(5, 5.5, 6), -0.5);
        // Mid-animation before the start.
        assert_eq!(wrapped_offset(5, -0.5, 6), -0.5);
        assert_eq!(wrapped_offset(0, -0.5, 6), 0.5);
    }
}
