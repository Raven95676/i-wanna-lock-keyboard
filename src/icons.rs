use fltk::draw::*;
use fltk::enums::Color;

pub fn draw_keyboard_icon(cx: i32, cy: i32) {
    set_draw_color(Color::White);
    set_line_style(LineStyle::Solid, 3);

    // 键盘外框
    draw_rect(cx - 40, cy - 20, 80, 40);

    // 键盘按键
    set_line_style(LineStyle::Solid, 2);
    for i in 0..5 {
        draw_rect(cx - 33 + i * 14, cy - 14, 10, 8);
    }
    for i in 0..5 {
        draw_rect(cx - 33 + i * 14, cy - 2, 10, 8);
    }

    // 空格
    draw_rect(cx - 25, cy + 10, 50, 6);
}

pub fn draw_mouse_icon(cx: i32, cy: i32) {
    set_draw_color(Color::White);
    set_line_style(LineStyle::Solid, 3);

    // 鼠标外形
    draw_rounded_rect(cx - 20, cy - 30, 40, 55, 15);

    // 鼠标中键分割线
    draw_line(cx, cy - 30, cx, cy - 5);

    // 滚轮
    set_line_style(LineStyle::Solid, 2);
    draw_line(cx - 5, cy - 20, cx + 5, cy - 20);
    draw_line(cx - 5, cy - 15, cx + 5, cy - 15);
}

pub fn draw_settings_icon(cx: i32, cy: i32) {
    set_draw_color(Color::White);

    // 绘制齿轮中心圆
    set_line_style(LineStyle::Solid, 3);
    draw_circle(cx as f64, cy as f64, 12.0);

    // 绘制齿轮齿（8个齿）
    let teeth_count = 8;
    let outer_radius = 25.0;
    let inner_radius = 18.0;

    for i in 0..teeth_count {
        let angle1 = (i as f64) * std::f64::consts::PI * 2.0 / (teeth_count as f64);
        let angle2 = (i as f64 + 0.3) * std::f64::consts::PI * 2.0 / (teeth_count as f64);
        let angle3 = (i as f64 + 0.7) * std::f64::consts::PI * 2.0 / (teeth_count as f64);
        let angle4 = (i as f64 + 1.0) * std::f64::consts::PI * 2.0 / (teeth_count as f64);

        // 计算齿轮齿的四个点
        let x1 = cx + (inner_radius * angle1.cos()) as i32;
        let y1 = cy + (inner_radius * angle1.sin()) as i32;
        let x2 = cx + (outer_radius * angle2.cos()) as i32;
        let y2 = cy + (outer_radius * angle2.sin()) as i32;
        let x3 = cx + (outer_radius * angle3.cos()) as i32;
        let y3 = cy + (outer_radius * angle3.sin()) as i32;
        let x4 = cx + (inner_radius * angle4.cos()) as i32;
        let y4 = cy + (inner_radius * angle4.sin()) as i32;

        // 绘制齿轮齿
        set_line_style(LineStyle::Solid, 2);
        draw_line(x1, y1, x2, y2);
        draw_line(x2, y2, x3, y3);
        draw_line(x3, y3, x4, y4);
    }
}

pub fn draw_countdown_number(cx: i32, cy: i32, number: i32) {
    set_draw_color(Color::White);
    set_line_style(LineStyle::Solid, 6);

    let seg_width = 30;
    let seg_height = 25;

    let draw_segment_a = || {
        draw_line(
            cx - seg_width / 2,
            cy - seg_height,
            cx + seg_width / 2,
            cy - seg_height,
        )
    };
    let draw_segment_b = || draw_line(cx + seg_width / 2, cy - seg_height, cx + seg_width / 2, cy);
    let draw_segment_c = || draw_line(cx + seg_width / 2, cy, cx + seg_width / 2, cy + seg_height);
    let draw_segment_d = || {
        draw_line(
            cx - seg_width / 2,
            cy + seg_height,
            cx + seg_width / 2,
            cy + seg_height,
        )
    };
    let draw_segment_e = || draw_line(cx - seg_width / 2, cy, cx - seg_width / 2, cy + seg_height);
    let draw_segment_g = || draw_line(cx - seg_width / 2, cy, cx + seg_width / 2, cy);

    match number {
        3 => {
            draw_segment_a();
            draw_segment_b();
            draw_segment_c();
            draw_segment_d();
            draw_segment_g();
        }
        2 => {
            draw_segment_a();
            draw_segment_b();
            draw_segment_d();
            draw_segment_e();
            draw_segment_g();
        }
        1 => {
            draw_segment_b();
            draw_segment_c();
        }
        _ => {}
    }
}
