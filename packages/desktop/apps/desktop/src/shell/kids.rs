//! Kids launch mode (`--kids` / `OPENCODE_KIDS=1`): registers the Sunlit and Starlight
//! themes and defaults to them on first launch. Presentation only — no engine, session,
//! or tool behaviour changes, and a normal launch (flag unset) is untouched.
//!
//! Each Kids theme paints its DESIGN.md §2.1 palette in both polarities: Sunlit is a
//! light theme and Starlight a dark one, so the light/dark choice is the theme choice,
//! which [`theme_id_for`] encodes at launch from the colour scheme. The token maps
//! override only the surface, accent, text, border, and state keys that
//! `opencode_ui::palette::build` actually consumes (the `background-*`, `text-*`,
//! `border-*`, `icon-*`, `state-*`, `surface-*`, and `background-stronger` keys of
//! `assets/theme.json` plus the `oc-2` keys overlaid by `themes::register`); every
//! other token falls through to the default theme's resolved maps. DESIGN values
//! with no consumed token key (user-bubble fill, accent-soft wash) are therefore
//! not representable here and are left to later chrome stories.

#![forbid(unsafe_code)]

use std::sync::OnceLock;

use serde_json::{Map, Value};

use opencode_ui::themes;

/// Sunlit (warm paper light) theme id.
pub const SUNLIT: &str = "kids-sunlit";
/// Starlight (cozy indigo dark) theme id.
pub const STARLIGHT: &str = "kids-starlight";

static ENABLED: OnceLock<bool> = OnceLock::new();

/// Whether this launch asked for Kids mode (`--kids` or `OPENCODE_KIDS=1`), cached
/// once like other launch flags.
pub fn enabled() -> bool {
    *ENABLED.get_or_init(detect)
}

fn detect() -> bool {
    if std::env::var_os("OPENCODE_KIDS").is_some_and(|v| v == "1") {
        return true;
    }
    #[cfg(not(target_arch = "wasm32"))]
    if std::env::args().any(|a| a == "--kids") {
        return true;
    }
    rune::extra_args().iter().any(|a| a == "--kids")
}

/// The Kids theme for a dark (`Starlight`) or light (`Sunlit`) appearance.
pub fn theme_id_for(dark: bool) -> &'static str {
    if dark { STARLIGHT } else { SUNLIT }
}

/// The Kids theme to paint when `stored_theme` is still the default (no stored
/// user choice yet) and no explicit `--color-theme` was given, or `None` when
/// the stored theme (or the explicit argument) should win. Callers pass the
/// dark guess for the current appearance: the scheme's polarity, with
/// `System` resolved by the caller (warm's saved-appearance guess, `true`
/// elsewhere). Nothing is written back, so a normal launch is unchanged.
pub fn default_id(stored_theme: &str, dark: bool) -> Option<&'static str> {
    if enabled()
        && stored_theme == themes::DEFAULT
        && !rune::extra_args().iter().any(|a| a == "--color-theme")
    {
        Some(theme_id_for(dark))
    } else {
        None
    }
}

/// Registers both Kids themes when Kids mode is on. Called from `init_features()`
/// (via `spec()` / `run_native`) before first paint; `themes::register` is
/// idempotent, so a repeat call is a no-op.
pub fn register_if_enabled() {
    if enabled() {
        register();
    }
}

/// Registers `kids-sunlit` and `kids-starlight`, each with its DESIGN palette in
/// both the light and dark slots (see the module note).
pub fn register() {
    themes::register(SUNLIT, "Sunlit", [sunlit(), sunlit()]);
    themes::register(STARLIGHT, "Starlight", [starlight(), starlight()]);
}

fn tokens(pairs: &[(&str, &str)]) -> Map<String, Value> {
    pairs
        .iter()
        .map(|(key, value)| ((*key).to_owned(), Value::String((*value).to_owned())))
        .collect()
}

/// Sunlit: canvas `#FCFBF8`, rail `#F3EFE6`, accent `#D86A28`, inks
/// `#231F1B`/`#665D52`/`#998E80`, lines `#E6DFD1`/`#EFEAE0`, code `#23201C`/`#F6EFE2`.
fn sunlit() -> Map<String, Value> {
    tokens(&[
        // Surfaces: canvas, rail, surface, surface 2, code panel.
        ("background-bg-base", "#FCFBF8ff"),
        ("background-bg-deep", "#F3EFE6ff"),
        ("background-bg-layer-01", "#FFFFFFff"),
        ("background-bg-layer-02", "#F7F3EAff"),
        ("background-bg-layer-03", "#F7F3EAff"),
        ("surface-raised-stronger-non-alpha", "#FFFFFFff"),
        ("surface-raised-base-hover", "#F7F3EAff"),
        ("background-stronger", "#23201Cff"),
        // Accent.
        ("background-bg-accent", "#D86A28ff"),
        ("text-text-accent", "#D86A28ff"),
        ("text-text-accent-hover", "#BF581Bff"),
        ("text-text-code-accent", "#D86A28ff"),
        ("text-text-code-path", "#D86A28ff"),
        ("icon-icon-accent", "#D86A28ff"),
        ("icon-icon-accent-hover", "#BF581Bff"),
        ("icon-interactive-base", "#D86A28ff"),
        // Ink 1 / 2 / 3 and icons.
        ("text-text-base", "#231F1Bff"),
        ("text-stronger", "#231F1Bff"),
        ("text-strong", "#231F1Bff"),
        ("text-base", "#665D52ff"),
        ("text-text-muted", "#665D52ff"),
        ("text-weak", "#998E80ff"),
        ("text-text-faint", "#998E80ff"),
        ("icon-icon-base", "#665D52ff"),
        ("icon-icon-muted", "#665D52ff"),
        ("icon-icon-faint", "#998E80ff"),
        // Lines.
        ("border-border-base", "#E6DFD1ff"),
        ("border-border-muted", "#EFEAE0ff"),
        ("border-border-strong", "#E6DFD1ff"),
        ("border-border-focus", "#D86A28ff"),
        // Sage (success), sky (info), amber (warning), plum (secondary).
        ("state-fg-success", "#2E855Eff"),
        ("state-bg-success", "#E5F5EDff"),
        ("state-border-success", "#2E855Eff"),
        ("state-fg-info", "#346FB8ff"),
        ("state-bg-info", "#EAF2FCff"),
        ("state-border-info", "#346FB8ff"),
        ("state-fg-warning", "#C98212ff"),
        ("state-bg-warning", "#FEF4DEff"),
        ("state-border-warning", "#C98212ff"),
        ("syntax-info", "#7C4D9Eff"),
        ("syntax-keyword", "#7C4D9Eff"),
        ("syntax-string", "#2E855Eff"),
        // Code foreground.
        ("syntax-variable", "#F6EFE2ff"),
    ])
}

/// Starlight: canvas `#1D202C`, rail `#171923`, accent `#F08A42`, inks
/// `#F4EFE6`/`#AAB1C4`/`#757E96`, lines `#31374B`/`#2A2F40`, code `#12141C`/`#EAE4D7`.
/// Semantic softs are at 15% alpha (`26`), per DESIGN.md §2.1.
fn starlight() -> Map<String, Value> {
    tokens(&[
        // Surfaces: canvas, rail, surface, surface 2, code panel.
        ("background-bg-base", "#1D202Cff"),
        ("background-bg-deep", "#171923ff"),
        ("background-bg-layer-01", "#252938ff"),
        ("background-bg-layer-02", "#2C3143ff"),
        ("background-bg-layer-03", "#2C3143ff"),
        ("surface-raised-stronger-non-alpha", "#252938ff"),
        ("surface-raised-base-hover", "#2C3143ff"),
        ("background-stronger", "#12141Cff"),
        // Accent.
        ("background-bg-accent", "#F08A42ff"),
        ("text-text-accent", "#F08A42ff"),
        ("text-text-accent-hover", "#F79C5Bff"),
        ("text-text-code-accent", "#F08A42ff"),
        ("text-text-code-path", "#F08A42ff"),
        ("icon-icon-accent", "#F08A42ff"),
        ("icon-icon-accent-hover", "#F79C5Bff"),
        ("icon-interactive-base", "#F08A42ff"),
        // Ink 1 / 2 / 3 and icons.
        ("text-text-base", "#F4EFE6ff"),
        ("text-stronger", "#F4EFE6ff"),
        ("text-strong", "#F4EFE6ff"),
        ("text-base", "#AAB1C4ff"),
        ("text-text-muted", "#AAB1C4ff"),
        ("text-weak", "#757E96ff"),
        ("text-text-faint", "#757E96ff"),
        ("icon-icon-base", "#AAB1C4ff"),
        ("icon-icon-muted", "#AAB1C4ff"),
        ("icon-icon-faint", "#757E96ff"),
        // Lines.
        ("border-border-base", "#31374Bff"),
        ("border-border-muted", "#2A2F40ff"),
        ("border-border-strong", "#31374Bff"),
        ("border-border-focus", "#F08A42ff"),
        // Sage (success), sky (info), amber (warning), plum (secondary).
        ("state-fg-success", "#57C492ff"),
        ("state-bg-success", "#57C49226"),
        ("state-border-success", "#57C492ff"),
        ("state-fg-info", "#73AEF5ff"),
        ("state-bg-info", "#73AEF526"),
        ("state-border-info", "#73AEF5ff"),
        ("state-fg-warning", "#F5BC51ff"),
        ("state-bg-warning", "#F5BC5126"),
        ("state-border-warning", "#F5BC51ff"),
        ("syntax-info", "#BC8EE0ff"),
        ("syntax-keyword", "#BC8EE0ff"),
        ("syntax-string", "#57C492ff"),
        // Code foreground.
        ("syntax-variable", "#EAE4D7ff"),
    ])
}
