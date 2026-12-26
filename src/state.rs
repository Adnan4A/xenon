//! Pure UI and carousel navigation state machine (no host dependencies).

use crate::catalog::{CATEGORIES, CategoryDef, HighEndVehicle, Mode, TUNE_CARDS, TuneAction, TuneCard};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PendingCommand {
    Spawn {
        model: &'static str,
        name: String,
        key: u64,
    },
    Tune(TuneAction),
}

pub struct UiState {
    open: bool,
    mode: Mode,
    category_index: usize,
    vehicle_index: usize,
    tune_index: usize,
    scroll_pos: f32,
    open_anim: f32,
    status: Option<(String, f64)>,
}

impl Default for UiState {
    fn default() -> Self {
        Self::new()
    }
}

impl UiState {
    pub fn new() -> Self {
        Self {
            open: false,
            mode: Mode::Vehicle,
            category_index: 0,
            vehicle_index: 0,
            tune_index: 0,
            scroll_pos: 0.0,
            open_anim: 0.0,
            status: None,
        }
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    pub fn toggle(&mut self) {
        self.open = !self.open;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn set_mode(&mut self, mode: Mode) {
        if self.mode != mode {
            self.mode = mode;
            self.scroll_pos = self.selected_index() as f32;
        }
    }

    pub fn toggle_mode(&mut self) {
        let next = match self.mode {
            Mode::Vehicle => Mode::Tune,
            Mode::Tune => Mode::Vehicle,
        };
        self.set_mode(next);
    }

    #[cfg(test)]
    pub fn category_index(&self) -> usize {
        self.category_index
    }

    pub fn active_category(&self) -> &'static CategoryDef {
        &CATEGORIES[self.category_index]
    }

    pub fn selected_index(&self) -> usize {
        match self.mode {
            Mode::Vehicle => self.vehicle_index,
            Mode::Tune => self.tune_index,
        }
    }

    pub fn active_len(&self) -> usize {
        match self.mode {
            Mode::Vehicle => self.active_category().vehicles.len(),
            Mode::Tune => TUNE_CARDS.len(),
        }
    }

    pub fn active_vehicle(&self) -> &'static HighEndVehicle {
        let list = self.active_category().vehicles;
        &list[self.vehicle_index.min(list.len() - 1)]
    }

    pub fn active_tune(&self) -> &'static TuneCard {
        &TUNE_CARDS[self.tune_index.min(TUNE_CARDS.len() - 1)]
    }

    pub fn step_card(&mut self, delta: i32) {
        let len = self.active_len() as i32;
        if len <= 0 {
            return;
        }
        let cur = self.selected_index() as i32;
        let next = (cur + delta).rem_euclid(len) as usize;
        match self.mode {
            Mode::Vehicle => self.vehicle_index = next,
            Mode::Tune => self.tune_index = next,
        }
    }

    pub fn step_category(&mut self, delta: i32) {
        if self.mode != Mode::Vehicle {
            return;
        }
        let len = CATEGORIES.len() as i32;
        self.category_index = (self.category_index as i32 + delta).rem_euclid(len) as usize;
        self.vehicle_index = 0;
        self.scroll_pos = 0.0;
    }

    pub fn category_progress(&self) -> f32 {
        if CATEGORIES.len() <= 1 {
            return 0.0;
        }
        self.category_index as f32 / (CATEGORIES.len() - 1) as f32
    }

    pub fn activate(&self) -> PendingCommand {
        match self.mode {
            Mode::Vehicle => {
                let v = self.active_vehicle();
                PendingCommand::Spawn {
                    model: v.model,
                    name: v.full_name(),
                    key: v.key,
                }
            }
            Mode::Tune => PendingCommand::Tune(self.active_tune().action),
        }
    }

    pub fn set_status(&mut self, message: impl Into<String>, duration_secs: f64) {
        self.status = Some((message.into(), duration_secs.max(0.0)));
    }

    pub fn status_text(&self) -> Option<&str> {
        self.status.as_ref().map(|(s, _)| s.as_str())
    }

    pub fn scroll_pos(&self) -> f32 {
        self.scroll_pos
    }

    pub fn open_anim(&self) -> f32 {
        self.open_anim
    }

    pub fn advance(&mut self, dt: f64) {
        let dt = dt.clamp(0.0, 0.1);
        let target_open = if self.open { 1.0 } else { 0.0 };
        let open_rate = (dt * 12.0) as f32;
        self.open_anim += (target_open - self.open_anim) * open_rate.min(1.0);
        if (self.open_anim - target_open).abs() < 0.002 {
            self.open_anim = target_open;
        }

        let target_scroll = self.selected_index() as f32;
        let scroll_rate = (dt * 14.0) as f32;
        self.scroll_pos += (target_scroll - self.scroll_pos) * scroll_rate.min(1.0);
        if (self.scroll_pos - target_scroll).abs() < 0.002 {
            self.scroll_pos = target_scroll;
        }

        if let Some((_, rem)) = self.status.as_mut() {
            *rem -= dt;
            if *rem <= 0.0 {
                self.status = None;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn card_navigation_wraps_cleanly() {
        let mut s = UiState::new();
        let len = s.active_category().vehicles.len();
        s.step_card(-1);
        assert_eq!(s.selected_index(), len - 1);
        s.step_card(1);
        assert_eq!(s.selected_index(), 0);
    }

    #[test]
    fn category_navigation_wraps_and_resets_card_index() {
        let mut s = UiState::new();
        s.step_card(3);
        s.step_category(-1);
        assert_eq!(s.category_index(), CATEGORIES.len() - 1);
        assert_eq!(s.selected_index(), 0);
        s.step_category(1);
        assert_eq!(s.category_index(), 0);
        assert_eq!(s.selected_index(), 0);
    }

    #[test]
    fn rapid_category_switching_never_goes_out_of_bounds() {
        let mut s = UiState::new();
        for _ in 0..40 {
            s.step_card(2);
            s.step_category(1);
            assert!(s.selected_index() < s.active_category().vehicles.len());
            assert!(s.category_progress() >= 0.0 && s.category_progress() <= 1.0);
        }
    }

    #[test]
    fn mode_switch_toggles_between_vehicle_and_tune() {
        let mut s = UiState::new();
        assert_eq!(s.mode(), Mode::Vehicle);
        s.toggle_mode();
        assert_eq!(s.mode(), Mode::Tune);
        assert_eq!(s.active_len(), 2);
        assert_eq!(s.activate(), PendingCommand::Tune(TuneAction::Repair));
        s.step_card(1);
        assert_eq!(s.activate(), PendingCommand::Tune(TuneAction::Wash));
        // step_category is a no-op in Tune mode
        let cat = s.category_index();
        s.step_category(1);
        assert_eq!(s.category_index(), cat);
    }

    #[test]
    fn advance_converges_scroll_and_expires_status() {
        let mut s = UiState::new();
        s.toggle();
        s.step_card(2);
        s.set_status("Spawned!", 0.25);
        for _ in 0..30 {
            s.advance(0.05);
        }
        assert!((s.scroll_pos() - 2.0).abs() < 0.01);
        assert_eq!(s.open_anim(), 1.0);
        assert_eq!(s.status_text(), None);
    }
}
