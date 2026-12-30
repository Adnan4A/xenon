//! Xenon — standalone PengVIn vehicle spawner & quick-care overlay (no VISE).

mod catalog;
mod game;
mod pictures;
mod render;
mod state;
mod thrusters;

use std::collections::VecDeque;
use std::sync::Mutex;

use pengvin_mod::actions::{ActionId, KeyChord, PadChord};
use pengvin_mod::input::{
    PAD_A, PAD_ALL_BUTTONS, PAD_B, PAD_DPAD_DOWN, PAD_DPAD_LEFT, PAD_DPAD_RIGHT, PAD_DPAD_UP,
    PAD_LEFT_SHOULDER, PAD_RIGHT_SHOULDER, PAD_X, Pad, VK_BACK, VK_DOWN, VK_E, VK_ESCAPE, VK_F7,
    VK_LEFT, VK_Q, VK_RETURN, VK_RIGHT, VK_SPACE, VK_TAB, VK_UP,
};
use pengvin_mod::overlay::Overlay;
use pengvin_mod::{Host, LogLevel, NativeMod, declare_mod};

use crate::game::GameBridge;
use crate::render::Renderer;
use crate::state::{PendingCommand, UiState};

struct SharedState {
    ui: UiState,
    commands: VecDeque<PendingCommand>,
    prev_pad_buttons: u32,
    stick_cooldown: f32,
    last_stick_dir: i32,
}

impl SharedState {
    fn new() -> Self {
        Self {
            ui: UiState::new(),
            commands: VecDeque::new(),
            prev_pad_buttons: 0,
            stick_cooldown: 0.0,
            last_stick_dir: 0,
        }
    }
}

pub struct XenonMod {
    host: Host,
    shared: Mutex<SharedState>,
    game: Mutex<GameBridge>,
    renderer: Mutex<Renderer>,
    toggle_action: Mutex<Option<ActionId>>,
    thrust_action: Mutex<Option<ActionId>>,
    logged_picture_status: Mutex<Option<String>>,
}

unsafe extern "C" fn on_toggle_action(user: usize, _id: ActionId) {
    // SAFETY: `user` is the heap-pinned `XenonMod` pointer registered in `register()`.
    let m = unsafe { &*(user as *const XenonMod) };
    if let Ok(mut s) = m.shared.lock() {
        s.ui.toggle();
    }
}

unsafe extern "C" fn on_thrusters_action(_user: usize, _id: ActionId) {
    // Held state is polled every tick; the trigger only needs to exist for the
    // host-managed rebindable action and its `consume` behavior.
}

impl NativeMod for XenonMod {
    const HAS_OVERLAY: bool = true;
    const HAS_KEY_LISTENER: bool = true;
    const HAS_GAMEPAD_LISTENER: bool = true;

    fn init(host: Host) -> Result<Self, String> {
        let data_dir = host.data_dir().to_string();
        host.log(
            LogLevel::Info,
            "Xenon 0.3.1 initialized (standalone, no VISE)",
        );
        Ok(Self {
            host,
            shared: Mutex::new(SharedState::new()),
            game: Mutex::new(GameBridge::new(host)),
            renderer: Mutex::new(Renderer::new(host.title_dir().to_string(), data_dir)),
            toggle_action: Mutex::new(None),
            thrust_action: Mutex::new(None),
            logged_picture_status: Mutex::new(None),
        })
    }

    fn register(&self, host: Host) -> Result<(), String> {
        let id = host
            .actions()
            .action("xenon.toggle", "Toggle Xenon")
            .description("Open or close the Xenon vehicle spawner and car care ribbon.")
            .default_key(KeyChord::key(VK_F7))
            .default_pad(PadChord::new(PAD_LEFT_SHOULDER | PAD_DPAD_DOWN))
            .on_trigger(on_toggle_action, self as *const Self as usize);
        if let Ok(mut slot) = self.toggle_action.lock() {
            *slot = id;
        }
        let thrust_id = host
            .actions()
            .action("xenon.thrusters", "Hold Xenon thrusters")
            .description(
                "Hold while driving a road vehicle with thrusters armed to fire underbody rocket lift (fire alone lifts; W adds forward thrust, S descends, A/D steers).",
            )
            .default_key(KeyChord::key(VK_E))
            .default_pad(PadChord::new(PAD_RIGHT_SHOULDER))
            // Do not consume E globally: while the ribbon is open, Xenon's own
            // key listener needs it for category stepping. The bound key is
            // blocked from the title while thrusters are armed instead.
            .consume(false)
            .on_trigger(on_thrusters_action, self as *const Self as usize);
        if let Ok(mut slot) = self.thrust_action.lock() {
            *slot = thrust_id;
        }
        Ok(())
    }

    fn tick(&self, _frame: u32, dt: f64, player_ready: bool) {
        let (pending_cmd, is_open, has_anim) = match self.shared.lock() {
            Ok(mut s) => {
                if s.stick_cooldown > 0.0 {
                    s.stick_cooldown = (s.stick_cooldown - dt as f32).max(0.0);
                }
                let animating =
                    s.ui.is_open() || s.ui.open_anim() > 0.0 || s.ui.status_text().is_some();
                if animating {
                    s.ui.advance(dt);
                }
                (s.commands.pop_front(), s.ui.is_open(), animating)
            }
            Err(_) => return,
        };

        let thrusters_armed = self
            .game
            .lock()
            .map(|g| g.thrusters_armed())
            .unwrap_or(false);
        if thrusters_armed {
            self.block_thrust_key();
        }

        // Fast path when closed, idle, and no spawn/thruster work is pending.
        if !is_open && !has_anim && pending_cmd.is_none() && !thrusters_armed {
            let need_tick = self
                .game
                .lock()
                .map(|g| g.has_pending_spawn())
                .unwrap_or(false);
            if !need_tick {
                return;
            }
        }

        let fire_binding = self.thrust_binding();
        let fire_requested = !is_open && self.thrust_held();

        let mut command_update = None;
        let mut spawn_update = None;
        let mut thrust_update = None;
        if let Ok(mut game) = self.game.lock() {
            if let Some(cmd) = pending_cmd {
                command_update = Some(match cmd {
                    PendingCommand::Spawn {
                        key, name, preset, ..
                    } => game.request_spawn(key, name, preset),
                    PendingCommand::Tune(action) => game.apply_tune(action, &fire_binding),
                });
            }
            spawn_update = game.tick_spawn(dt, player_ready);
            thrust_update = game.tick_thrusters(dt, fire_requested, player_ready);
        } else if pending_cmd.is_some() {
            command_update = Some("Internal lock error".to_string());
        }

        if let Some(msg) = command_update {
            self.set_status(msg, 2.8);
        }
        if let Some(msg) = spawn_update {
            self.host.toast(&msg, 2200);
            self.set_status(msg, 3.0);
        }
        if let Some(msg) = thrust_update {
            self.host.toast(&msg, 2200);
            self.set_status(msg, 3.0);
        }
    }

    fn overlay(&self, surface: &Overlay) {
        let open_or_fading = self
            .shared
            .lock()
            .map(|s| s.ui.is_open() || s.ui.open_anim() > 0.005)
            .unwrap_or(false);
        if !open_or_fading {
            return;
        }
        let thrust_armed = self
            .game
            .lock()
            .map(|g| g.thrusters_armed())
            .unwrap_or(false);
        let thrust_binding = self.thrust_binding();
        let Ok(shared) = self.shared.lock() else {
            return;
        };
        if let Ok(mut renderer) = self.renderer.lock() {
            renderer.draw(surface, &shared.ui, thrust_armed, &thrust_binding);
            if let Some(status) = renderer.picture_status()
                && let Ok(mut logged) = self.logged_picture_status.lock()
                && logged.as_deref() != Some(status.as_str())
            {
                self.host.log(LogLevel::Info, &format!("Xenon: {status}"));
                *logged = Some(status);
            }
        }
    }

    fn on_key(&self, vk: u8, down: bool, _repeats: u16, _modifiers: u8) -> bool {
        let Ok(mut s) = self.shared.lock() else {
            return false;
        };
        if !s.ui.is_open() {
            return false;
        }
        if !down {
            return matches!(
                vk,
                VK_LEFT
                    | VK_RIGHT
                    | VK_UP
                    | VK_DOWN
                    | VK_Q
                    | VK_E
                    | VK_TAB
                    | VK_RETURN
                    | VK_SPACE
                    | VK_ESCAPE
                    | VK_BACK
            );
        }
        match vk {
            VK_LEFT => s.ui.step_card(-1),
            VK_RIGHT => s.ui.step_card(1),
            VK_UP | VK_DOWN | VK_TAB => s.ui.toggle_mode(),
            VK_Q => s.ui.step_category(-1),
            VK_E => s.ui.step_category(1),
            VK_RETURN | VK_SPACE => {
                let cmd = s.ui.activate();
                s.commands.push_back(cmd);
            }
            VK_ESCAPE | VK_BACK => s.ui.close(),
            _ => return false,
        }
        true
    }

    fn on_gamepad(&self, _slot: u32, connected: bool, pad: &mut Pad) -> u32 {
        if !connected {
            return 0;
        }
        let thrust_mask = if self
            .game
            .lock()
            .map(|g| g.thrusters_armed())
            .unwrap_or(false)
        {
            self.thrust_pad_mask()
        } else {
            0
        };
        let Ok(mut s) = self.shared.lock() else {
            return thrust_mask;
        };
        let buttons = pad.buttons;
        let pressed = buttons & !s.prev_pad_buttons;
        s.prev_pad_buttons = buttons;

        if !s.ui.is_open() {
            return thrust_mask;
        }

        // Ignore the toggle combo chord if still held down.
        let toggle_held =
            (buttons & (PAD_LEFT_SHOULDER | PAD_DPAD_DOWN)) == (PAD_LEFT_SHOULDER | PAD_DPAD_DOWN);
        if !toggle_held {
            if pressed & PAD_DPAD_LEFT != 0 {
                s.ui.step_card(-1);
            }
            if pressed & PAD_DPAD_RIGHT != 0 {
                s.ui.step_card(1);
            }
            if pressed & (PAD_DPAD_UP | PAD_DPAD_DOWN) != 0 {
                s.ui.toggle_mode();
            }
            if pressed & PAD_LEFT_SHOULDER != 0 {
                s.ui.step_category(-1);
            }
            if pressed & PAD_RIGHT_SHOULDER != 0 {
                s.ui.step_category(1);
            }
            if pressed & (PAD_X | PAD_A) != 0 {
                let cmd = s.ui.activate();
                s.commands.push_back(cmd);
            }
            if pressed & PAD_B != 0 {
                s.ui.close();
            }

            // Smooth left-stick horizontal browse with repeat cooldown.
            let stick_dir = if pad.left_x < -0.58 {
                -1
            } else if pad.left_x > 0.58 {
                1
            } else {
                0
            };
            if stick_dir != 0 && (stick_dir != s.last_stick_dir || s.stick_cooldown <= 0.0) {
                s.ui.step_card(stick_dir);
                s.stick_cooldown = if stick_dir != s.last_stick_dir {
                    0.26
                } else {
                    0.12
                };
            }
            s.last_stick_dir = stick_dir;
        }

        // Consume navigation buttons while the ribbon is open so gameplay stays undisturbed.
        PAD_ALL_BUTTONS
    }

    fn shutdown(&self) {
        if let Ok(mut g) = self.game.lock() {
            g.shutdown();
        }
        if let Ok(mut renderer) = self.renderer.lock() {
            renderer.shutdown();
        }
    }
}

impl XenonMod {
    fn set_status(&self, msg: String, secs: f64) {
        if let Ok(mut s) = self.shared.lock() {
            s.ui.set_status(msg, secs);
        }
    }

    fn thrust_action_id(&self) -> Option<ActionId> {
        self.thrust_action.lock().ok().and_then(|slot| *slot)
    }

    fn thrust_held(&self) -> bool {
        match self.thrust_action_id() {
            Some(id) => self.host.actions_ext().is_down(id),
            None => false,
        }
    }

    /// Keeps the bound fire key from reaching the title while thrusters are
    /// armed, without consuming it from `on_key` (the ribbon still uses E).
    fn block_thrust_key(&self) {
        let Some(id) = self.thrust_action_id() else {
            return;
        };
        if let Some((key, _)) = self.host.actions_ext().get_binding(id)
            && key.is_bound()
        {
            self.host.input_ext().block_key(key.vk);
        }
    }

    /// Pad buttons bound to firing; masked from the title while armed.
    fn thrust_pad_mask(&self) -> u32 {
        let Some(id) = self.thrust_action_id() else {
            return 0;
        };
        self.host
            .actions_ext()
            .get_binding(id)
            .map_or(0, |(_, pad)| pad.buttons)
    }

    fn thrust_binding(&self) -> String {
        if let Some(id) = self.thrust_action_id()
            && let Some(text) = self.host.actions_ext().format_binding(id)
        {
            let text = text.trim();
            if !text.is_empty() {
                return text.to_string();
            }
        }
        "E".to_string()
    }
}

declare_mod!(XenonMod);
