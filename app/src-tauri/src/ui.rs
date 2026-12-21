//! The overlay and settings windows, the tray icon and the global hotkeys.
//!
//! The overlay is a separate, transparent, topmost window that ignores the mouse. It never
//! touches the game process: interact mode only switches mouse handling and window focus.

use tauri::{
    menu::{MenuBuilder, MenuItemBuilder},
    tray::TrayIconBuilder,
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow,
    WebviewWindowBuilder,
};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::settings::{self, Settings, HOTKEY_ACTIONS};
use crate::state::{lock, AppState};

pub const OVERLAY: &str = "overlay";
pub const SETTINGS: &str = "settings";

/// Creates the overlay over the whole primary monitor.
pub fn create_overlay(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    let window = WebviewWindowBuilder::new(app, OVERLAY, WebviewUrl::App("overlay.html".into()))
        .title("SC HUD Extras")
        .transparent(true)
        .decorations(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .focused(false)
        .visible(false)
        .build()?;
    if let Some(monitor) = window.primary_monitor()?.or(window.current_monitor()?) {
        let pos = monitor.position();
        let size = monitor.size();
        window.set_position(PhysicalPosition::new(pos.x, pos.y))?;
        window.set_size(PhysicalSize::new(size.width, size.height))?;
    }
    window.set_ignore_cursor_events(true)?;
    window.show()?;
    strip_frame(&window);
    Ok(window)
}

/// Makes the overlay a plain popup with no title bar, buttons or border. Without this Windows
/// can draw an old-style frame around the whole screen when the overlay gets focus.
#[cfg(windows)]
pub fn strip_frame(window: &WebviewWindow) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        GetWindowLongPtrW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, GWL_STYLE, SWP_FRAMECHANGED,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, WS_CAPTION,
        WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
    };
    let Ok(handle) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(handle.0);
    // SAFETY: our own live overlay window; the guard is installed once (same id replaces it).
    unsafe {
        let _ = windows::Win32::UI::Shell::SetWindowSubclass(hwnd, Some(frame_guard), 1, 0);
    }
    // SAFETY: our own live overlay window; only its frame style bits change.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let frame = WS_CAPTION.0 | WS_THICKFRAME.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0 | WS_MAXIMIZEBOX.0;
        SetWindowLongPtrW(hwnd, GWL_STYLE, ((style & !frame) | WS_POPUP.0) as isize);
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, overlay_ex_style(ex) as isize);
        let _ = SetWindowPos(
            hwnd,
            None,
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );
    }
}

/// Whether the overlay lets the mouse through (off only in interact mode).
static CLICK_THROUGH: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// The overlay's extended style: always layered with no frame edges, and click-through unless
/// in interact mode. Set here rather than left to the window library, which dropped the
/// layered style in interact mode (showing a white title strip) and didn't always put
/// click-through back.
#[cfg(windows)]
fn overlay_ex_style(ex: u32) -> u32 {
    use windows::Win32::UI::WindowsAndMessaging::{
        WS_EX_APPWINDOW, WS_EX_CLIENTEDGE, WS_EX_DLGMODALFRAME, WS_EX_LAYERED, WS_EX_TRANSPARENT,
        WS_EX_WINDOWEDGE,
    };
    let edges = WS_EX_APPWINDOW.0 | WS_EX_CLIENTEDGE.0 | WS_EX_DLGMODALFRAME.0 | WS_EX_WINDOWEDGE.0;
    let ex = (ex & !edges) | WS_EX_LAYERED.0;
    if CLICK_THROUGH.load(std::sync::atomic::Ordering::Relaxed) {
        ex | WS_EX_TRANSPARENT.0
    } else {
        ex & !WS_EX_TRANSPARENT.0
    }
}

/// The window library rewrites the overlay's styles (adding a caption) whenever it changes a
/// window flag, such as when interact mode frees the mouse. This drops the frame bits from every
/// style change before Windows applies it, so no frame can ever be drawn.
#[cfg(windows)]
unsafe extern "system" fn frame_guard(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
    _id: usize,
    _data: usize,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::UI::WindowsAndMessaging::{
        GWL_EXSTYLE, GWL_STYLE, STYLESTRUCT, WM_STYLECHANGING, WS_CAPTION, WS_MAXIMIZEBOX, WS_MINIMIZEBOX,
        WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
    };
    if msg == WM_STYLECHANGING && wparam.0 as i32 == GWL_STYLE.0 {
        // SAFETY: for WM_STYLECHANGING, lparam points to the STYLESTRUCT being applied.
        let change = unsafe { &mut *(lparam.0 as *mut STYLESTRUCT) };
        let frame = WS_CAPTION.0 | WS_THICKFRAME.0 | WS_SYSMENU.0 | WS_MINIMIZEBOX.0 | WS_MAXIMIZEBOX.0;
        change.styleNew = (change.styleNew & !frame) | WS_POPUP.0;
    } else if msg == WM_STYLECHANGING && wparam.0 as i32 == GWL_EXSTYLE.0 {
        // SAFETY: as above.
        let change = unsafe { &mut *(lparam.0 as *mut STYLESTRUCT) };
        change.styleNew = overlay_ex_style(change.styleNew);
    }
    // SAFETY: hands the message on to the window's own procedure.
    unsafe { windows::Win32::UI::Shell::DefSubclassProc(hwnd, msg, wparam, lparam) }
}

#[cfg(not(windows))]
pub fn strip_frame(_window: &WebviewWindow) {}

/// Opens the settings window, or brings it forward.
pub fn open_settings(app: &AppHandle) {
    open_hub(app, "home");
}

/// The hub: one window with every page (status and quick switches, settings, sessions,
/// updates). `page` is the page to show.
pub fn open_hub(app: &AppHandle, page: &str) {
    // With the game running it must open above the game and the overlay; otherwise it's a normal
    // window. Either way it stops being on top once you click another window (see below).
    let on_top = {
        let state = app.state::<AppState>();
        let running = lock(&state.ui).game_running;
        running || state.mock
    };
    if let Some(window) = app.get_webview_window(SETTINGS) {
        let _ = window.unminimize();
        let _ = window.set_always_on_top(on_top);
        let _ = window.show();
        let _ = window.set_focus();
        let _ = window.emit("hub-page", page);
        return;
    }
    let url = format!("settings.html#{page}");
    let built = WebviewWindowBuilder::new(app, SETTINGS, WebviewUrl::App(url.into()))
        .title("SC HUD Extras")
        .inner_size(1000.0, 760.0)
        .min_inner_size(760.0, 560.0)
        // Our own title bar, so the whole window shares the HUD style.
        .decorations(false)
        .background_color(tauri::window::Color(5, 11, 16, 255))
        .always_on_top(on_top)
        .center()
        .build();
    match built {
        // Clicking the game (or the overlay) keeps the hub on top of it; clicking any other window
        // drops "on top", so the hub then behaves like a normal window.
        Ok(window) => {
            let w = window.clone();
            let handle = app.clone();
            window.on_window_event(move |event| match event {
                tauri::WindowEvent::Focused(false) => {
                    // Look a moment later, once Windows has finished switching windows.
                    let (w, handle) = (w.clone(), handle.clone());
                    std::thread::spawn(move || {
                        std::thread::sleep(std::time::Duration::from_millis(150));
                        let keep = game_or_us_in_front(&handle);
                        let _ = w.set_always_on_top(keep);
                    });
                }
                tauri::WindowEvent::Focused(true) => {
                    let running = lock(&handle.state::<AppState>().ui).game_running;
                    if running {
                        let _ = w.set_always_on_top(true);
                    }
                }
                _ => {}
            });
        }
        Err(e) => eprintln!("[hub] could not open the window: {e}"),
    }
}

/// The session recap: the hub's Sessions page.
pub fn open_recap(app: &AppHandle) {
    open_hub(app, "sessions");
}

/// Turns interact mode on or off. On: the overlay takes the mouse and focus. Off: it ignores
/// the mouse again and gives focus back to the window that had it (normally the game).
pub fn set_interact(app: &AppHandle, on: bool) {
    let state = app.state::<AppState>();
    let Some(window) = app.get_webview_window(OVERLAY) else {
        return;
    };
    let mut ui = lock(&state.ui);
    if ui.interact == on {
        return;
    }
    ui.interact = on;
    if on {
        ui.hidden = false;
        ui.previous_foreground = foreground_window();
        CLICK_THROUGH.store(false, std::sync::atomic::Ordering::Relaxed);
        let _ = window.set_ignore_cursor_events(false);
        let _ = window.set_focus();
        strip_frame(&window);
    } else {
        CLICK_THROUGH.store(true, std::sync::atomic::Ordering::Relaxed);
        let _ = window.set_ignore_cursor_events(true);
        strip_frame(&window);
        restore_foreground(ui.previous_foreground);
        ui.previous_foreground = 0;
    }
    drop(ui);
    let _ = app.emit("interact-mode", on);
}

pub fn toggle_interact(app: &AppHandle) {
    let on = lock(&app.state::<AppState>().ui).interact;
    set_interact(app, !on);
}

/// Flips a yes/no setting from a hotkey or the tray, saves it and tells the windows.
pub fn toggle_setting(app: &AppHandle, flip: fn(&mut Settings)) {
    let state = app.state::<AppState>();
    let settings = {
        let mut current = lock(&state.settings);
        flip(&mut current);
        current.clone()
    };
    if let Err(e) = settings::save(app, &settings) {
        eprintln!("[settings] could not save: {e}");
    }
    let _ = app.emit("settings-changed", &settings);
}

/// Keeps the overlay out of screenshots, recordings and streams, or lets it back in.
/// Uses SetWindowDisplayAffinity on our own window only.
#[cfg(windows)]
pub fn apply_capture(app: &AppHandle, hide: bool) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowDisplayAffinity, WDA_EXCLUDEFROMCAPTURE, WDA_NONE,
    };
    let Some(window) = app.get_webview_window(OVERLAY) else {
        return;
    };
    let Ok(handle) = window.hwnd() else {
        return;
    };
    let hwnd = HWND(handle.0);
    let affinity = if hide { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE };
    // SAFETY: the handle is our own live overlay window.
    if let Err(e) = unsafe { SetWindowDisplayAffinity(hwnd, affinity) } {
        eprintln!("[overlay] could not change capture visibility: {e}");
    }
}

#[cfg(not(windows))]
pub fn apply_capture(_app: &AppHandle, _hide: bool) {}

/// Turns starting with Windows on or off.
pub fn apply_autostart(app: &AppHandle, on: bool) -> Result<(), String> {
    use tauri_plugin_autostart::ManagerExt;
    let launcher = app.autolaunch();
    // Enabling again is fine: it rewrites the entry, which adds --autostart to entries made by
    // older versions.
    if !on && !launcher.is_enabled().unwrap_or(false) {
        return Ok(());
    }
    let result = if on { launcher.enable() } else { launcher.disable() };
    result.map_err(|e| format!("Couldn't change start with Windows: {e}"))
}

/// Hides or shows everything on the overlay.
pub fn toggle_hidden(app: &AppHandle) {
    let state = app.state::<AppState>();
    let hidden = {
        let mut ui = lock(&state.ui);
        ui.hidden = !ui.hidden;
        ui.hidden
    };
    if hidden {
        set_interact(app, false);
    }
    let _ = app.emit("overlay-hidden", hidden);
}

/// True when the window in front belongs to Star Citizen or to this app. Reads only the window's
/// process id (an OS call); nothing touches the game.
#[cfg(windows)]
fn game_or_us_in_front(app: &AppHandle) -> bool {
    use windows::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId};
    let mut pid = 0u32;
    // SAFETY: GetForegroundWindow takes no arguments; GetWindowThreadProcessId writes one u32.
    unsafe {
        GetWindowThreadProcessId(GetForegroundWindow(), Some(&mut pid));
    }
    if pid == 0 {
        return false;
    }
    let state = app.state::<AppState>();
    let game = lock(&state.ui).game_pid;
    pid == std::process::id() || game == Some(pid) || state.mock
}

#[cfg(not(windows))]
fn game_or_us_in_front(_app: &AppHandle) -> bool {
    false
}

#[cfg(windows)]
fn foreground_window() -> isize {
    use windows::Win32::UI::WindowsAndMessaging::GetForegroundWindow;
    // SAFETY: no arguments; returns a handle or null.
    unsafe { GetForegroundWindow().0 as isize }
}

#[cfg(windows)]
fn restore_foreground(handle: isize) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{IsWindow, SetForegroundWindow};
    if handle == 0 {
        return;
    }
    let hwnd = HWND(handle as *mut core::ffi::c_void);
    // SAFETY: IsWindow checks the handle is still a window before it gets focus.
    unsafe {
        if IsWindow(Some(hwnd)).as_bool() {
            let _ = SetForegroundWindow(hwnd);
        }
    }
}

#[cfg(not(windows))]
fn foreground_window() -> isize {
    0
}

#[cfg(not(windows))]
fn restore_foreground(_handle: isize) {}

/// Registers the hotkeys from settings, replacing any registered before.
/// Returns the hotkeys that couldn't be registered (usually taken by another app).
pub fn apply_hotkeys(app: &AppHandle, settings: &Settings) -> Vec<settings::HotkeyIssue> {
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();
    // The keyboard hook works while the game has focus; normal hotkeys don't.
    let hook = settings.keyboard_hook && crate::keyhook::start(app, run_hotkey);
    let mut combos = Vec::new();
    let mut failed = Vec::new();
    for action in HOTKEY_ACTIONS {
        let text = settings.hotkeys.get(action.id).map_or("", String::as_str);
        let Some(shortcut) = settings::parse(text) else {
            continue;
        };
        let id = action.id;
        if hook {
            if let Some(vk) = crate::keyhook::vk_for(&shortcut.key.to_string()) {
                use tauri_plugin_global_shortcut::Modifiers;
                let m = shortcut.mods;
                let mut mods = 0;
                if m.contains(Modifiers::CONTROL) {
                    mods |= crate::keyhook::CTRL;
                }
                if m.contains(Modifiers::SHIFT) {
                    mods |= crate::keyhook::SHIFT;
                }
                if m.contains(Modifiers::ALT) {
                    mods |= crate::keyhook::ALT;
                }
                if m.contains(Modifiers::SUPER) {
                    mods |= crate::keyhook::WIN;
                }
                combos.push(crate::keyhook::Combo { mods, vk, id });
                continue;
            }
        }
        let result = shortcuts.on_shortcut(shortcut, move |app, _, event| {
            if event.state == ShortcutState::Pressed {
                run_hotkey(app, id);
            }
        });
        if let Err(e) = result {
            failed.push(settings::HotkeyIssue {
                id: id.to_owned(),
                level: "error",
                message: format!("Couldn't register {text}: another app may use it ({e})."),
            });
        }
    }
    crate::keyhook::set_combos(combos);
    failed
}

/// Runs a hotkey's action.
pub fn run_hotkey(app: &AppHandle, id: &str) {
    match id {
        "interact" => toggle_interact(app),
        "hideAll" => toggle_hidden(app),
        "alertOnly" => toggle_setting(app, |s| s.alert_only = !s.alert_only),
        "minimal" => toggle_setting(app, |s| s.minimal = !s.minimal),
        "notes" => toggle_setting(app, |s| s.show_notes = !s.show_notes),
        "hauling" => toggle_setting(app, |s| s.hauling_mode = !s.hauling_mode),
        "tickNote" => {
            let _ = app.emit_to(OVERLAY, "notes-tick", ());
        }
        "streamer" => toggle_setting(app, |s| s.streamer_mode = !s.streamer_mode),
        _ => {}
    }
}

/// Stops all hotkeys, so the settings window can record a key that is bound now.
pub fn suspend_hotkeys(app: &AppHandle) {
    crate::keyhook::set_combos(Vec::new());
    let _ = app.global_shortcut().unregister_all();
}

/// The tray icon and its menu.
pub fn create_tray(app: &AppHandle, mock: bool) -> tauri::Result<()> {
    let open = MenuItemBuilder::with_id("settings", "Open SC HUD Extras").build(app)?;
    let hide = MenuItemBuilder::with_id("hide", "Hide / show overlay").build(app)?;
    let reconnect_label = if mock { "Replay mock scenario" } else { "Reconnect to game" };
    let reconnect = MenuItemBuilder::with_id("reconnect", reconnect_label).build(app)?;
    let update = MenuItemBuilder::with_id("update", "Check for updates…").build(app)?;
    app.state::<crate::updates::Updates>().set_tray_item(update.clone());
    let quit = MenuItemBuilder::with_id("quit", "Quit").build(app)?;
    // Everything else lives in the hub; the tray keeps only the essentials.
    let menu = MenuBuilder::new(app)
        .items(&[&open, &hide, &reconnect])
        .separator()
        .item(&update)
        .item(&quit)
        .build()?;
    let mut tray = TrayIconBuilder::with_id("main")
        .tooltip("SC HUD Extras (unofficial)")
        .menu(&menu)
        // A left click opens the hub; the menu stays on right click.
        .show_menu_on_left_click(false)
        .on_tray_icon_event(|tray, event| {
            if let tauri::tray::TrayIconEvent::Click { button: tauri::tray::MouseButton::Left, button_state: tauri::tray::MouseButtonState::Up, .. } = event {
                open_settings(tray.app_handle());
            }
        })
        .on_menu_event(|app, event| match event.id().as_ref() {
            "settings" => open_settings(app),
            "recap" => open_recap(app),
            "interact" => toggle_interact(app),
            "hide" => toggle_hidden(app),
            "alert_only" => toggle_setting(app, |s| s.alert_only = !s.alert_only),
            "minimal" => toggle_setting(app, |s| s.minimal = !s.minimal),
            "notes" => toggle_setting(app, |s| s.show_notes = !s.show_notes),
            "hauling" => toggle_setting(app, |s| s.hauling_mode = !s.hauling_mode),
            "streamer" => toggle_setting(app, |s| s.streamer_mode = !s.streamer_mode),
            "reset_layout" => {
                let _ = app.emit("layout-reset", ());
            }
            "reconnect" => app.state::<AppState>().reconnect.notify_one(),
            "update" => open_hub(app, "updates"),
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}
