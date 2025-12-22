#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod core;
mod hotkey_utils;
mod icons;
mod main_ui;
mod settings_dialog;

use crate::hotkey_utils::HotkeyCapture;
use crate::main_ui::MainUi;
use crate::settings_dialog::SettingsDialog;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeviceKind {
    Keyboard,
    Mouse,
}

#[derive(Clone, Copy)]
pub enum Message {
    Toggle(DeviceKind),
    HotkeyTriggeredMouseUnlock,
    Settings,
    HotkeyUpdated,
    CountdownTick(i32),
    CountdownComplete,
}
use fltk::{app, *};
use windows::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError};
use windows::Win32::System::Threading::CreateMutexW;
use windows::core::PCWSTR;

fn start_countdown(sender: app::Sender<Message>, remaining: i32) {
    if remaining > 0 {
        sender.send(Message::CountdownTick(remaining));
        app::add_timeout3(1.0, move |_| {
            start_countdown(sender, remaining - 1);
        });
    } else {
        sender.send(Message::CountdownComplete);
    }
}

fn main() {
    let app = app::App::default().with_scheme(app::Scheme::Gtk);

    let mutex_name: Vec<u16> = "i-wanna-lock-keyboard-242a42bf-df0d-4116-87aa-032e8899e105"
        .encode_utf16()
        .chain(std::iter::once(0))
        .collect();

    let _mutex = unsafe {
        match CreateMutexW(None, true, PCWSTR(mutex_name.as_ptr())) {
            Ok(handle) => {
                if GetLastError() == ERROR_ALREADY_EXISTS {
                    dialog::message_default(
                        "Another instance of the application is already running.",
                    );
                    CloseHandle(handle).ok();
                    return;
                }
                handle
            }
            Err(_) => {
                core::fatal_error("Failed to create mutex");
            }
        }
    };

    let config = config::load_config();
    let hotkey_capture = config.mouse_unlock;
    core::init_hotkey(hotkey_capture);

    if let Err(e) = core::start_backend_thread() {
        core::fatal_error(&e);
    }

    let (sender, receiver) = app::channel::<Message>();
    let mut ui = MainUi::new(sender, format!("Mouse unlock: {}", hotkey_capture).as_str());

    while app.wait() {
        if core::check_hotkey_triggered() {
            sender.send(Message::HotkeyTriggeredMouseUnlock);
        }

        while let Some(msg) = receiver.recv() {
            match msg {
                Message::Toggle(device) => {
                    ui.disable_buttons();

                    let is_locked = match device {
                        DeviceKind::Keyboard => core::is_keyboard_locked(),
                        DeviceKind::Mouse => core::is_mouse_locked(),
                    };

                    if !is_locked {
                        match device {
                            DeviceKind::Keyboard => {
                                if let Err(e) = core::set_mouse_lock(false) {
                                    dialog::alert_default(&e.to_string());
                                    ui.enable_buttons();
                                    continue;
                                }
                                let _ = core::set_hotkey_listener(false);

                                if let Err(e) = core::set_keyboard_lock(true) {
                                    dialog::alert_default(&e.to_string());
                                    ui.enable_buttons();
                                    continue;
                                }

                                ui.sync_state();
                                ui.enable_buttons();
                            }
                            DeviceKind::Mouse => {
                                if let Err(e) = core::set_keyboard_lock(false) {
                                    dialog::alert_default(&e.to_string());
                                    ui.enable_buttons();
                                    continue;
                                }

                                ui.sync_state();
                                start_countdown(sender, 3);
                            }
                        }
                    } else if let DeviceKind::Keyboard = device {
                        if let Err(e) = core::set_keyboard_lock(false) {
                            dialog::alert_default(&e.to_string());
                        }

                        ui.sync_state();
                        ui.enable_buttons();
                    }
                }
                Message::HotkeyTriggeredMouseUnlock => {
                    if core::is_mouse_locked() {
                        if let Err(e) = core::set_mouse_lock(false) {
                            dialog::alert_default(&e.to_string());
                            continue;
                        }
                        let _ = core::set_hotkey_listener(false);

                        ui.sync_state();
                        ui.enable_buttons();
                    }
                }
                Message::Settings => {
                    SettingsDialog::new(sender).show();
                }
                Message::HotkeyUpdated => {
                    let hotkey_capture = HotkeyCapture::from_current();
                    ui.set_hotkey_label(format!("Mouse unlock: {}", hotkey_capture).as_str());
                }
                Message::CountdownTick(remaining) => {
                    ui.set_countdown(remaining);
                }
                Message::CountdownComplete => {
                    if let Err(e) = core::set_hotkey_listener(true) {
                        dialog::alert_default(&e.to_string());
                        ui.sync_state();
                        ui.enable_buttons();
                        continue;
                    }

                    if let Err(e) = core::set_mouse_lock(true) {
                        let _ = core::set_hotkey_listener(false);
                        dialog::alert_default(&e.to_string());
                    }

                    ui.sync_state();
                    ui.enable_buttons();
                }
            }
        }
    }
}
