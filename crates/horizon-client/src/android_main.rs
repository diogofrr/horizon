//! Horizon on Android: the crate root of `horizon-android` (a NativeActivity
//! cdylib, ANDROID.md). It sits beside `main.rs` so `mod game;` compiles the
//! same game; this file only replaces `main` with `android_main`.
#![cfg(target_os = "android")]
#![allow(dead_code)]
mod android_msa;
mod android_setup;
use horizon_client::game;

use horizon_client::{crash, logging};
use horizon_client_render::graphics::GraphicsApi;
use winit::platform::android::activity::AndroidApp;

// MOD_API_LEVEL removed in upstream horizon-mod-package

/// The "Horizon" folder in shared storage when the launcher chose it and it can be written.
fn shared_home(internal: &std::path::Path) -> Option<std::path::PathBuf> {
    let path = std::fs::read_to_string(internal.join("home-path.txt")).ok()?;
    let path = std::path::PathBuf::from(path.trim());
    if path.as_os_str().is_empty() || std::fs::create_dir_all(&path).is_err() {
        return None;
    }
    let probe = path.join(".horizon-write-test");
    std::fs::write(&probe, b"1").ok()?;
    let _ = std::fs::remove_file(probe);
    Some(path)
}

/// Called by android-activity on its own thread once the activity starts.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    // The game's home: the app's external files folder
    // (/sdcard/Android/data/dev.horizonlab.horizon/files), which a file manager or
    // `adb push` can reach; internal storage when there is none. The launcher can move it to a
    // "Horizon" folder in the root of the storage (Storage.java), which `home-path.txt` names;
    // used only while it can be written (the all-files permission can be taken back).
    let app_home = app
        .external_data_path()
        .or_else(|| app.internal_data_path())
        .unwrap_or_else(|| "/data/local/tmp/horizon".into());
    let home = app.internal_data_path().and_then(|internal| shared_home(&internal)).unwrap_or_else(|| app_home.clone());
    let _ = std::fs::create_dir_all(&home);
    // SAFETY: nothing else runs yet; the game reads these on this thread.
    unsafe {
        std::env::set_var("HORIZON_HOME", &home);
        if std::env::var_os("HORIZON_RESOURCES").is_none() {
            std::env::set_var("HORIZON_RESOURCES", home.join("resources"));
        }
        std::env::set_var("HOME", &home);
        let cache_base = app
            .internal_data_path()
            .unwrap_or_else(|| home.join(".horizon-internal"));
        std::env::set_var("HORIZON_CACHE", cache_base.join("horizon-cache"));
        log::info!(
            "Horizon: cache at {}",
            cache_base.join("horizon-cache").display()
        );
        std::env::set_var("TMPDIR", app.internal_data_path().unwrap_or(home.clone()).join("tmp"));
        // `spikes.txt` in the game folder (a number of milliseconds) turns on HORIZON_SPIKES:
        // frames slower than that log their timings, without a debug build.
        if let Ok(text) = std::fs::read_to_string(home.join("spikes.txt"))
            && text.trim().parse::<f32>().is_ok()
        {
            std::env::set_var("HORIZON_SPIKES", text.trim());
        }
    }
    let _ = std::fs::create_dir_all(app_home.join("..").join("cache"));
    let _ = std::env::set_current_dir(&home);
    // The folders players drop things into, ready in the Files app's Horizon root.
    for dir in ["saves", "resourcepacks", "mods", "shaderpacks", "horizon-mods"] {
        let _ = std::fs::create_dir_all(home.join(dir));
    }
    logging::init(&home, "Render thread");
    log::info!("Horizon {} (Android) home {}", crash::version(), home.display());
    crash::install(home.clone(), "client");
    android_auto_setup(&home);
    if let Some(internal) = app.internal_data_path() {
        apply_vulkan_driver(&internal);
        apply_safe_mode(&internal, &home);
        android_msa::prepare(&internal, &home);
        // ViaHorizon (the launcher's beta tab): joining 1.20.2–26.2 servers through the
        // protocol adapter.
        if internal.join("no-glow.txt").is_file() {
            // SAFETY: still before the game's threads start.
            unsafe { std::env::set_var("HORIZON_NO_GLOW", "1") };
        }
        if internal.join("viahorizon.txt").is_file() {
            // SAFETY: still before the game's threads start.
            unsafe { std::env::set_var("HORIZON_OLDER_SERVERS", "1") };
            log::info!("ViaHorizon on: servers 1.20.2 to 26.2 can be joined");
        }
    }
    log::info!("CPU: {:?} fast cores of {}", horizon_threads::fast_core_count(), std::thread::available_parallelism().map_or(0, |n| n.get()));
    // Platform socket: main_with installs it on desktop; Android skips main_with.
    if let Err(error) = mod_platform::__private::initialize() {
        log::error!("Horizon: mod instrumentation unavailable: {error}");
    }
    if let Err(error) = horizon_engine_slots::install_platform(horizon_engine_slots::Platform {
        install_packages: mod_platform::__private::install_packages,
        install_registration_data: mod_platform::__private::install_registration_data,
        install_parts: mod_platform::__private::install_parts,
        profiler_is_enabled: mod_platform::__private::profiler::is_enabled,
        profiler_start: mod_platform::__private::profiler::start,
        profiler_stop: mod_platform::__private::profiler::stop,
        profiler_summary: mod_platform::__private::profiler::summary,
        profiler_firefox_profile: mod_platform::__private::profiler::firefox_profile,
        profiler_rotate: mod_platform::__private::profiler::rotate,
        profiler_trace_set: mod_platform::__private::profiler::trace_set,
        profiler_trace_take: mod_platform::__private::profiler::trace_take,
        profiler_set_turn: mod_platform::__private::profiler::set_turn,
    }) {
        log::error!("Horizon: {error}");
    }
    let _ = game::ANDROID_APP.set(app.clone());
    // A panic here is already in the crash report (crash::install). Catch it so the activity is
    // still finished below: a NativeActivity whose loop died shows a dead window otherwise.
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(horizon_client::entry::run_android)) {
        Ok(Err(error)) => {
            log::error!("Horizon: {error}");
            crash::report_error(&home, "client", &*error);
        }
        Ok(Ok(())) => clear_launch_marks(&app),
        Err(_) => log::error!("Horizon: the game thread panicked"),
    }
    logging::flush();
    // Quit Game only leaves the native loop. Finish the activity or the next
    // launch resumes a dead window (black, then it minimizes).
    game::finish_activity();
}

/// Auto-setup for mods and resource packs on Android: enable found mods in
/// `horizon-mods.txt`, activate resource packs in `options.txt`, and clean
/// stale world locks from previous crashes.
fn android_auto_setup(home: &std::path::Path) {
    // 1. Auto-enable any .hmod files found in horizon-mods/
    let mods_dir = home.join("horizon-mods");
    if let Ok(entries) = std::fs::read_dir(&mods_dir) {
        let mod_ids: Vec<String> = entries
            .flatten()
            .filter(|e| {
                e.path()
                    .extension()
                    .is_some_and(|ext| ext == "hmod")
            })
            .filter_map(|e| {
                let bytes = std::fs::read(e.path()).ok()?;
                let cursor = std::io::Cursor::new(bytes);
                let mut zip = zip::ZipArchive::new(cursor).ok()?;
                let toml_text = {
                    let mut f = zip.by_name("horizon-mod.toml").ok()?;
                    let mut s = String::new();
                    std::io::Read::read_to_string(&mut f, &mut s).ok()?;
                    s
                };
                toml_text
                    .lines()
                    .find(|l| l.starts_with("id"))
                    .and_then(|l| l.split('"').nth(1))
                    .map(|s| s.to_owned())
            })
            .collect();
        if !mod_ids.is_empty() {
            let mods_txt = home.join("horizon-mods.txt");
            let existing = std::fs::read_to_string(&mods_txt).unwrap_or_default();
            let mut lines: Vec<String> = existing.lines().map(|l| l.to_owned()).collect();
            for id in &mod_ids {
                let key = format!("mod.{id}:");
                if !lines.iter().any(|l| l.starts_with(&key)) {
                    lines.push(format!("mod.{id}:true"));
                    log::info!("Horizon: auto-enabled mod {id}");
                }
            }
            let _ = std::fs::write(&mods_txt, lines.join("\n") + "\n");
            log::info!(
                "Horizon: {} mod(s) in horizon-mods/, horizon-mods.txt has {} entries",
                mod_ids.len(),
                lines.len()
            );
        }
    }

    // 2. Auto-activate resource packs from resourcepacks/
    let rp_dir = home.join("resourcepacks");
    if let Ok(entries) = std::fs::read_dir(&rp_dir) {
        let packs: Vec<String> = entries
            .flatten()
            .filter(|e| {
                let p = e.path();
                p.extension()
                    .is_some_and(|ext| ext == "zip" || ext == "jar")
                    || (p.is_dir() && p.join("pack.mcmeta").is_file())
            })
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();
        if !packs.is_empty() {
            let options_path = home.join("options.txt");
            let options_text = std::fs::read_to_string(&options_path).unwrap_or_default();
            let pack_entries: Vec<String> = std::iter::once("\"vanilla\"".to_owned())
                .chain(packs.iter().map(|p| format!("\"file/{p}\"")))
                .collect();
            let pack_line = format!("resourcePacks:[{}]", pack_entries.join(","));
            // Also mark all mod packs as accepted-incompatible so the game
            // loads them without a manual confirmation prompt (mod jars
            // typically have a pack_format far below Horizon's).
            let incompat_entries: Vec<String> =
                packs.iter().map(|p| format!("\"file/{p}\"")).collect();
            let incompat_line =
                format!("incompatibleResourcePacks:[{}]", incompat_entries.join(","));
            let current_rp = options_text
                .lines()
                .find(|l| l.starts_with("resourcePacks:"))
                .unwrap_or("");
            let current_incompat = options_text
                .lines()
                .find(|l| l.starts_with("incompatibleResourcePacks:"))
                .unwrap_or("");
            if current_rp != pack_line || current_incompat != incompat_line {
                for pack in &packs {
                    log::info!("Horizon: ensuring resource pack {pack} is active");
                }
                let mut new_options = String::new();
                let mut replaced_rp = false;
                let mut replaced_incompat = false;
                for line in options_text.lines() {
                    if line.starts_with("resourcePacks:") {
                        new_options.push_str(&pack_line);
                        replaced_rp = true;
                    } else if line.starts_with("incompatibleResourcePacks:") {
                        new_options.push_str(&incompat_line);
                        replaced_incompat = true;
                    } else {
                        new_options.push_str(line);
                    }
                    new_options.push('\n');
                }
                if !replaced_rp {
                    new_options.push_str(&pack_line);
                    new_options.push('\n');
                }
                if !replaced_incompat {
                    new_options.push_str(&incompat_line);
                    new_options.push('\n');
                }
                let _ = std::fs::write(&options_path, &new_options);
                log::info!("Horizon: options.txt updated with {} resource pack(s)", packs.len());
            }
            log::info!("Horizon: {} resource pack(s) in resourcepacks/", packs.len());
        }
    }

    // 3. Remove stale .horizon-cache from shared storage (permission denied there)
    let old_cache = home.join(".horizon-cache");
    if old_cache.is_dir() {
        log::info!("Horizon: removing old .horizon-cache from shared storage");
        let _ = std::fs::remove_dir_all(&old_cache);
    }

    // 4. Clean stale session.lock files from crashed worlds
    let saves_dir = home.join("saves");
    if let Ok(entries) = std::fs::read_dir(&saves_dir) {
        for entry in entries.flatten() {
            let lock = entry.path().join("session.lock");
            if lock.is_file() {
                let _ = std::fs::remove_file(&lock);
                log::info!(
                    "Horizon: cleaned stale session.lock in {}",
                    entry.file_name().to_string_lossy()
                );
            }
        }
    }

    // 5. Write a debug summary to horizon-debug.txt
    let debug_path = home.join("horizon-debug.txt");
    let mut debug = String::new();
    debug.push_str(&format!(
        "Horizon Debug — {}\n",
        chrono::Local::now().format("%Y-%m-%d %H:%M:%S")
    ));
    debug.push_str(&format!("Home: {}\n", home.display()));
    if let Ok(cache) = std::env::var("HORIZON_CACHE") {
        debug.push_str(&format!("Cache: {cache}\n"));
    } else {
        debug.push_str("Cache: NOT SET\n");
    }
    debug.push('\n');
    debug.push_str("=== horizon-mods/ ===\n");
    if let Ok(entries) = std::fs::read_dir(home.join("horizon-mods")) {
        for e in entries.flatten() {
            debug.push_str(&format!("  {}\n", e.file_name().to_string_lossy()));
        }
    }
    debug.push_str("\n=== resourcepacks/ ===\n");
    if let Ok(entries) = std::fs::read_dir(home.join("resourcepacks")) {
        for e in entries.flatten() {
            debug.push_str(&format!("  {}\n", e.file_name().to_string_lossy()));
        }
    }
    debug.push_str("\n=== horizon-mods.txt ===\n");
    if let Ok(text) = std::fs::read_to_string(home.join("horizon-mods.txt")) {
        debug.push_str(&text);
    } else {
        debug.push_str("(not found)\n");
    }
    debug.push_str("\n=== options.txt (resourcePacks) ===\n");
    if let Ok(text) = std::fs::read_to_string(home.join("options.txt")) {
        for line in text.lines() {
            if line.starts_with("resourcePacks:") {
                debug.push_str(line);
                debug.push('\n');
            }
        }
    } else {
        debug.push_str("(not found)\n");
    }
    let _ = std::fs::write(&debug_path, &debug);
    log::info!("Horizon: debug summary written to horizon-debug.txt");
}

/// `vulkan-driver.txt` in internal storage (Profile -> Graphics driver, experimental) names a
/// custom Vulkan driver `.so` (Turnip). The renderer opens it itself and goes back to the system
/// driver when it can't (wgpu-hal `vulkan/instance.rs`).
///
/// A launch that dies before the game has been up for a while leaves `vulkan-driver.pending`
/// behind; the next launch sees it, turns the custom driver off and leaves a note for the
/// profile screen, so a bad driver can never lock the game out.
fn apply_vulkan_driver(internal: &std::path::Path) {
    let choice = internal.join("vulkan-driver.txt");
    let pending = internal.join("vulkan-driver.pending");
    if pending.exists() {
        let _ = std::fs::remove_file(&pending);
        if choice.exists() {
            log::warn!("Horizon: the custom Vulkan driver did not start last time; back to the system driver");
            let _ = std::fs::rename(&choice, internal.join("vulkan-driver.failed"));
            return;
        }
    }
    let Ok(text) = std::fs::read_to_string(&choice) else {
        return;
    };
    let path = text.trim();
    if path.is_empty() {
        return;
    }
    if !std::path::Path::new(path).is_file() {
        log::warn!("Horizon: Vulkan driver missing: {path}");
        return;
    }
    let _ = std::fs::write(&pending, b"1");
    log::info!("Horizon: custom Vulkan driver {path}");
    // SAFETY: still before any other thread starts.
    unsafe { std::env::set_var("HORIZON_VULKAN_LIB", path) };
    let pending = pending.clone();
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_secs(25));
        let _ = std::fs::remove_file(pending);
    });
}

/// The player quit on purpose: however short the launch, it did not fail. Without this, opening
/// the game and quitting twice within 25 seconds turned safe start on.
fn clear_launch_marks(app: &AndroidApp) {
    if let Some(internal) = app.internal_data_path() {
        let _ = std::fs::remove_file(internal.join("launch.pending"));
        let _ = std::fs::remove_file(internal.join("vulkan-driver.pending"));
    }
}

/// Safe start: a launch that died within its first 25 seconds (with the system driver)
/// leaves `launch.pending`; after two such launches in a row the next ones start on
/// OpenGL ES with GPU occlusion culling off. Some drivers (Adreno 740 on certain firmware,
/// Mali on old Android) fail inside Vulkan before the first frame. `safe-mode.txt` in
/// internal storage keeps it on until the profile screen's "Try Vulkan again" deletes it, or
/// the player picks another graphics API in the video settings than the one that failed
/// (`safe-mode.txt` names it): that one is tried, and two more failed launches bring safe
/// start back.
fn apply_safe_mode(internal: &std::path::Path, home: &std::path::Path) {
    let pending = internal.join("launch.pending");
    let forced = internal.join("safe-mode.txt");
    let mut failures: u32 = std::fs::read_to_string(&pending)
        .ok()
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0);
    let chosen = chosen_api(home);
    let version = crash::version();
    if let Ok(note) = std::fs::read_to_string(&forced)
        && note.lines().find_map(|l| l.strip_prefix("version:")) != Some(version.as_str())
        && chosen != GraphicsApi::OpenGl
    {
        // Safe start from another release: this one may have fixed what failed. Tried once; a
        // single failure brings safe start back.
        log::info!("Horizon: safe start was from another version; trying {} again", chosen.label());
        let _ = std::fs::remove_file(&forced);
        failures = 1;
    }
    if let Ok(note) = std::fs::read_to_string(&forced) {
        // A note from before 0.4.6 names no API: only Vulkan picked since lifts it.
        let failed = note
            .lines()
            .find_map(|l| l.strip_prefix("api:"))
            .map(|name| GraphicsApi::from_name(name).unwrap_or_default());
        let changed = match failed {
            Some(failed) => failed != chosen,
            None => chosen == GraphicsApi::Vulkan,
        };
        if chosen != GraphicsApi::OpenGl && changed {
            log::info!(
                "Horizon: {} picked in the video settings after safe start; trying it again",
                chosen.label()
            );
            let _ = std::fs::remove_file(&forced);
            failures = 0;
        }
    }
    let safe = forced.exists() || failures >= 2;
    if failures >= 2 && !forced.exists() {
        let _ = std::fs::write(
            &forced,
            format!(
                "Vulkan failed to start twice; delete this file to try it again\napi:{}\nversion:{}\n",
                chosen.name(),
                version
            ),
        );
    }
    if safe && std::env::var_os("HORIZON_GRAPHICS_API").is_none() {
        log::warn!("Horizon: safe start (OpenGL ES, no GPU culling) after {failures} failed launches");
        // SAFETY: still before any other thread starts.
        unsafe {
            std::env::set_var("HORIZON_GRAPHICS_API", "opengl");
            std::env::set_var("HORIZON_GPU_CULL", "0");
        }
    }
    let _ = std::fs::write(&pending, format!("{}", failures + 1));
    // Cleared once the renderer has drawn 120 frames (game/perf_log.rs): a launch that dies
    // creating its pipelines counts, however long the loading took.
    // SAFETY: still before any other thread starts.
    unsafe { std::env::set_var("HORIZON_LAUNCH_PENDING", &pending) };
}

/// The graphics API the video settings name (horizon-graphics.txt in the game folder, which
/// `Settings::load` reads beside options.txt), read by the game's own parser: Auto when unset.
fn chosen_api(home: &std::path::Path) -> GraphicsApi {
    std::fs::read_to_string(home.join(horizon_client_render::graphics::FILE))
        .map(|text| horizon_client_render::graphics::Graphics::parse(&text).api)
        .unwrap_or_default()
}
