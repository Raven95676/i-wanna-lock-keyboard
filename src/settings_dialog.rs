use crate::Message;
use crate::config::{HotkeyConfig, save_config};
use crate::core;
use crate::hotkey_utils::{HotkeyCapture, fltk_key_to_vk_code, get_current_modifiers};
use fltk::app::Sender;
use fltk::enums::{Color, Event, FrameType, Key};
use fltk::{prelude::*, *};
use std::cell::Cell;

const SETTINGS_WIDTH: i32 = 400;
const SETTINGS_HEIGHT: i32 = 200;

enum DialogMessage {
    KeyPressed(Key, u32),
    Save,
    Reset,
    Cancel,
}

pub struct SettingsDialog {
    dialog: window::Window,
    hotkey_output: output::Output,
    save_btn: button::Button,
    reset_btn: button::Button,
    cancel_btn: button::Button,
    captured_hotkey: Cell<HotkeyCapture>,
    original_hotkey: HotkeyCapture,
    sender: Sender<Message>,
    dialog_sender: Sender<DialogMessage>,
    dialog_receiver: app::Receiver<DialogMessage>,
}

impl SettingsDialog {
    pub fn new(sender: Sender<Message>) -> Self {
        let current_hotkey = HotkeyCapture::from_current();
        let original_hotkey = current_hotkey;
        let (dialog_sender, dialog_receiver) = app::channel::<DialogMessage>();

        let mut dialog = window::Window::default()
            .with_size(SETTINGS_WIDTH, SETTINGS_HEIGHT)
            .with_label("Hotkey Settings");
        dialog.set_color(Color::from_rgb(240, 240, 245));
        dialog.make_modal(true);

        let mut label = frame::Frame::default()
            .with_pos(40, 30)
            .with_size(320, 30)
            .with_label("Unlock Mouse Hotkey:");
        label.set_label_size(14);
        label.set_align(enums::Align::Left | enums::Align::Inside);

        let mut hotkey_output = output::Output::default()
            .with_pos(40, 70)
            .with_size(280, 30);
        hotkey_output.set_value(&current_hotkey.to_string());
        hotkey_output.set_text_color(Color::from_rgb(50, 50, 50));
        hotkey_output.set_frame(FrameType::FlatBox);
        hotkey_output.clear_visible_focus();

        let btn_width = 100;
        let btn_height = 35;
        let btn_y = 130;
        let spacing = 15;
        let total_btn_width = btn_width * 3 + spacing * 2;
        let start_x = (SETTINGS_WIDTH - total_btn_width) / 2;

        let mut save_btn = button::Button::default()
            .with_pos(start_x, btn_y)
            .with_size(btn_width, btn_height)
            .with_label("Save");
        save_btn.set_frame(FrameType::FlatBox);
        save_btn.set_color(Color::from_rgb(40, 167, 69));
        save_btn.set_label_color(Color::White);
        save_btn.clear_visible_focus();

        let mut reset_btn = button::Button::default()
            .with_pos(start_x + btn_width + spacing, btn_y)
            .with_size(btn_width, btn_height)
            .with_label("Reset");
        reset_btn.set_frame(FrameType::FlatBox);
        reset_btn.set_color(Color::from_rgb(255, 193, 7));
        reset_btn.clear_visible_focus();

        let mut cancel_btn = button::Button::default()
            .with_pos(start_x + (btn_width + spacing) * 2, btn_y)
            .with_size(btn_width, btn_height)
            .with_label("Cancel");
        cancel_btn.set_frame(FrameType::FlatBox);
        cancel_btn.set_color(Color::from_rgb(108, 117, 125));
        cancel_btn.set_label_color(Color::White);
        cancel_btn.clear_visible_focus();

        dialog.end();

        let (screen_w, screen_h) = app::screen_size();
        let x = (screen_w as i32 - SETTINGS_WIDTH) / 2;
        let y = (screen_h as i32 - SETTINGS_HEIGHT) / 2;
        dialog.set_pos(x, y);

        Self {
            dialog,
            hotkey_output,
            save_btn,
            reset_btn,
            cancel_btn,
            captured_hotkey: Cell::new(current_hotkey),
            original_hotkey,
            sender,
            dialog_sender,
            dialog_receiver,
        }
    }

    fn update_hotkey_display(&mut self, capture: HotkeyCapture, is_error: bool) {
        self.captured_hotkey.set(capture);
        self.hotkey_output.set_value(&capture.to_string());
        if is_error {
            self.hotkey_output
                .set_text_color(Color::from_rgb(220, 53, 69));
        } else {
            self.hotkey_output
                .set_text_color(Color::from_rgb(50, 50, 50));
        }
        self.hotkey_output.redraw();
    }

    fn set_error_message(&mut self, message: &str) {
        self.hotkey_output.set_value(message);
        self.hotkey_output
            .set_text_color(Color::from_rgb(220, 53, 69));
        self.hotkey_output.redraw();
    }

    pub fn show(mut self) {
        let dialog_sender = self.dialog_sender;

        self.dialog.handle(move |_, ev| {
            if ev == Event::KeyDown {
                let key = app::event_key();
                let modifiers = get_current_modifiers();
                dialog_sender.send(DialogMessage::KeyPressed(key, modifiers));
                return true;
            }
            false
        });

        self.save_btn.set_callback(move |_| {
            dialog_sender.send(DialogMessage::Save);
        });

        self.reset_btn.set_callback(move |_| {
            dialog_sender.send(DialogMessage::Reset);
        });

        self.cancel_btn.set_callback(move |_| {
            dialog_sender.send(DialogMessage::Cancel);
        });

        self.dialog.show();

        while self.dialog.shown() {
            app::wait();

            if let Some(msg) = self.dialog_receiver.recv() {
                match msg {
                    DialogMessage::KeyPressed(key, modifiers) => {
                        if matches!(
                            key,
                            Key::ShiftL
                                | Key::ShiftR
                                | Key::ControlL
                                | Key::ControlR
                                | Key::AltL
                                | Key::AltR
                        ) {
                            continue;
                        }

                        if modifiers == 0 {
                            self.set_error_message("Hotkey must include Ctrl, Alt, or Shift");
                            continue;
                        }

                        if let Some(vk_code) = fltk_key_to_vk_code(key) {
                            let new_capture = HotkeyCapture::new(modifiers, vk_code);
                            self.update_hotkey_display(new_capture, false);
                        } else {
                            self.set_error_message("Unsupported key");
                        }
                    }
                    DialogMessage::Save => {
                        let capture = self.captured_hotkey.get();
                        let original_hotkey = self.original_hotkey;

                        if capture.modifiers == original_hotkey.modifiers
                            && capture.vk_code == original_hotkey.vk_code
                        {
                            dialog::message_default("No changes to save");
                            self.dialog.hide();
                            continue;
                        }

                        match core::set_hotkey(capture) {
                            Ok(_) => {
                                let config = HotkeyConfig {
                                    mouse_unlock: capture,
                                };
                                if let Err(e) = save_config(&config) {
                                    dialog::alert_default(&e.to_string());
                                    continue;
                                }
                                dialog::message_default("Hotkey updated successfully!");
                                self.sender.send(Message::HotkeyUpdated);
                                app::awake();
                                self.dialog.hide();
                            }
                            Err(e) => {
                                dialog::alert_default(&e.to_string());
                                let actual_hotkey = HotkeyCapture::from_current();
                                self.update_hotkey_display(actual_hotkey, false);
                            }
                        }
                    }
                    DialogMessage::Reset => {
                        let default_capture =
                            HotkeyCapture::new(core::DEFAULT_MODIFIERS, core::DEFAULT_VK_CODE);
                        self.update_hotkey_display(default_capture, false);
                    }
                    DialogMessage::Cancel => {
                        self.dialog.hide();
                    }
                }
            }
        }
    }
}
