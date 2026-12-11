//! The Windows side: a `WH_KEYBOARD_LL` hook on its own thread, and a worker thread that drives
//! the game's copy and reads the clipboard.

use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::{CloseHandle, LPARAM, LRESULT, POINT, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromPoint};
use windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Threading::{
    GetCurrentThreadId, OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYEVENTF_KEYUP, SendInput, VK_C, VK_ESCAPE, VK_LCONTROL, VK_LMENU,
    VK_LSHIFT, VK_RCONTROL, VK_RMENU, VK_RSHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, GetCursorPos, GetForegroundWindow, GetMessageW, GetWindowTextW, GetWindowThreadProcessId, HC_ACTION,
    KBDLLHOOKSTRUCT, MSG, PostThreadMessageW, SetWindowsHookExW, UnhookWindowsHookEx, WH_KEYBOARD_LL, WM_KEYDOWN,
    WM_KEYUP, WM_QUIT, WM_SYSKEYDOWN, WM_SYSKEYUP,
};

use crate::{Event, Monitor, Options};

/// Tags the keys Loupe sends, so the hook lets them through and doesn't count them as held.
const OWN_INPUT: usize = 0x4C4F_5550;
/// How long the game gets to put the item on the clipboard; with nothing under the cursor it
/// never does.
const COPY_TIMEOUT: Duration = Duration::from_millis(400);
const POLL: Duration = Duration::from_millis(5);

/// The modifier keys, left and right, as bits of [`HELD`].
const MODIFIERS: [(u16, u8); 6] =
    [(VK_LCONTROL, 1), (VK_RCONTROL, 2), (VK_LSHIFT, 4), (VK_RSHIFT, 8), (VK_LMENU, 16), (VK_RMENU, 32)];
const CTRL: u8 = 1 | 2;
const SHIFT: u8 = 4 | 8;
const ALT: u8 = 16 | 32;

/// The modifiers the user holds, from the hook; `GetAsyncKeyState` would also see the ones
/// Loupe sends.
static HELD: AtomicU8 = AtomicU8::new(0);
/// The hook's state; the hook procedure is a plain function, so it lives here. One listener
/// at a time.
static HOOK: Mutex<Option<HookState>> = Mutex::new(None);

type Wake = Box<dyn Fn() + Send + Sync>;

struct HookState {
    options: Options,
    /// The hotkey's key went down and was taken; its auto-repeats and release are taken too.
    pressed: bool,
    copy: Sender<()>,
    events: Sender<Event>,
    wake: Arc<Wake>,
}

pub(crate) struct Listener {
    hook_thread: u32,
    hook: Option<JoinHandle<()>>,
    worker: Option<JoinHandle<()>>,
}

impl Listener {
    pub(crate) fn start(options: Options, events: Sender<Event>, wake: Wake) -> std::io::Result<Self> {
        let mut slot = HOOK.lock().unwrap_or_else(|e| e.into_inner());
        if slot.is_some() {
            return Err(std::io::Error::other("the Loupe hotkey is already installed"));
        }
        let wake = Arc::new(wake);
        let (copy, copies) = mpsc::channel();
        let worker = {
            let (events, wake) = (events.clone(), wake.clone());
            thread::Builder::new().name("loupe-copy".into()).spawn(move || copy_worker(options, copies, events, wake))?
        };
        *slot = Some(HookState { options, pressed: false, copy, events, wake });
        drop(slot);
        let (ready, installed) = mpsc::sync_channel(1);
        let hook = thread::Builder::new().name("loupe-hook".into()).spawn(move || hook_thread(ready))?;
        let Ok(Ok(hook_thread)) = installed.recv() else {
            HOOK.lock().unwrap_or_else(|e| e.into_inner()).take();
            let _ = hook.join();
            let _ = worker.join();
            return Err(std::io::Error::last_os_error());
        };
        Ok(Self { hook_thread, hook: Some(hook), worker: Some(worker) })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        unsafe { PostThreadMessageW(self.hook_thread, WM_QUIT, 0, 0) };
        if let Some(hook) = self.hook.take() {
            let _ = hook.join();
        }
        // Dropping the state closes the worker's channel.
        HOOK.lock().unwrap_or_else(|e| e.into_inner()).take();
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

pub(crate) fn cursor_position() -> Option<[i32; 2]> {
    let mut point = POINT { x: 0, y: 0 };
    (unsafe { GetCursorPos(&mut point) } != 0).then_some([point.x, point.y])
}

pub(crate) fn monitor_at(point: [i32; 2]) -> Option<Monitor> {
    let monitor = unsafe { MonitorFromPoint(POINT { x: point[0], y: point[1] }, MONITOR_DEFAULTTONEAREST) };
    let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if monitor.is_null() || unsafe { GetMonitorInfoW(monitor, &mut info) } == 0 {
        return None;
    }
    let (mut dpi, mut dpi_y) = (96, 96);
    if unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y) } != 0 {
        dpi = 96;
    }
    let work = info.rcWork;
    Some(Monitor { left: work.left, top: work.top, right: work.right, bottom: work.bottom, scale: dpi as f32 / 96.0 })
}

pub(crate) fn game_in_front() -> bool {
    let window = unsafe { GetForegroundWindow() };
    if window.is_null() {
        return false;
    }
    let mut title = [0u16; 256];
    let len = unsafe { GetWindowTextW(window, title.as_mut_ptr(), title.len() as i32) };
    let title = String::from_utf16_lossy(&title[..len.max(0) as usize]);
    let mut pid = 0;
    unsafe { GetWindowThreadProcessId(window, &mut pid) };
    let Some(exe) = process_exe_name(pid) else { return false };
    crate::is_game_window(&exe, &title)
}

fn process_exe_name(pid: u32) -> Option<String> {
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid) };
    if process.is_null() {
        return None;
    }
    let mut path = [0u16; 1024];
    let mut len = path.len() as u32;
    let ok = unsafe { QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, path.as_mut_ptr(), &mut len) };
    unsafe { CloseHandle(process) };
    if ok == 0 {
        return None;
    }
    let path = String::from_utf16_lossy(&path[..len as usize]);
    path.rsplit(['\\', '/']).next().map(str::to_string)
}

/// Installs the hook and pumps messages until `WM_QUIT`; a low-level hook runs on the thread
/// that installed it, inside its message loop.
fn hook_thread(ready: mpsc::SyncSender<Result<u32, ()>>) {
    let hook = unsafe { SetWindowsHookExW(WH_KEYBOARD_LL, Some(hook_proc), GetModuleHandleW(std::ptr::null()), 0) };
    if hook.is_null() {
        let _ = ready.send(Err(()));
        return;
    }
    let _ = ready.send(Ok(unsafe { GetCurrentThreadId() }));
    let mut msg: MSG = unsafe { std::mem::zeroed() };
    while unsafe { GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) } > 0 {}
    unsafe { UnhookWindowsHookEx(hook) };
}

/// Windows drops a hook that takes longer than `LowLevelHooksTimeout`, so this only decides
/// and hands the copy to the worker.
unsafe extern "system" fn hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let next = || unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) };
    if code != HC_ACTION as i32 {
        return next();
    }
    let key = unsafe { &*(lparam as *const KBDLLHOOKSTRUCT) };
    if key.dwExtraInfo == OWN_INPUT {
        return next();
    }
    let down = matches!(wparam as u32, WM_KEYDOWN | WM_SYSKEYDOWN);
    let up = matches!(wparam as u32, WM_KEYUP | WM_SYSKEYUP);
    track_modifier(key.vkCode as u16, down, up);
    if take_key(key.vkCode as u16, down, up) { 1 } else { next() }
}

fn track_modifier(vk: u16, down: bool, up: bool) {
    let Some(&(_, bit)) = MODIFIERS.iter().find(|(m, _)| *m == vk) else { return };
    if down {
        HELD.fetch_or(bit, Ordering::Relaxed);
    } else if up {
        HELD.fetch_and(!bit, Ordering::Relaxed);
    }
}

/// Whether the key event is Loupe's to swallow. The hotkey's own key is swallowed on its
/// release too, so the game never sees half a key press.
fn take_key(vk: u16, down: bool, up: bool) -> bool {
    let mut slot = HOOK.lock().unwrap_or_else(|e| e.into_inner());
    let Some(state) = slot.as_mut() else { return false };
    if vk == VK_ESCAPE && down && game_in_front() {
        send_event(state, Event::Dismiss);
        return false;
    }
    if vk != state.options.hotkey.key {
        return false;
    }
    if up {
        return std::mem::replace(&mut state.pressed, false);
    }
    if !down {
        return false;
    }
    if state.pressed {
        return true;
    }
    let held = HELD.load(Ordering::Relaxed);
    if !state.options.hotkey.modifiers_match(held & CTRL != 0, held & SHIFT != 0, held & ALT != 0) || !game_in_front() {
        return false;
    }
    state.pressed = true;
    let _ = state.copy.send(());
    true
}

fn send_event(state: &HookState, event: Event) {
    if state.events.send(event).is_ok() {
        (state.wake)();
    }
}

fn copy_worker(options: Options, copies: Receiver<()>, events: Sender<Event>, wake: Arc<Wake>) {
    let mut clipboard = arboard::Clipboard::new().ok();
    while copies.recv().is_ok() {
        let event = copy_item(options, clipboard.as_mut());
        if events.send(event).is_ok() {
            wake();
        }
    }
}

fn copy_item(options: Options, mut clipboard: Option<&mut arboard::Clipboard>) -> Event {
    let previous = match (&mut clipboard, options.restore_clipboard) {
        (Some(clipboard), true) => clipboard.get_text().ok(),
        _ => None,
    };
    let before = unsafe { GetClipboardSequenceNumber() };
    send_copy(options.advanced_copy);
    let deadline = Instant::now() + COPY_TIMEOUT;
    while unsafe { GetClipboardSequenceNumber() } == before {
        if Instant::now() > deadline {
            return Event::NoItem;
        }
        thread::sleep(POLL);
    }
    let Some(clipboard) = clipboard else { return Event::NoItem };
    let text = read_text(clipboard);
    if let Some(previous) = previous {
        let _ = clipboard.set_text(previous);
    }
    match text {
        Some(text) if crate::looks_like_item(&text) => Event::Item(text),
        _ => Event::NoItem,
    }
}

/// The game can still hold the clipboard open right after the sequence number changes.
fn read_text(clipboard: &mut arboard::Clipboard) -> Option<String> {
    for _ in 0..20 {
        if let Ok(text) = clipboard.get_text() {
            return Some(text);
        }
        thread::sleep(POLL);
    }
    None
}

/// Releases the modifiers the user holds, presses the copy chord, then presses back the ones
/// held, so the game sees Ctrl+C and not Shift+Ctrl+C.
fn send_copy(advanced: bool) {
    let held = HELD.load(Ordering::Relaxed);
    let held_keys: Vec<u16> = MODIFIERS.iter().filter(|(_, bit)| held & bit != 0).map(|(vk, _)| *vk).collect();
    let chord: &[u16] = if advanced { &[VK_LCONTROL, VK_LMENU] } else { &[VK_LCONTROL] };
    let mut inputs = Vec::new();
    inputs.extend(held_keys.iter().map(|&vk| key(vk, false)));
    inputs.extend(chord.iter().map(|&vk| key(vk, true)));
    inputs.extend([key(VK_C, true), key(VK_C, false)]);
    inputs.extend(chord.iter().rev().map(|&vk| key(vk, false)));
    inputs.extend(held_keys.iter().map(|&vk| key(vk, true)));
    unsafe { SendInput(inputs.len() as u32, inputs.as_ptr(), std::mem::size_of::<INPUT>() as i32) };
}

fn key(vk: u16, down: bool) -> INPUT {
    let ki = KEYBDINPUT { wVk: vk, wScan: 0, dwFlags: if down { 0 } else { KEYEVENTF_KEYUP }, time: 0, dwExtraInfo: OWN_INPUT };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}
