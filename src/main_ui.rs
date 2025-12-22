use crate::core::{is_keyboard_locked, is_mouse_locked};
use crate::icons::{
    draw_countdown_number, draw_keyboard_icon, draw_mouse_icon, draw_settings_icon,
};
use crate::{DeviceKind, Message};
use fltk::enums::FrameType;
use fltk::{app, button, enums::Color, frame, prelude::*, window};
use std::cell::Cell;
use std::rc::Rc;

const COLOR_DEFAULT: Color = Color::from_rgb(100, 100, 100);
const COLOR_ACTIVE: Color = Color::from_rgb(220, 53, 69);
const COLOR_COUNTDOWN: Color = Color::from_rgb(255, 193, 7);
const COLOR_SETTINGS: Color = Color::from_rgb(52, 152, 219);
const COLOR_BG: Color = Color::from_rgb(240, 240, 245);

const WINDOW_W: i32 = 450;
const WINDOW_H: i32 = 180;

#[derive(Clone, Copy, PartialEq)]
enum ButtonState {
    Inactive,
    Active,
    Countdown(i32),
}

impl ButtonState {
    fn color(&self) -> Color {
        match self {
            ButtonState::Inactive => COLOR_DEFAULT,
            ButtonState::Active => COLOR_ACTIVE,
            ButtonState::Countdown(_) => COLOR_COUNTDOWN,
        }
    }
}

struct DeviceButton {
    button: button::Button,
    state: Rc<Cell<ButtonState>>,
}

impl DeviceButton {
    fn new(
        x: i32,
        y: i32,
        size: i32,
        draw_icon: fn(i32, i32),
        sender: app::Sender<Message>,
        device: DeviceKind,
    ) -> Self {
        let mut btn = button::Button::default()
            .with_pos(x, y)
            .with_size(size, size);

        btn.set_frame(FrameType::FlatBox);
        btn.set_color(COLOR_DEFAULT);
        btn.clear_visible_focus();

        let state = Rc::new(Cell::new(ButtonState::Inactive));

        let state_clone = state.clone();
        btn.draw(move |b| {
            let cx = b.x() + b.w() / 2;
            let cy = b.y() + b.h() / 2;
            match state_clone.get() {
                ButtonState::Countdown(countdown) => {
                    draw_countdown_number(cx, cy, countdown);
                }
                _ => {
                    draw_icon(cx, cy);
                }
            }
        });

        btn.set_callback(move |_| sender.send(Message::Toggle(device)));

        Self { button: btn, state }
    }

    fn set_state(&mut self, new_state: ButtonState) {
        self.state.set(new_state);
        self.button.set_color(new_state.color());
        self.button.redraw();
    }

    fn activate(&mut self) {
        self.button.activate();
    }

    fn deactivate(&mut self) {
        self.button.deactivate();
    }
}

pub struct MainUi {
    keyboard_btn: DeviceButton,
    mouse_btn: DeviceButton,
    settings_btn: button::Button,
    hotkey_label: frame::Frame,
}

impl MainUi {
    pub fn new(sender: app::Sender<Message>, initial_hotkey_label: &str) -> Self {
        let mut window = window::Window::default()
            .with_size(WINDOW_W, WINDOW_H)
            .with_label("Lock Keyboard & Mouse");
        window.set_color(COLOR_BG);
        window.size_range(WINDOW_W, WINDOW_H, WINDOW_W, WINDOW_H);

        let btn_size = 100;
        let btn_y = (WINDOW_H - btn_size) / 2;
        let spacing = 30;

        let total_width = btn_size * 3 + spacing * 2;
        let start_x = (WINDOW_W - total_width) / 2;

        let keyboard_btn = DeviceButton::new(
            start_x,
            btn_y,
            btn_size,
            draw_keyboard_icon,
            sender,
            DeviceKind::Keyboard,
        );

        let mouse_btn = DeviceButton::new(
            start_x + btn_size + spacing,
            btn_y,
            btn_size,
            draw_mouse_icon,
            sender,
            DeviceKind::Mouse,
        );

        let mut settings_btn = button::Button::default()
            .with_pos(start_x + (btn_size + spacing) * 2, btn_y)
            .with_size(btn_size, btn_size);
        settings_btn.set_frame(FrameType::FlatBox);
        settings_btn.set_color(COLOR_SETTINGS);
        settings_btn.clear_visible_focus();

        settings_btn.draw(|b| {
            let cx = b.x() + b.w() / 2;
            let cy = b.y() + b.h() / 2;
            draw_settings_icon(cx, cy);
        });

        settings_btn.set_callback(move |_| sender.send(Message::Settings));

        let mut hotkey_label = frame::Frame::default()
            .with_pos(0, WINDOW_H - 25)
            .with_size(WINDOW_W, 20);
        hotkey_label.set_label(initial_hotkey_label);
        hotkey_label.set_label_size(11);
        hotkey_label.set_label_color(Color::from_rgb(120, 120, 120));
        hotkey_label.set_align(fltk::enums::Align::Center);

        window.end();

        let (screen_w, screen_h) = app::screen_size();
        let x = (screen_w as i32 - WINDOW_W) / 2;
        let y = (screen_h as i32 - WINDOW_H) / 2;
        window.set_pos(x, y);

        window.show();

        Self {
            keyboard_btn,
            mouse_btn,
            settings_btn,
            hotkey_label,
        }
    }

    pub fn enable_buttons(&mut self) {
        self.keyboard_btn.activate();
        self.mouse_btn.activate();
        if !is_keyboard_locked() && !is_mouse_locked() {
            self.settings_btn.activate();
        }
    }

    pub fn disable_buttons(&mut self) {
        self.keyboard_btn.deactivate();
        self.mouse_btn.deactivate();
        self.settings_btn.deactivate();
    }

    pub fn sync_state(&mut self) {
        let keyboard_state = if is_keyboard_locked() {
            ButtonState::Active
        } else {
            ButtonState::Inactive
        };
        self.keyboard_btn.set_state(keyboard_state);

        let mouse_state = if is_mouse_locked() {
            ButtonState::Active
        } else {
            ButtonState::Inactive
        };
        self.mouse_btn.set_state(mouse_state);
    }

    pub fn set_countdown(&mut self, seconds: i32) {
        self.mouse_btn.set_state(ButtonState::Countdown(seconds));
    }

    pub fn set_hotkey_label(&mut self, text: &str) {
        self.hotkey_label.set_label(text);
        self.hotkey_label.redraw();
    }
}
