//! Windows integration: a low-level keyboard hook observes typing, the engine
//! decides on corrections, and a worker thread rewrites the wrong word via
//! Unicode `SendInput` (which needs no layout change) and optionally switches
//! the OS layout so the next word is typed correctly. A tray icon exposes
//! enable/disable and exit.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::Mutex;

use once_cell::sync::Lazy;
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{
    CloseHandle, HANDLE, HINSTANCE, HWND, LPARAM, LRESULT, POINT, WPARAM,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32,
    PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, GetKeyState, GetKeyboardLayout, GetKeyboardLayoutList, RegisterHotKey,
    SendInput, ToUnicodeEx, UnregisterHotKey, HKL, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT,
    KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT,
    VIRTUAL_KEY, VK_BACK, VK_RETURN, VK_TAB,
};
use windows::Win32::UI::Shell::{
    Shell_NotifyIconW, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE, NOTIFYICONDATAW,
};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::config::Config;
use crate::engine::{self, TargetLang};

const WM_TRAYICON: u32 = WM_APP + 1;
const ID_TOGGLE: usize = 1;
const ID_EXIT: usize = 2;
const TRAY_UID: u32 = 1;
/// Ctrl+Alt+Z reverses the most recent correction.
const HOTKEY_UNDO: i32 = 1;

/// Whether auto-correction is currently active.
static ENABLED: AtomicBool = AtomicBool::new(true);
/// Whether to append diagnostics to the log file.
static DEBUG: AtomicBool = AtomicBool::new(false);

struct HookState {
    buffer: String,
    min_len: usize,
    eager: bool,
    eager_len: usize,
    switch_layout: bool,
    blacklist: Vec<String>,
}

static HOOK_STATE: Lazy<Mutex<HookState>> = Lazy::new(|| {
    Mutex::new(HookState {
        buffer: String::new(),
        min_len: 2,
        eager: true,
        eager_len: 5,
        switch_layout: true,
        blacklist: Vec::new(),
    })
});

static JOB_TX: Lazy<Mutex<Option<Sender<Command>>>> = Lazy::new(|| Mutex::new(None));
/// The most recent correction, kept so Ctrl+Alt+Z can reverse it.
static LAST_UNDO: Lazy<Mutex<Option<UndoInfo>>> = Lazy::new(|| Mutex::new(None));

/// A message to the worker thread.
enum Command {
    Correct(Job),
    Undo,
}

/// One correction to apply on the worker thread.
struct Job {
    backspaces: usize,
    text: String,
    trailing_vk: Option<VIRTUAL_KEY>,
    switch_to: Option<TargetLang>,
    undo: Option<UndoInfo>,
}

/// Enough state to reverse a correction: delete what was injected and restore
/// what the user originally typed, switching the layout back.
struct UndoInfo {
    injected: String,
    original: String,
    restore: Option<TargetLang>,
}

fn opposite(t: TargetLang) -> TargetLang {
    match t {
        TargetLang::Thai => TargetLang::English,
        TargetLang::English => TargetLang::Thai,
    }
}

/// Start the application: install the hook, show the tray icon, and run the
/// Windows message loop until the user exits.
pub fn run(config: Config) {
    ENABLED.store(config.enabled, Ordering::SeqCst);
    DEBUG.store(config.debug_log, Ordering::SeqCst);
    {
        let mut st = HOOK_STATE.lock().unwrap();
        st.min_len = config.min_word_len;
        st.eager = config.eager_correct;
        st.eager_len = config.eager_len.max(2);
        st.switch_layout = config.switch_layout;
        st.blacklist = config.app_blacklist.iter().map(|s| s.to_lowercase()).collect();
    }

    let (tx, rx) = mpsc::channel::<Command>();
    *JOB_TX.lock().unwrap() = Some(tx);
    std::thread::spawn(move || worker_loop(rx));

    unsafe {
        let hmodule = GetModuleHandleW(None).expect("GetModuleHandleW failed");
        let hinstance = HINSTANCE(hmodule.0);

        let class_name = w!("TypeThaiHiddenWindow");
        let wc = WNDCLASSW {
            lpfnWndProc: Some(wndproc),
            hInstance: hinstance,
            lpszClassName: class_name,
            ..Default::default()
        };
        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            WINDOW_EX_STYLE(0),
            class_name,
            w!("TypeThai"),
            WINDOW_STYLE(0),
            0,
            0,
            0,
            0,
            None,
            None,
            hinstance,
            None,
        )
        .expect("CreateWindowExW failed");

        add_tray_icon(hwnd);
        let _ = RegisterHotKey(hwnd, HOTKEY_UNDO, MOD_CONTROL | MOD_ALT | MOD_NOREPEAT, b'Z' as u32);

        let hook = SetWindowsHookExW(WH_KEYBOARD_LL, Some(keyboard_proc), hinstance, 0)
            .expect("SetWindowsHookExW failed");

        let mut msg = MSG::default();
        while GetMessageW(&mut msg, None, 0, 0).as_bool() {
            let _ = TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        let _ = UnregisterHotKey(hwnd, HOTKEY_UNDO);
        let _ = UnhookWindowsHookEx(hook);
        remove_tray_icon(hwnd);
    }
}

unsafe fn add_tray_icon(hwnd: HWND) {
    let hicon = load_app_icon();
    let mut nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_UID,
        uFlags: NIF_MESSAGE | NIF_ICON | NIF_TIP,
        uCallbackMessage: WM_TRAYICON,
        hIcon: hicon,
        ..Default::default()
    };
    let tip: Vec<u16> = "VaroTypeThai".encode_utf16().collect();
    nid.szTip[..tip.len()].copy_from_slice(&tip);
    let _ = Shell_NotifyIconW(NIM_ADD, &nid);
}

/// Build the tray icon from the embedded PNG, falling back to the default
/// application icon if decoding fails.
unsafe fn load_app_icon() -> HICON {
    const PNG: &[u8] = include_bytes!("../assets/icon-256.png");
    match CreateIconFromResourceEx(PNG, true, 0x0003_0000, 32, 32, LR_DEFAULTCOLOR) {
        Ok(h) => h,
        Err(_) => LoadIconW(None, IDI_APPLICATION).unwrap_or_default(),
    }
}

unsafe fn remove_tray_icon(hwnd: HWND) {
    let nid = NOTIFYICONDATAW {
        cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
        hWnd: hwnd,
        uID: TRAY_UID,
        ..Default::default()
    };
    let _ = Shell_NotifyIconW(NIM_DELETE, &nid);
}

extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            WM_TRAYICON => {
                let event = (lparam.0 as u32) & 0xFFFF;
                if event == WM_RBUTTONUP || event == WM_LBUTTONUP {
                    show_tray_menu(hwnd);
                }
                LRESULT(0)
            }
            WM_COMMAND => {
                match (wparam.0 & 0xFFFF) as usize {
                    ID_TOGGLE => {
                        let now = !ENABLED.load(Ordering::SeqCst);
                        ENABLED.store(now, Ordering::SeqCst);
                    }
                    ID_EXIT => {
                        remove_tray_icon(hwnd);
                        PostQuitMessage(0);
                    }
                    _ => {}
                }
                LRESULT(0)
            }
            WM_DESTROY => {
                PostQuitMessage(0);
                LRESULT(0)
            }
            WM_HOTKEY => {
                if wparam.0 as i32 == HOTKEY_UNDO {
                    if let Some(tx) = JOB_TX.lock().unwrap().as_ref() {
                        let _ = tx.send(Command::Undo);
                    }
                }
                LRESULT(0)
            }
            _ => DefWindowProcW(hwnd, msg, wparam, lparam),
        }
    }
}

unsafe fn show_tray_menu(hwnd: HWND) {
    let menu = match CreatePopupMenu() {
        Ok(m) => m,
        Err(_) => return,
    };
    let toggle_label = if ENABLED.load(Ordering::SeqCst) {
        w!("Disable")
    } else {
        w!("Enable")
    };
    let _ = AppendMenuW(menu, MF_STRING, ID_TOGGLE, toggle_label);
    let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
    let _ = AppendMenuW(menu, MF_STRING, ID_EXIT, w!("Exit"));

    let mut pt = POINT::default();
    let _ = GetCursorPos(&mut pt);
    let _ = SetForegroundWindow(hwnd);
    let _ = TrackPopupMenu(
        menu,
        TPM_LEFTALIGN | TPM_RIGHTBUTTON,
        pt.x,
        pt.y,
        0,
        hwnd,
        None,
    );
    let _ = DestroyMenu(menu);
}

unsafe extern "system" fn keyboard_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code == HC_ACTION as i32 {
        let kbd = &*(lparam.0 as *const KBDLLHOOKSTRUCT);
        let injected = kbd.flags.0 & LLKHF_INJECTED.0 != 0;
        if !injected {
            let m = wparam.0 as u32;
            if (m == WM_KEYDOWN || m == WM_SYSKEYDOWN) && handle_key_down(kbd) {
                return LRESULT(1); // suppress; worker re-injects the boundary
            }
        }
    }
    CallNextHookEx(None, code, wparam, lparam)
}

/// Returns true if the triggering key should be suppressed (a correction was
/// dispatched and the worker will re-inject the boundary key).
unsafe fn handle_key_down(kbd: &KBDLLHOOKSTRUCT) -> bool {
    let vk = kbd.vkCode;

    if is_modifier(vk) {
        return false;
    }
    // A Ctrl/Alt/Win chord is a shortcut, not text: drop the current word.
    if key_down(0x11) || key_down(0x12) || key_down(0x5B) || key_down(0x5C) {
        HOOK_STATE.lock().unwrap().buffer.clear();
        return false;
    }

    // Word boundaries.
    if vk == VK_RETURN.0 as u32 || vk == VK_TAB.0 as u32 || vk == 0x20 {
        if !ENABLED.load(Ordering::SeqCst) {
            HOOK_STATE.lock().unwrap().buffer.clear();
            return false;
        }
        let (word, min_len, switch_layout) = {
            let mut st = HOOK_STATE.lock().unwrap();
            let word = std::mem::take(&mut st.buffer);
            (word, st.min_len, st.switch_layout)
        };
        if word.is_empty() {
            return false;
        }
        let decision = engine::analyze(&word, min_len);
        log_debug(&word, &decision);
        if let Some(corr) = decision {
            if foreground_blacklisted() {
                return false;
            }
            let backspaces = word.chars().count();
            let (text, trailing_vk, undo) = if vk == 0x20 {
                let injected = format!("{} ", corr.corrected);
                let undo = UndoInfo {
                    injected: injected.clone(),
                    original: format!("{} ", word),
                    restore: if switch_layout { Some(opposite(corr.target)) } else { None },
                };
                (injected, None, Some(undo))
            } else if vk == VK_RETURN.0 as u32 {
                (corr.corrected.clone(), Some(VK_RETURN), None)
            } else {
                (corr.corrected.clone(), Some(VK_TAB), None)
            };
            let switch_to = if switch_layout { Some(corr.target) } else { None };
            if let Some(tx) = JOB_TX.lock().unwrap().as_ref() {
                let _ = tx.send(Command::Correct(Job {
                    backspaces,
                    text,
                    trailing_vk,
                    switch_to,
                    undo,
                }));
                return true;
            }
        }
        return false;
    }

    if vk == VK_BACK.0 as u32 {
        HOOK_STATE.lock().unwrap().buffer.pop();
        return false;
    }

    // Printable character?
    match translate(vk, kbd.scanCode) {
        Some(ch) if !ch.is_control() && ch != ' ' => {
            let (word, count, eager_len, switch_layout) = {
                let mut st = HOOK_STATE.lock().unwrap();
                st.buffer.push(ch);
                let count = st.buffer.chars().count();
                if !st.eager || !ENABLED.load(Ordering::SeqCst) || count < st.eager_len {
                    return false;
                }
                (st.buffer.clone(), count, st.eager_len, st.switch_layout)
            };
            // Enough characters typed without a space: check mid-word.
            let decision = engine::analyze(&word, eager_len);
            if decision.is_some() && !foreground_blacklisted() {
                log_debug(&word, &decision);
                let corr = decision.unwrap();
                let switch_to = if switch_layout { Some(corr.target) } else { None };
                let undo = UndoInfo {
                    injected: corr.corrected.clone(),
                    original: word.clone(),
                    restore: if switch_layout { Some(opposite(corr.target)) } else { None },
                };
                if let Some(tx) = JOB_TX.lock().unwrap().as_ref() {
                    let _ = tx.send(Command::Correct(Job {
                        backspaces: count - 1, // current key is suppressed, not yet on screen
                        text: corr.corrected,
                        trailing_vk: None,
                        switch_to,
                        undo: Some(undo),
                    }));
                    HOOK_STATE.lock().unwrap().buffer.clear();
                    return true;
                }
            }
            false
        }
        _ => {
            HOOK_STATE.lock().unwrap().buffer.clear();
            false
        }
    }
}

/// Append a diagnostic line when debug logging is enabled.
fn log_debug(word: &str, decision: &Option<engine::Correction>) {
    if !DEBUG.load(Ordering::SeqCst) {
        return;
    }
    use std::io::Write;
    let line = match decision {
        Some(c) => format!("word={word:?} -> corrected={:?}\n", c.corrected),
        None => format!("word={word:?} -> (no change)\n"),
    };
    let path = Config::path().with_file_name("log.txt");
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = f.write_all(line.as_bytes());
    }
}

fn is_modifier(vk: u32) -> bool {
    matches!(
        vk,
        0x10 | 0x11 | 0x12 | 0x14 | 0x5B | 0x5C | 0xA0 | 0xA1 | 0xA2 | 0xA3 | 0xA4 | 0xA5 | 0x90 | 0x91
    )
}

fn key_down(vk: i32) -> bool {
    unsafe { (GetAsyncKeyState(vk) as u16 & 0x8000) != 0 }
}

/// Translate a virtual key to the character it produced under the foreground
/// window's active keyboard layout.
unsafe fn translate(vk: u32, scan: u32) -> Option<char> {
    let hwnd = GetForegroundWindow();
    let tid = GetWindowThreadProcessId(hwnd, None);
    let hkl = GetKeyboardLayout(tid);

    let mut state = [0u8; 256];
    if key_down(0x10) {
        state[0x10] = 0x80; // Shift
    }
    if GetKeyState(0x14) & 0x0001 != 0 {
        state[0x14] = 0x01; // CapsLock toggle
    }

    let mut buf = [0u16; 8];
    let n = ToUnicodeEx(vk, scan, &state, &mut buf, 0, hkl);
    if n == 1 {
        char::from_u32(buf[0] as u32)
    } else {
        None
    }
}

/// True if the foreground process name (without extension) is blacklisted.
unsafe fn foreground_blacklisted() -> bool {
    let blacklist = { HOOK_STATE.lock().unwrap().blacklist.clone() };
    if blacklist.is_empty() {
        return false;
    }
    let hwnd = GetForegroundWindow();
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    if pid == 0 {
        return false;
    }
    let handle = match OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
        Ok(h) => h,
        Err(_) => return false,
    };
    let name = process_name(handle);
    let _ = CloseHandle(handle);
    match name {
        Some(n) => blacklist.iter().any(|b| b == &n),
        None => false,
    }
}

unsafe fn process_name(handle: HANDLE) -> Option<String> {
    let mut buf = [0u16; 260];
    let mut size = buf.len() as u32;
    QueryFullProcessImageNameW(
        handle,
        PROCESS_NAME_WIN32,
        windows::core::PWSTR(buf.as_mut_ptr()),
        &mut size,
    )
    .ok()?;
    let path = String::from_utf16_lossy(&buf[..size as usize]);
    let stem = path.rsplit(['\\', '/']).next()?;
    let stem = stem.strip_suffix(".exe").or(Some(stem))?;
    Some(stem.to_lowercase())
}

fn worker_loop(rx: mpsc::Receiver<Command>) {
    for cmd in rx {
        unsafe {
            match cmd {
                Command::Correct(job) => {
                    if job.backspaces > 0 {
                        send_backspaces(job.backspaces);
                    }
                    if !job.text.is_empty() {
                        send_unicode(&job.text);
                    }
                    if let Some(vk) = job.trailing_vk {
                        tap_vk(vk);
                    }
                    if let Some(target) = job.switch_to {
                        switch_layout(target);
                    }
                    *LAST_UNDO.lock().unwrap() = job.undo;
                }
                Command::Undo => {
                    let undo = LAST_UNDO.lock().unwrap().take();
                    if let Some(u) = undo {
                        let n = u.injected.chars().count();
                        if n > 0 {
                            send_backspaces(n);
                        }
                        if !u.original.is_empty() {
                            send_unicode(&u.original);
                        }
                        if let Some(target) = u.restore {
                            switch_layout(target);
                        }
                    }
                }
            }
        }
    }
}

unsafe fn send_backspaces(n: usize) {
    let mut inputs = Vec::with_capacity(n * 2);
    for _ in 0..n {
        inputs.push(vk_input(VK_BACK, false));
        inputs.push(vk_input(VK_BACK, true));
    }
    SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
}

unsafe fn send_unicode(text: &str) {
    let mut inputs = Vec::new();
    for unit in text.encode_utf16() {
        inputs.push(unicode_input(unit, false));
        inputs.push(unicode_input(unit, true));
    }
    if !inputs.is_empty() {
        SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
    }
}

unsafe fn tap_vk(vk: VIRTUAL_KEY) {
    let inputs = [vk_input(vk, false), vk_input(vk, true)];
    SendInput(&inputs, std::mem::size_of::<INPUT>() as i32);
}

fn vk_input(vk: VIRTUAL_KEY, up: bool) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: vk,
                wScan: 0,
                dwFlags: if up { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) },
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

fn unicode_input(unit: u16, up: bool) -> INPUT {
    let mut flags = KEYEVENTF_UNICODE;
    if up {
        flags |= KEYEVENTF_KEYUP;
    }
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: VIRTUAL_KEY(0),
                wScan: unit,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    }
}

/// Ask the foreground window to switch to a layout matching `target`.
unsafe fn switch_layout(target: TargetLang) {
    let want: u16 = match target {
        TargetLang::Thai => 0x1E,
        TargetLang::English => 0x09,
    };
    let count = GetKeyboardLayoutList(None);
    if count <= 0 {
        return;
    }
    let mut list = vec![HKL::default(); count as usize];
    let got = GetKeyboardLayoutList(Some(&mut list));
    let hwnd = GetForegroundWindow();
    for hkl in list.iter().take(got as usize) {
        let langid = (hkl.0 as usize as u32) & 0xFFFF;
        if (langid & 0x3FF) as u16 == want {
            let _ = PostMessageW(
                hwnd,
                WM_INPUTLANGCHANGEREQUEST,
                WPARAM(0),
                LPARAM(hkl.0 as isize),
            );
            return;
        }
    }
}
