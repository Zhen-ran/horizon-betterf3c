//! The mod's rules in plain Rust, with no game types: what a copy puts on the clipboard for
//! each mode, how the hand-edited config names a mode, and which key events count as the
//! debug copy keys. The hooks in lib.rs only feed these the player's live values and binds.

/// One of the original mod's four copy formats.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyMode {
    Basic,
    Advanced,
    TpCommand,
    Ultimate,
}

impl CopyMode {
    /// The modes in settings-choice order; index 0 is the default (and the original's
    /// built-in default when its config file is missing or unreadable).
    pub const ALL: [CopyMode; 4] = [
        CopyMode::Basic,
        CopyMode::Advanced,
        CopyMode::TpCommand,
        CopyMode::Ultimate,
    ];

    pub fn from_index(index: u32) -> Option<CopyMode> {
        Self::ALL.get(index as usize).copied()
    }

    /// The names `config/betterf3c.json` takes for `copyMode`, exactly as written there.
    pub fn from_config_name(name: &str) -> Option<CopyMode> {
        match name {
            "BASIC" => Some(CopyMode::Basic),
            "ADVANCED" => Some(CopyMode::Advanced),
            "TP_COMMAND" => Some(CopyMode::TpCommand),
            "ULTIMATE" => Some(CopyMode::Ultimate),
            _ => None,
        }
    }

    /// Whether this format needs the player's yaw and pitch.
    pub fn needs_rotation(self) -> bool {
        matches!(self, CopyMode::Advanced | CopyMode::Ultimate)
    }
}

/// Reads `copyMode` out of a hand-edited `betterf3c.json`. Strict on purpose: the value has to
/// be one of the four names, quoted. Anything else is `None`.
pub fn mode_from_json(text: &str) -> Option<CopyMode> {
    let key = text.find("\"copyMode\"")?;
    let rest = &text[key + "\"copyMode\"".len()..];
    let rest = rest.trim_start();
    let rest = rest.strip_prefix(':')?.trim_start();
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    CopyMode::from_config_name(&rest[..end])
}

/// The mode a readable config file decides: its valid `copyMode`, or Basic when the value is
/// missing or invalid — the same fallback the original's loader makes.
pub fn mode_from_json_or_basic(text: &str) -> CopyMode {
    mode_from_json(text).unwrap_or(CopyMode::Basic)
}

/// Which mode wins when both the hand-edited file and the Horizon setting speak: a readable
/// file decides outright (valid value, or Basic when invalid), so carried-over configs keep
/// deciding until the file goes away. With no readable file, the setting decides, defaulting
/// to Basic — the original's built-in default.
pub fn choose_mode(json_mode: Option<CopyMode>, setting: Option<CopyMode>) -> CopyMode {
    json_mode.or(setting).unwrap_or(CopyMode::Basic)
}

/// Everything a copy string is made from, read off the local player by the hook.
pub struct CopyInput<'a> {
    pub mode: CopyMode,
    pub pos: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    pub dimension: &'a str,
}

/// Formats like Java's `String.format("%.Nf")`: round half up (away from zero) on the decimal
/// value. Rust's own `{:.N}` rounds half to even, which differs exactly at the .5 boundaries
/// a player position lands on all the time (0.5 must give 1, not 0), so the rounding is done
/// here on a 6-decimal rendering instead.
fn fmt_fixed(value: f64, digits: usize) -> String {
    let negative = value.is_sign_negative();
    let rendered = format!("{:.*}", 6, value.abs());
    let (int_part, frac6) = rendered.split_once('.').unwrap_or((rendered.as_str(), ""));
    let mut whole = int_part.to_owned();
    let mut frac: String = frac6.chars().take(digits).collect();
    if frac6.chars().nth(digits).is_some_and(|c| c >= '5') {
        // Increment int_part+frac as one decimal integer, then split it back apart.
        let mut all = format!("{whole}{frac}");
        let mut chars: Vec<char> = all.chars().collect();
        let mut pos = chars.len();
        loop {
            if pos == 0 {
                chars.insert(0, '1');
                break;
            }
            pos -= 1;
            if chars[pos] == '9' {
                chars[pos] = '0';
            } else {
                chars[pos] = ((chars[pos] as u8) + 1) as char;
                break;
            }
        }
        all = chars.into_iter().collect();
        if digits == 0 {
            whole = all;
            frac = String::new();
        } else {
            let split = all.len() - digits;
            whole = all[..split].to_owned();
            frac = all[split..].to_owned();
        }
    }
    while frac.len() < digits {
        frac.push('0');
    }
    let body = if digits == 0 {
        whole
    } else {
        format!("{whole}.{frac}")
    };
    if negative { format!("-{body}") } else { body }
}

/// The clipboard text for one copy, or `None` when a value is missing or not finite
/// (copying nothing beats copying `NaN` into someone's /tp command).
pub fn format_copy(input: &CopyInput) -> Option<String> {
    let [x, y, z] = input.pos;
    if ![x, y, z].iter().all(|v| v.is_finite())
        || !input.yaw.is_finite()
        || !input.pitch.is_finite()
    {
        return None;
    }
    // Integer modes are the original's "%.0f" forms: rounded, not floored and not truncated.
    let (cx, cy, cz) = (fmt_fixed(x, 0), fmt_fixed(y, 0), fmt_fixed(z, 0));
    let yaw = f64::from(input.yaw);
    let pitch = f64::from(input.pitch);
    Some(match input.mode {
        CopyMode::Basic => format!("{cx} {cy} {cz}"),
        CopyMode::Advanced => format!(
            "{cx} {cy} {cz} {} {}",
            fmt_fixed(yaw, 2),
            fmt_fixed(pitch, 2)
        ),
        CopyMode::TpCommand => format!("/tp @s {cx} {cy} {cz}"),
        CopyMode::Ultimate => {
            if input.dimension.is_empty() {
                return None;
            }
            format!(
                "/execute in {} run tp @s {} {} {} {} {}",
                input.dimension,
                fmt_fixed(x, 2),
                fmt_fixed(y, 2),
                fmt_fixed(z, 2),
                fmt_fixed(yaw, 2),
                fmt_fixed(pitch, 2)
            )
        }
    })
}

/// The two debug copy bindings and the debug modifier key they chord with, as the player has
/// them bound right now (`key.debug.copyLocation`, `key.debug.copyRecreateCommand` and
/// `key.debug.modifier` on the vanilla side). The original mod matches its trigger against
/// these same bindings, which is why rebinding them in Controls keeps working there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DebugBindings {
    pub copy_keys: Vec<String>,
    pub location_key: Option<String>,
    pub recreate_key: Option<String>,
    pub modifier_key: Option<String>,
}

impl Default for DebugBindings {
    /// Vanilla's defaults, used only when no recognised binding could be read at all.
    fn default() -> Self {
        Self {
            copy_keys: vec!["key.keyboard.c".into(), "key.keyboard.i".into()],
            location_key: Some("key.keyboard.c".into()),
            recreate_key: Some("key.keyboard.i".into()),
            modifier_key: Some("key.keyboard.f3".into()),
        }
    }
}

impl DebugBindings {
    /// Builds the bindings from `(binding id, current key)` pairs such as the client reports
    /// for every registered keybind. Unrecognised ids are ignored; with none recognised the
    /// vanilla defaults stand.
    pub fn from_entries<I>(entries: I) -> DebugBindings
    where
        I: IntoIterator<Item = (String, String)>,
    {
        let mut bindings = DebugBindings {
            copy_keys: Vec::new(),
            location_key: None,
            recreate_key: None,
            modifier_key: None,
        };
        for (id, key) in entries {
            match id.as_str() {
                "key.debug.copyLocation" => {
                    bindings.location_key = Some(key.clone());
                    bindings.copy_keys.push(key);
                }
                "key.debug.copyRecreateCommand" => {
                    bindings.recreate_key = Some(key.clone());
                    bindings.copy_keys.push(key);
                }
                "key.debug.modifier" => bindings.modifier_key = Some(key),
                _ => {}
            }
        }
        if bindings.copy_keys.is_empty() && bindings.modifier_key.is_none() {
            return DebugBindings::default();
        }
        bindings
    }
}

/// Which physical keys are currently held, fed from the key event stream.
#[derive(Clone, Debug, Default)]
pub struct HeldKeys {
    held: Vec<String>,
}

impl HeldKeys {
    pub fn set(&mut self, key: &str, down: bool) {
        self.held.retain(|k| k != key);
        if down {
            self.held.push(key.to_owned());
        }
    }

    pub fn contains(&self, key: &str) -> bool {
        self.held.iter().any(|k| k == key)
    }
}

/// Whether a key going down is one of the copy bindings with its modifier held — the same
/// test the original applies to its debug-key event. The caller checks this on presses and
/// on auto-repeat (the game's own copy runs on repeats too, so repeats re-copy here).
#[allow(dead_code)] // the hook uses copy_kind_triggered; this stays as the bool form for tests
pub fn copy_triggered(bindings: &DebugBindings, held: &HeldKeys, key: &str) -> bool {
    copy_kind_triggered(bindings, held, key).is_some()
}

/// Which copy binding a key going down matched, if any.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CopyKind {
    Location,
    Recreate,
}

pub fn copy_kind_triggered(
    bindings: &DebugBindings,
    held: &HeldKeys,
    key: &str,
) -> Option<CopyKind> {
    let modifier_held = bindings
        .modifier_key
        .as_ref()
        .is_some_and(|modifier| held.contains(modifier));
    if !modifier_held {
        return None;
    }
    if bindings.location_key.as_deref() == Some(key) {
        Some(CopyKind::Location)
    } else if bindings.recreate_key.as_deref() == Some(key) {
        Some(CopyKind::Recreate)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(mode: CopyMode) -> CopyInput<'static> {
        CopyInput {
            mode,
            pos: [123.456, 64.0, 456.789],
            yaw: -90.0,
            pitch: 0.0,
            dimension: "minecraft:overworld",
        }
    }

    // The doc examples (123 64 456) are illustrative round numbers; with these inputs the
    // original's "%.0f" rounding gives 457 for 456.789, and so does this port.
    #[test]
    fn format_basic_example() {
        assert_eq!(
            format_copy(&input(CopyMode::Basic)).as_deref(),
            Some("123 64 457")
        );
    }

    #[test]
    fn format_advanced_example() {
        assert_eq!(
            format_copy(&input(CopyMode::Advanced)).as_deref(),
            Some("123 64 457 -90.00 0.00")
        );
    }

    #[test]
    fn format_tp_command_example() {
        assert_eq!(
            format_copy(&input(CopyMode::TpCommand)).as_deref(),
            Some("/tp @s 123 64 457")
        );
    }

    #[test]
    fn format_ultimate_example() {
        assert_eq!(
            format_copy(&input(CopyMode::Ultimate)).as_deref(),
            Some("/execute in minecraft:overworld run tp @s 123.46 64.00 456.79 -90.00 0.00")
        );
    }

    #[test]
    fn format_rounds_half_up() {
        // Java "%.0f": -1.2 -> -1 (not floored to -2), -0.5 -> -1 (half away from zero).
        let neg = CopyInput {
            mode: CopyMode::Basic,
            pos: [-1.2, 64.0, -0.5],
            yaw: 0.0,
            pitch: 0.0,
            dimension: "minecraft:overworld",
        };
        assert_eq!(format_copy(&neg).as_deref(), Some("-1 64 -1"));
        // The boundary Rust's half-to-even gets wrong: 0.5 -> 1, 2.5 -> 3.
        let halves = CopyInput {
            pos: [0.5, 2.5, -0.4],
            ..input(CopyMode::Basic)
        };
        assert_eq!(format_copy(&halves).as_deref(), Some("1 3 -0"));
        // Two-decimal ties round up too, and a tiny negative keeps its sign like Java's.
        let ties = CopyInput {
            mode: CopyMode::Ultimate,
            pos: [0.125, 2.675, -0.001],
            yaw: 0.005,
            pitch: 0.0,
            dimension: "minecraft:overworld",
        };
        assert_eq!(
            format_copy(&ties).as_deref(),
            Some("/execute in minecraft:overworld run tp @s 0.13 2.68 -0.00 0.01 0.00")
        );
    }

    #[test]
    fn format_non_finite_is_none() {
        for pos in [[f64::NAN, 64.0, 0.0], [0.0, f64::INFINITY, 0.0]] {
            let bad = CopyInput {
                pos,
                ..input(CopyMode::Basic)
            };
            assert_eq!(format_copy(&bad), None);
        }
        let bad_yaw = CopyInput {
            yaw: f32::NAN,
            ..input(CopyMode::Advanced)
        };
        assert_eq!(format_copy(&bad_yaw), None);
        let no_dim = CopyInput {
            dimension: "",
            ..input(CopyMode::Ultimate)
        };
        assert_eq!(format_copy(&no_dim), None);
    }

    #[test]
    fn mode_from_json_valid_modes() {
        for (name, mode) in [
            ("BASIC", CopyMode::Basic),
            ("ADVANCED", CopyMode::Advanced),
            ("TP_COMMAND", CopyMode::TpCommand),
            ("ULTIMATE", CopyMode::Ultimate),
        ] {
            let text = format!("{{\n  \"copyMode\": \"{name}\"\n}}");
            assert_eq!(mode_from_json(&text), Some(mode), "{name}");
        }
        // Whitespace and other keys around it are fine.
        assert_eq!(
            mode_from_json("{ \"other\": 1, \"copyMode\" : \"ADVANCED\" }"),
            Some(CopyMode::Advanced)
        );
    }

    #[test]
    fn mode_from_json_unknown_is_none() {
        assert_eq!(mode_from_json(r#"{ "copyMode": "basic" }"#), None);
        assert_eq!(mode_from_json(r#"{ "copyMode": "EVERYTHING" }"#), None);
        assert_eq!(mode_from_json(r#"{ "copyMode": "" }"#), None);
    }

    #[test]
    fn mode_from_json_missing_key_is_none() {
        assert_eq!(mode_from_json("{}"), None);
        assert_eq!(mode_from_json(""), None);
        assert_eq!(mode_from_json(r#"{ "copy_mode": "BASIC" }"#), None);
    }

    #[test]
    fn mode_from_json_malformed_is_none() {
        assert_eq!(mode_from_json(r#"{ "copyMode": BASIC }"#), None);
        assert_eq!(mode_from_json(r#"{ "copyMode" "BASIC" }"#), None);
        assert_eq!(mode_from_json(r#"{ "copyMode": "BASIC }"#), None);
    }

    #[test]
    fn mode_from_json_or_basic_defaults() {
        assert_eq!(mode_from_json_or_basic("{}"), CopyMode::Basic);
        assert_eq!(
            mode_from_json_or_basic(r#"{ "copyMode": "NOPE" }"#),
            CopyMode::Basic
        );
        assert_eq!(
            mode_from_json_or_basic(r#"{ "copyMode": "ULTIMATE" }"#),
            CopyMode::Ultimate
        );
    }

    #[test]
    fn mode_precedence_json_wins() {
        assert_eq!(
            choose_mode(Some(CopyMode::Ultimate), Some(CopyMode::Basic)),
            CopyMode::Ultimate
        );
        // A readable-but-invalid file still decides: Basic, like the original's loader.
        assert_eq!(
            choose_mode(Some(CopyMode::Basic), Some(CopyMode::Ultimate)),
            CopyMode::Basic
        );
        assert_eq!(
            choose_mode(None, Some(CopyMode::TpCommand)),
            CopyMode::TpCommand
        );
    }

    #[test]
    fn default_mode_is_basic() {
        assert_eq!(choose_mode(None, None), CopyMode::Basic);
        assert_eq!(CopyMode::from_index(0), Some(CopyMode::Basic));
        assert_eq!(CopyMode::from_index(4), None);
    }

    #[test]
    fn trigger_default_bindings_fire() {
        let bindings = DebugBindings::default();
        let mut held = HeldKeys::default();
        held.set("key.keyboard.f3", true);
        assert!(copy_triggered(&bindings, &held, "key.keyboard.c"));
        assert!(copy_triggered(&bindings, &held, "key.keyboard.i"));
        // Releasing and pressing C again while F3 stays held fires again.
        held.set("key.keyboard.c", true);
        held.set("key.keyboard.c", false);
        held.set("key.keyboard.c", true);
        assert!(copy_triggered(&bindings, &held, "key.keyboard.c"));
    }

    #[test]
    fn trigger_rebound_key_fires() {
        let bindings = DebugBindings::from_entries([
            ("key.debug.copyLocation".into(), "key.keyboard.j".into()),
            (
                "key.debug.copyRecreateCommand".into(),
                "key.keyboard.u".into(),
            ),
            ("key.debug.modifier".into(), "key.keyboard.f3".into()),
            ("key.forward".into(), "key.keyboard.w".into()),
        ]);
        let mut held = HeldKeys::default();
        held.set("key.keyboard.f3", true);
        assert!(copy_triggered(&bindings, &held, "key.keyboard.j"));
        assert!(copy_triggered(&bindings, &held, "key.keyboard.u"));
        // The old default key no longer triggers once rebound.
        assert!(!copy_triggered(&bindings, &held, "key.keyboard.c"));
    }

    #[test]
    fn trigger_without_modifier_does_not_fire() {
        let bindings = DebugBindings::default();
        let mut held = HeldKeys::default();
        assert!(!copy_triggered(&bindings, &held, "key.keyboard.c"));
        held.set("key.keyboard.c", true);
        assert!(!copy_triggered(&bindings, &held, "key.keyboard.c"));
        // Modifier pressed after C does not retro-fire either.
        held.set("key.keyboard.f3", true);
        assert!(!copy_triggered(&bindings, &held, "key.keyboard.f3"));
        held.set("key.keyboard.f3", false);
        assert!(!copy_triggered(&bindings, &held, "key.keyboard.c"));
    }

    #[test]
    fn trigger_unbound_copy_key_never_fires() {
        let bindings = DebugBindings::from_entries([
            (
                "key.debug.copyLocation".into(),
                "key.keyboard.unknown".into(),
            ),
            ("key.debug.modifier".into(), "key.keyboard.f3".into()),
        ]);
        let mut held = HeldKeys::default();
        held.set("key.keyboard.f3", true);
        assert!(!copy_triggered(&bindings, &held, "key.keyboard.c"));
    }

    #[test]
    fn trigger_kind_distinguishes_bindings() {
        let bindings = DebugBindings::from_entries([
            ("key.debug.copyLocation".into(), "key.keyboard.j".into()),
            (
                "key.debug.copyRecreateCommand".into(),
                "key.keyboard.u".into(),
            ),
            ("key.debug.modifier".into(), "key.keyboard.f3".into()),
        ]);
        let mut held = HeldKeys::default();
        held.set("key.keyboard.f3", true);
        assert_eq!(
            copy_kind_triggered(&bindings, &held, "key.keyboard.j"),
            Some(CopyKind::Location)
        );
        assert_eq!(
            copy_kind_triggered(&bindings, &held, "key.keyboard.u"),
            Some(CopyKind::Recreate)
        );
        assert_eq!(
            copy_kind_triggered(&bindings, &held, "key.keyboard.c"),
            None
        );
    }

    #[test]
    fn bindings_default_when_unrecognised() {
        let bindings =
            DebugBindings::from_entries([("key.forward".into(), "key.keyboard.w".into())]);
        assert_eq!(bindings, DebugBindings::default());
        assert_eq!(DebugBindings::from_entries([]), DebugBindings::default());
    }
}
