use crate::hotkey_utils::HotkeyCapture;
use fltk::app;
use fltk::dialog;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc::{self, SyncSender};
use std::sync::{LazyLock, Mutex};
use std::thread;
use std::time::Duration;
use windows::Win32::Foundation::{LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Input::KeyboardAndMouse::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows::core::PCWSTR;

const HOTKEY_ID: i32 = 1;

pub const DEFAULT_MODIFIERS: u32 = MOD_CONTROL.0 | MOD_ALT.0;
pub const DEFAULT_VK_CODE: u32 = 0x51; // Q

const WM_APP_SET_HOTKEY_LISTENER: u32 = WM_APP;
const WM_APP_SET_KEYBOARD_LOCK: u32 = WM_APP + 1;
const WM_APP_SET_MOUSE_LOCK: u32 = WM_APP + 2;
const WM_APP_VALIDATE_HOTKEY: u32 = WM_APP + 3;

type BackendResult = Result<(), String>;
type ResultChannel = (
    mpsc::Sender<BackendResult>,
    Mutex<mpsc::Receiver<BackendResult>>,
);

static RESULT_CHANNEL: LazyLock<ResultChannel> = LazyLock::new(|| {
    let (tx, rx) = mpsc::channel();
    (tx, Mutex::new(rx))
});

static BACKEND_THREAD_ID: AtomicU32 = AtomicU32::new(0);

static CURRENT_HOTKEY: LazyLock<Mutex<HotkeyCapture>> =
    LazyLock::new(|| Mutex::new(HotkeyCapture::new(DEFAULT_MODIFIERS, DEFAULT_VK_CODE)));

static HOTKEY_TRIGGERED: AtomicBool = AtomicBool::new(false);
static HOTKEY_REGISTERED: AtomicBool = AtomicBool::new(false);
static KEYBOARD_LOCKED: AtomicBool = AtomicBool::new(false);
static MOUSE_LOCKED: AtomicBool = AtomicBool::new(false);

struct BackendState {
    keyboard_hook: Option<HHOOK>,
    mouse_hook: Option<HHOOK>,
}

fn send_result(result: Result<(), String>) {
    let _ = RESULT_CHANNEL.0.send(result);
}

unsafe extern "system" fn keyboard_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        return LRESULT(1);
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

unsafe extern "system" fn mouse_hook_proc(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if code >= 0 {
        return LRESULT(1);
    }
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

fn backend_thread_main(ready_tx: SyncSender<Result<(), String>>) {
    let hinstance = match unsafe { GetModuleHandleW(PCWSTR::null()) } {
        Ok(h) => h,
        Err(e) => {
            let _ = ready_tx.send(Err(format!("Failed to get module handle: {}", e)));
            return;
        }
    };

    let thread_id = unsafe { GetCurrentThreadId() };
    BACKEND_THREAD_ID.store(thread_id, Ordering::Release);

    let mut state = BackendState {
        keyboard_hook: None,
        mouse_hook: None,
    };

    unsafe {
        let mut msg = MSG::default();
        let _ = PeekMessageW(&mut msg, None, 0, 0, PM_NOREMOVE);
    }

    let _ = ready_tx.send(Ok(()));

    loop {
        let mut msg = MSG::default();
        let ret = unsafe { GetMessageW(&mut msg, None, 0, 0) };

        if !ret.as_bool() {
            break;
        }

        match msg.message {
            WM_HOTKEY => {
                if msg.wParam == WPARAM(HOTKEY_ID as usize) {
                    HOTKEY_TRIGGERED.store(true, Ordering::Relaxed);
                    app::awake();
                }
            }
            WM_APP_SET_HOTKEY_LISTENER => {
                let enable = msg.wParam.0 != 0;
                let result = if enable {
                    if !HOTKEY_REGISTERED.load(Ordering::Relaxed) {
                        let hotkey = *CURRENT_HOTKEY.lock().unwrap();
                        let reg_result = unsafe {
                            RegisterHotKey(
                                None,
                                HOTKEY_ID,
                                HOT_KEY_MODIFIERS(hotkey.modifiers | MOD_NOREPEAT.0),
                                hotkey.vk_code,
                            )
                        };
                        match reg_result {
                            Ok(()) => {
                                HOTKEY_REGISTERED.store(true, Ordering::Relaxed);
                                Ok(())
                            }
                            Err(e) => Err(format!("Hotkey registration failed: {}", e)),
                        }
                    } else {
                        Ok(()) // 已注册
                    }
                } else if HOTKEY_REGISTERED.load(Ordering::Relaxed) {
                    match unsafe { UnregisterHotKey(None, HOTKEY_ID) } {
                        Ok(()) => {
                            HOTKEY_REGISTERED.store(false, Ordering::Relaxed);
                            Ok(())
                        }
                        Err(e) => Err(format!("Failed to unregister hotkey: {}", e)),
                    }
                } else {
                    Ok(()) // 未注册
                };
                send_result(result);
            }
            WM_APP_VALIDATE_HOTKEY => {
                let hotkey = *CURRENT_HOTKEY.lock().unwrap();
                let reg_result = unsafe {
                    RegisterHotKey(
                        None,
                        HOTKEY_ID,
                        HOT_KEY_MODIFIERS(hotkey.modifiers | MOD_NOREPEAT.0),
                        hotkey.vk_code,
                    )
                };

                let result = match reg_result {
                    Ok(()) => match unsafe { UnregisterHotKey(None, HOTKEY_ID) } {
                        Ok(()) => Ok(()),
                        Err(e) => Err(format!(
                            "Hotkey validation succeeded but failed to unregister: {}",
                            e
                        )),
                    },
                    Err(e) => Err(format!("Hotkey validation failed: {}", e)),
                };

                send_result(result);
            }
            WM_APP_SET_KEYBOARD_LOCK => {
                let lock = msg.wParam.0 != 0;
                let result = if lock {
                    if state.keyboard_hook.is_none() {
                        let hook = unsafe {
                            SetWindowsHookExW(
                                WH_KEYBOARD_LL,
                                Some(keyboard_hook_proc),
                                Some(hinstance.into()),
                                0,
                            )
                        };
                        match hook {
                            Ok(h) => {
                                state.keyboard_hook = Some(h);
                                KEYBOARD_LOCKED.store(true, Ordering::Relaxed);
                                Ok(())
                            }
                            Err(e) => Err(format!("Failed to set keyboard hook: {}", e)),
                        }
                    } else {
                        Ok(()) // 已锁定
                    }
                } else if let Some(hook) = state.keyboard_hook {
                    match unsafe { UnhookWindowsHookEx(hook) } {
                        Ok(()) => {
                            state.keyboard_hook = None;
                            KEYBOARD_LOCKED.store(false, Ordering::Relaxed);
                            Ok(())
                        }
                        Err(e) => Err(format!("Failed to unhook keyboard: {}", e)),
                    }
                } else {
                    Ok(()) // 未锁定
                };
                send_result(result);
            }
            WM_APP_SET_MOUSE_LOCK => {
                let lock = msg.wParam.0 != 0;
                let result = if lock {
                    if state.mouse_hook.is_none() {
                        let hook = unsafe {
                            SetWindowsHookExW(
                                WH_MOUSE_LL,
                                Some(mouse_hook_proc),
                                Some(hinstance.into()),
                                0,
                            )
                        };
                        match hook {
                            Ok(h) => {
                                state.mouse_hook = Some(h);
                                MOUSE_LOCKED.store(true, Ordering::Relaxed);
                                Ok(())
                            }
                            Err(e) => Err(format!("Failed to set mouse hook: {}", e)),
                        }
                    } else {
                        Ok(()) // 已锁定
                    }
                } else if let Some(hook) = state.mouse_hook {
                    match unsafe { UnhookWindowsHookEx(hook) } {
                        Ok(()) => {
                            state.mouse_hook = None;
                            MOUSE_LOCKED.store(false, Ordering::Relaxed);
                            Ok(())
                        }
                        Err(e) => Err(format!("Failed to unhook mouse: {}", e)),
                    }
                } else {
                    Ok(()) // 未锁定
                };
                send_result(result);
            }
            _ => {}
        }
    }
}

fn post_backend_message(msg: u32, wparam: usize) -> Result<(), String> {
    let thread_id = BACKEND_THREAD_ID.load(Ordering::Acquire);
    if thread_id == 0 {
        fatal_error("Backend thread not running");
    }

    let post_result = unsafe { PostThreadMessageW(thread_id, msg, WPARAM(wparam), LPARAM(0)) };

    if let Err(e) = post_result {
        return Err(format!("Failed to post message to backend thread: {}", e));
    }

    let rx = RESULT_CHANNEL.1.lock().unwrap();
    match rx.recv_timeout(Duration::from_secs(5)) {
        Ok(result) => result,
        Err(e) => {
            let msg = match e {
                mpsc::RecvTimeoutError::Timeout => "Backend thread timeout",
                mpsc::RecvTimeoutError::Disconnected => "Backend thread disconnected",
            };
            fatal_error(msg);
        }
    }
}

pub fn init_hotkey(hotkey: HotkeyCapture) {
    *CURRENT_HOTKEY.lock().unwrap() = hotkey;
}

pub fn get_current_hotkey() -> HotkeyCapture {
    *CURRENT_HOTKEY.lock().unwrap()
}

pub fn start_backend_thread() -> Result<(), String> {
    let (ready_tx, ready_rx) = mpsc::sync_channel::<Result<(), String>>(0);
    thread::spawn(move || backend_thread_main(ready_tx));
    ready_rx
        .recv()
        .expect("Backend thread crashed during startup")
}

pub fn fatal_error(msg: &str) -> ! {
    dialog::alert_default(format!("Fatal error: {}", msg).as_str());
    std::process::exit(1);
}

pub fn check_hotkey_triggered() -> bool {
    HOTKEY_TRIGGERED.swap(false, Ordering::Relaxed)
}

pub fn set_hotkey(hotkey: HotkeyCapture) -> Result<(), String> {
    let old_hotkey = std::mem::replace(&mut *CURRENT_HOTKEY.lock().unwrap(), hotkey);
    let result = post_backend_message(WM_APP_VALIDATE_HOTKEY, 0);
    if result.is_err() {
        *CURRENT_HOTKEY.lock().unwrap() = old_hotkey;
    }
    result
}

pub fn set_hotkey_listener(enable: bool) -> Result<(), String> {
    post_backend_message(WM_APP_SET_HOTKEY_LISTENER, enable as usize)
}

pub fn is_keyboard_locked() -> bool {
    KEYBOARD_LOCKED.load(Ordering::Relaxed)
}

pub fn is_mouse_locked() -> bool {
    MOUSE_LOCKED.load(Ordering::Relaxed)
}

pub fn set_keyboard_lock(lock: bool) -> Result<(), String> {
    post_backend_message(WM_APP_SET_KEYBOARD_LOCK, lock as usize)
}

pub fn set_mouse_lock(lock: bool) -> Result<(), String> {
    post_backend_message(WM_APP_SET_MOUSE_LOCK, lock as usize)
}
