//! Ultrawide and any-resolution support, built into VODKA.
//!
//! This is VI-Ultrawide v0.1.9 by outcome (<https://github.com/outcome/VI-Ultrawide>,
//! commit 2368fc4), vendored as a library
//! with local changes for the options directory, image selection, VODKA's
//! Resolution option and memory budgets, and outcome's pause map fix (b97f616).
//! Its `dxgi.dll` proxy, Wine check and test pad are left out.
//!
//! [`start`] reads (or creates) `uw-options.ini` in the given folder and
//! starts the in-memory patcher, which waits for the title image to be mapped.
#![allow(unsafe_code, clippy::all, unsafe_op_in_unsafe_fn)]
mod options;
mod patches;
mod sys;
mod tiles;
mod window;

use std::path::PathBuf;

use sys::{SetEnvironmentVariableW, wide};

fn set_env(k: &str, v: &str) {
    unsafe { SetEnvironmentVariableW(wide(k).as_ptr(), wide(v).as_ptr()) };
}

/// What [`start`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Started {
    /// The resolution the title is patched for, when one is set (res_x/res_y or auto_res).
    pub res: Option<(u32, u32)>,
    /// UI target including hud_scale and the pause map adjustment.
    pub ui: Option<(u32, u32)>,
    /// VODKA owns the heap, alias pool and back-buffer sizes.
    pub hosted: bool,
    /// True when any memory patch was asked for (and the patcher thread started).
    pub patching: bool,
    /// The options file.
    pub ini: PathBuf,
}

/// Which configuration source supplied the active ultrawide options.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeSource {
    /// Full `uw-options.ini` configuration (`LARP_ULTRAWIDE=1`).
    Ini,
    /// Unlisted `LARP_RESOLUTION` preset (resolution, aspect, and UI patches only).
    Preset((u32, u32)),
}

fn resolve_options(custom: Option<(u32, u32)>, ini: impl FnOnce() -> options::Options) -> options::Options {
    if let Some(res) = custom {
        return options::Options { res: Some(res), hosted: true, ..Default::default() };
    }
    let o = ini();
    options::Options { hosted: patches::host_covers(&o), ..o }
}

/// Pure option selection without mutating process environment or spawning helper threads.
/// When `toggled` is true, `uw-options.ini` is consulted first; if it yields no target
/// resolution (`auto_res = false` and `res_x/res_y` empty) and an `unlisted` resolution
/// preset was requested, falls back to the preset without keeping `uw-options.ini` side effects.
fn select_options(
    toggled: bool,
    unlisted: Option<(u32, u32)>,
    ini: impl FnOnce() -> options::Options,
) -> Option<(options::Options, ModeSource)> {
    if toggled {
        let ini_opts = resolve_options(None, ini);
        if ini_opts.res.is_none()
            && let Some(res) = unlisted
        {
            return Some((resolve_options(Some(res), || unreachable!()), ModeSource::Preset(res)));
        }
        Some((ini_opts, ModeSource::Ini))
    } else {
        unlisted.map(|res| (resolve_options(Some(res), || unreachable!()), ModeSource::Preset(res)))
    }
}

fn setup_dir(dir: &PathBuf, game_dir: Option<PathBuf>) {
    let _ = std::fs::create_dir_all(dir);
    let _ = sys::DIR.set(dir.clone());
    if let Some(game) = game_dir
        && std::env::var_os("VICTORY_GAME_DIR").is_none()
    {
        set_env("VICTORY_GAME_DIR", &game.to_string_lossy());
    }
    patches::restore_exe();
}

fn activate_runtime_effects(o: &options::Options) -> Option<(u32, u32)> {
    let ui = patches::ui_size(o);
    if o.disable_upscaling != options::DisableUpscaling::Off {
        set_env("VICTORY_RENDER_SCALE", "1");
    }
    if o.borderless != options::Borderless::Off {
        let (mode, res) = (o.borderless, o.res);
        std::thread::Builder::new()
            .name("ultrawide-window".into())
            .spawn(move || window::borderless_watcher(mode, res))
            .ok();
    }
    ui
}

/// Reads `uw-options.ini` in `dir` (created there on first start) and starts
/// the patcher and the borderless watcher it asks for. `game_dir` is the
/// title's folder, for the version check (its `MicrosoftGame.Config`).
/// Call once, before the title is mapped.
pub fn start(dir: PathBuf, game_dir: Option<PathBuf>) -> Started {
    start_at(dir, game_dir, None)
}

/// [`start`] uses VODKA's pools where they cover the ini settings. With
/// an explicit `custom` size, always use VODKA's pools and apply only
/// the resolution, aspect and UI patches at that size, for VODKA's own
/// Resolution option asking for a size the title does not list (3440x1440 or 16:10).
/// `uw-options.ini` is then neither read nor made, and the back-buffer
/// block, the render-target heaps and the page pool are left to VODKA
/// ([`options::Options::hosted`]).
fn init_options(dir: &PathBuf, game_dir: Option<PathBuf>, custom: Option<(u32, u32)>) -> (options::Options, Option<(u32, u32)>) {
    setup_dir(dir, game_dir);
    let o = resolve_options(custom, options::options);
    let ui = activate_runtime_effects(&o);
    (o, ui)
}

pub fn start_at(dir: PathBuf, game_dir: Option<PathBuf>, custom: Option<(u32, u32)>) -> Started {
    let (o, ui) = init_options(&dir, game_dir, custom);
    let patching = patches::wanted(&o) && {
        let o2 = o.clone();
        std::thread::Builder::new()
            .name("ultrawide-patcher".into())
            .spawn(move || patches::memory_patcher(o2))
            .is_ok()
    };
    Started { res: o.res, ui, hosted: o.hosted, patching, ini: dir.join("uw-options.ini") }
}

/// Resolves ultrawide options like [`start_at`] and stores them for a later
/// synchronous [`apply_to_image`] call on the loader thread, without spawning
/// the detached background polling thread.
pub fn prepare_at(dir: PathBuf, game_dir: Option<PathBuf>, custom: Option<(u32, u32)>) -> Started {
    let (o, ui) = init_options(&dir, game_dir, custom);
    let patching = patches::wanted(&o);
    if patching {
        patches::store_pending(o.clone());
    }
    Started { res: o.res, ui, hosted: o.hosted, patching, ini: dir.join("uw-options.ini") }
}

/// Single-pass selection and activation for `apps/larp`: evaluates `uw-options.ini`
/// vs an unlisted `LARP_RESOLUTION` preset without duplicate side effects, then
/// activates the chosen mode once.
pub fn prepare_selected(
    dir: PathBuf,
    game_dir: Option<PathBuf>,
    toggled: bool,
    unlisted: Option<(u32, u32)>,
) -> Option<(Started, ModeSource)> {
    if !toggled && unlisted.is_none() {
        return None;
    }
    setup_dir(&dir, game_dir);
    let (o, source) = select_options(toggled, unlisted, options::options)?;
    let ui = activate_runtime_effects(&o);
    let patching = patches::wanted(&o);
    if patching {
        patches::store_pending(o.clone());
    }
    Some((
        Started {
            res: o.res,
            ui,
            hosted: o.hosted,
            patching,
            ini: dir.join("uw-options.ini"),
        },
        source,
    ))
}

/// Synchronously applies the patches prepared by [`prepare_at`] directly to
/// the mapped title image at `base` on the calling thread, settling the gate.
pub fn apply_to_image(base: usize) -> bool {
    patches::apply_to_image(base)
}

/// Returns the original `(ptr, len)` of the unwidened compute shader container
/// when `(ptr, len)` matches an active widened container on the current thread.
pub fn original_for_widened(ptr: *const u8, len: usize) -> Option<(*const u8, usize)> {
    tiles::original_for_widened(ptr, len)
}

/// VODKA: whether the patches [`start_at`] asked for are in the game, for
/// sizing memory from them: true once every patch of its list is written
/// (waiting while they are being written); otherwise false, and the
/// patcher then writes none for the rest of the run (no late patch to a
/// size the host has already gone without). Call once the game image is
/// loaded, before what depends on the answer.
pub fn settle() -> bool {
    patches::GATE.settle()
}

/// The size the UI is laid out at for a `res` output with the default
/// `hud_scale`, including the pause map adjustment, which the Series S
/// UI plane's target is sized to:
/// VODKA's back-buffer budget for a [`start_at`] `hosted` run makes room for it.
pub fn ui_size(res: (u32, u32)) -> (u32, u32) {
    let o = options::Options {
        res: Some(res),
        ..Default::default()
    };
    patches::ui_size(&o).unwrap_or(res)
}

#[cfg(test)]
mod tests {
    use super::{ModeSource, options, patches, resolve_options, select_options};

    #[test]
    fn toggle_path_is_hosted_while_preserving_ini_options() {
        let ini_opts = options::Options {
            res: Some((3440, 1440)),
            fov: Some(1.15),
            hud_scale: Some(0.8),
            loading_fill: true,
            hosted: false,
            ..Default::default()
        };
        let resolved = resolve_options(None, || ini_opts);
        assert!(resolved.hosted);
        assert_eq!(resolved.res, Some((3440, 1440)));
        assert_eq!(resolved.fov, Some(1.15));
        assert_eq!(resolved.hud_scale, Some(0.8));
        assert!(resolved.loading_fill);
        assert_eq!(patches::ui_size(&resolved), Some((6450, 2700)));
    }

    #[test]
    fn oversized_ui_keeps_the_mods_pools_and_scale() {
        let resolved = resolve_options(None, || options::Options {
            res: Some((5120, 2160)),
            hud_scale: Some(0.8),
            ..Default::default()
        });
        assert!(!resolved.hosted);
        assert_eq!(patches::ui_size(&resolved), Some((6400, 2700)));
    }

    #[test]
    fn explicit_hosted_size_ignores_ini_options() {
        let mut called = false;
        let resolved = resolve_options(Some((2560, 1600)), || {
            called = true;
            options::Options { res: Some((3440, 1440)), ..Default::default() }
        });
        assert!(!called);
        assert!(resolved.hosted);
        assert_eq!(resolved.res, Some((2560, 1600)));
        assert_eq!(resolved.hud_scale, None);
        assert_eq!(patches::ui_size(&resolved), Some((3840, 2400)));
    }

    #[test]
    fn select_options_prefers_ini_when_res_set_and_cleanly_falls_back_to_preset() {
        // Ini has 5120x1440 (auto_res) -> overrides unlisted 3440x1440 preset.
        let (chosen, source) = select_options(true, Some((3440, 1440)), || options::Options {
            res: Some((5120, 1440)),
            borderless: options::Borderless::Fit,
            disable_upscaling: options::DisableUpscaling::Game,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(source, ModeSource::Ini);
        assert_eq!(chosen.res, Some((5120, 1440)));
        assert_eq!(chosen.borderless, options::Borderless::Fit);

        // Ini has no resolution (auto_res = false, res empty), unlisted preset present ->
        // falls back to preset WITHOUT retaining ini borderless/disable_upscaling side effects.
        let (fallback, source) = select_options(true, Some((3440, 1440)), || options::Options {
            res: None,
            borderless: options::Borderless::Stretch,
            disable_upscaling: options::DisableUpscaling::Full,
            ..Default::default()
        })
        .unwrap();
        assert_eq!(source, ModeSource::Preset((3440, 1440)));
        assert_eq!(fallback.res, Some((3440, 1440)));
        assert!(fallback.hosted);
        assert_eq!(fallback.borderless, options::Borderless::Off);
        assert_eq!(fallback.disable_upscaling, options::DisableUpscaling::Off);

        // Toggle off with unlisted preset -> never reads ini.
        let (preset, source) =
            select_options(false, Some((2560, 1600)), || panic!("must not read ini")).unwrap();
        assert_eq!(source, ModeSource::Preset((2560, 1600)));
        assert_eq!(preset.res, Some((2560, 1600)));

        // Neither toggle nor unlisted preset -> None.
        assert!(select_options(false, None, || panic!("must not read ini")).is_none());
    }
}
