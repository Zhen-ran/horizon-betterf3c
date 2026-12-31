//! Better F3 C for Horizon: the debug copy keys put a configurable coordinate string on
//! the clipboard instead of vanilla's.
//!
//! The work is split the porting way: `rules` holds the formats, the binding matcher and
//! the config reading in plain Rust, and these hooks only translate — track held keys,
//! ask which of the player's current copy bindings the event matches, read the local
//! player, format, and write clipboard + action bar during the key event itself (the
//! clipboard host methods only answer while a key/mouse event is being handled).
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use mod_api::{
    self, ClientHost, ClientTickPostEvent, ConfigPath, Hooks, InputKeyEvent, KeyAction, Registrar,
    RegistrationContext, SettingSpec, Text,
};

mod rules;

use rules::{
    CopyInput, CopyKind, CopyMode, DebugBindings, HeldKeys, choose_mode, copy_kind_triggered,
    format_copy, mode_from_json_or_basic,
};

const MOD_ID: &str = "betterf3c";
const SETTING_KEY: &str = "copy_mode";
const JSON_CONFIG: &str = "betterf3c.json";

/// Set by the suppress_debug_copy mixin (game code) when it cancels vanilla's debug
/// copy for the key event currently being handled; consumed by the next input_key
/// event, which is the same event, later in the dispatch. Without the mixin this
/// never sets and the mod never copies.
static COPY_SUPPRESSED: AtomicBool = AtomicBool::new(false);

pub fn mark_copy_suppressed() {
    COPY_SUPPRESSED.store(true, Ordering::Relaxed);
}

/// The setting's labels, also shipped in `assets/betterf3c/lang/en_us.json`; the runtime copy
/// below is a fallback in case a build ever runs without the packaged lang file.
const LABELS: [(&str, &str); 5] = [
    ("betterf3c.copy_mode", "Copy mode"),
    ("betterf3c.copy_mode.basic", "Basic"),
    ("betterf3c.copy_mode.advanced", "Advanced"),
    ("betterf3c.copy_mode.tp_command", "TP command"),
    ("betterf3c.copy_mode.ultimate", "Ultimate"),
];

/// A recreate-binding copy whose text must be written again after the game's own
/// recreate copy lands (it runs after this hook, played-verified). `again` flips once
/// the copy-key-release write has happened; the modifier release after that is the
/// last write.
struct Recopy {
    key: String,
    modifier_key: Option<String>,
    text: String,
    again: bool,
}

#[derive(Default)]
struct Mod {
    held: Mutex<HeldKeys>,
    bindings: Mutex<Option<DebugBindings>>,
    /// A recreate copy awaiting its re-writes on later key events; see input_key.
    recopy: Mutex<Option<Recopy>>,
    translations_done: AtomicBool,
}

impl Mod {
    // No client-side log service exists in this SDK (the messages service is server-host
    // only), so diagnostics go to the process stdout — visible in the game log / terminal
    // runs, harmless in the launcher.
    fn log(&self, line: String) {
        println!("[{MOD_ID}] {line}");
    }

    /// The player's current debug copy bindings, cached. The cache is dropped whenever the
    /// client is not playing (a screen is open or the title is up), so a rebind made in
    /// Controls takes effect on the next in-world press without a restart.
    fn bindings(&self, host: &dyn ClientHost) -> DebugBindings {
        if let Ok(cache) = self.bindings.lock()
            && let Some(bindings) = &*cache
        {
            return bindings.clone();
        }
        let built = DebugBindings::from_entries(
            host.all_keybinds()
                .into_iter()
                .map(|bind| (bind.id, bind.key)),
        );
        if let Ok(mut cache) = self.bindings.lock() {
            *cache = Some(built.clone());
        }
        built
    }

    /// The mode for this press: a readable `betterf3c.json` decides (its valid `copyMode`,
    /// or Basic when invalid — the original loader's fallback); with no readable file the
    /// Horizon setting decides, defaulting to Basic (PORT.md B5/B6).
    fn resolve_mode(&self, host: &dyn ClientHost) -> CopyMode {
        let setting = host
            .setting_choice(SETTING_KEY)
            .and_then(CopyMode::from_index);
        let json_mode = match ConfigPath::new(JSON_CONFIG) {
            Ok(path) => match host.config_files().read(&path) {
                Ok(bytes) => Some(mode_from_json_or_basic(&String::from_utf8_lossy(&bytes))),
                Err(_) => None,
            },
            Err(_) => None,
        };
        choose_mode(json_mode, setting)
    }
}

#[mod_api::horizon_mod]
impl Hooks for Mod {
    fn register(&self, registrar: &mut dyn Registrar, _cx: &RegistrationContext) {
        let _ = registrar.register_setting(SettingSpec::choice(
            SETTING_KEY,
            LABELS[0].0,
            [LABELS[1].0, LABELS[2].0, LABELS[3].0, LABELS[4].0],
            0,
        ));
    }

    fn client_tick_post(&self, host: &mut dyn ClientHost, _event: &mut ClientTickPostEvent) {
        if !host.playing()
            && let Ok(mut cache) = self.bindings.lock()
        {
            *cache = None;
        }
        if self.translations_done.load(Ordering::Relaxed) {
            return;
        }
        let entries: Vec<(String, String)> = LABELS
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect();
        if host.set_translations("en_us", &entries).is_some() {
            self.translations_done.store(true, Ordering::Relaxed);
        }
    }

    fn input_key(&self, host: &mut dyn ClientHost, event: &mut InputKeyEvent<'_>) {
        // A repeat counts like a press for the binding test: the game's own copy also runs
        // on repeats, so repeats re-copy in the chosen format. Only a fresh press logs, to
        // keep a held key from spamming stdout.
        let (down, fresh_press) = match event.action {
            KeyAction::Press => (true, true),
            KeyAction::Release => (false, false),
            KeyAction::Repeat => (true, false),
        };
        if let Ok(mut held) = self.held.lock() {
            held.set(event.key, down);
        }
        // Consumed on every event so a stale mark can never leak into a later press.
        let suppressed = COPY_SUPPRESSED.swap(false, Ordering::Relaxed);
        if !down {
            // The recreate binding's own copy lands after this hook (played-verified: our
            // write succeeded, then the game's recreate copy overwrote it), so a recreate
            // copy is written again on later key events until it sticks: first when its
            // key comes up, then once more when the modifier key comes up (the last event
            // of a combo, after the game's late copy has landed).
            let text = match self.recopy.lock() {
                Ok(mut pending) => match pending.as_mut() {
                    Some(p) if p.key == event.key && !p.again => {
                        p.again = true;
                        Some(p.text.clone())
                    }
                    Some(p) if p.again && p.modifier_key.as_deref() == Some(event.key) => {
                        pending.take().map(|p| p.text)
                    }
                    _ => None,
                },
                Err(_) => None,
            };
            if let Some(text) = text
                && host.playing()
            {
                #[cfg(not(target_arch = "wasm32"))]
                let _ = host.set_clipboard_text(&text);
                let _ = host.show_action_bar(Text::literal(format!("Copied: {text}")));
            }
            return;
        }
        let bindings = self.bindings(host);
        let kind = match self.held.lock() {
            Ok(held) => copy_kind_triggered(&bindings, &held, event.key),
            Err(_) => None,
        };
        if kind.is_none() || !suppressed || !host.playing() {
            return;
        }
        let Some(player) = host.local_player() else {
            return;
        };
        let Some(pos) = player.entity().position(host) else {
            self.log("debug copy: no position read for the local player; nothing copied".into());
            return;
        };
        let mode = self.resolve_mode(host);
        let (yaw, pitch) = if mode.needs_rotation() {
            match host.local_rotation() {
                Some([yaw, pitch]) => (yaw, pitch),
                None => {
                    self.log(
                        "debug copy: no rotation read for the local player; nothing copied".into(),
                    );
                    return;
                }
            }
        } else {
            (0.0, 0.0)
        };
        let text = match format_copy(&CopyInput {
            mode,
            pos,
            yaw,
            pitch,
            dimension: host.dimension(),
        }) {
            Some(text) => text,
            None => {
                self.log(
                    "debug copy: values not finite or dimension unknown; nothing copied".into(),
                );
                return;
            }
        };
        // The clipboard methods exist only on native builds (cfg(not(wasm32)) in the SDK):
        // this mod ships native, and the wasm compile that `cargo horizon-mod check` also
        // runs simply never copies.
        #[cfg(not(target_arch = "wasm32"))]
        let copied = host.set_clipboard_text(&text);
        #[cfg(target_arch = "wasm32")]
        let copied = false;
        if kind == Some(CopyKind::Recreate)
            && let Ok(mut pending) = self.recopy.lock()
        {
            *pending = Some(Recopy {
                key: event.key.to_owned(),
                modifier_key: bindings.modifier_key.clone(),
                text: text.clone(),
                again: false,
            });
        }
        let _ = host.show_action_bar(Text::literal(format!("Copied: {text}")));
        if fresh_press {
            self.log(format!(
                "debug copy copied {mode:?} {text:?} (clipboard ok={copied})"
            ));
        }
    }
}
