use eframe::egui::{
    self, Color32, Context, CursorIcon, PointerButton, ResizeDirection, Sense, Stroke, Ui,
    ViewportCommand,
};

#[cfg(windows)]
pub fn apply_native_rounding() {
    use std::ffi::c_void;
    type Hwnd = *mut c_void;
    type Bool = i32;
    type EnumProc = unsafe extern "system" fn(Hwnd, isize) -> Bool;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThreadId() -> u32;
    }
    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumThreadWindows(thread_id: u32, callback: EnumProc, lparam: isize) -> Bool;
    }
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmSetWindowAttribute(
            hwnd: Hwnd,
            attribute: u32,
            value: *const c_void,
            size: u32,
        ) -> i32;
    }

    unsafe extern "system" fn round_hwnd(hwnd: Hwnd, _: isize) -> Bool {
        const DWMWA_WINDOW_CORNER_PREFERENCE: u32 = 33;
        const DWMWCP_ROUND: u32 = 2;
        let pref = DWMWCP_ROUND;
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_WINDOW_CORNER_PREFERENCE,
                (&raw const pref).cast(),
                std::mem::size_of::<u32>() as u32,
            );
        }
        1
    }

    unsafe {
        EnumThreadWindows(GetCurrentThreadId(), round_hwnd, 0);
    }
}

#[cfg(not(windows))]
pub fn apply_native_rounding() {}

pub fn drag_area(drag: &egui::Response, maximized: bool) {
    if drag.double_clicked_by(PointerButton::Primary) {
        drag.ctx
            .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if drag.drag_started_by(PointerButton::Primary) {
        drag.ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

pub fn theme_toggle(ui: &mut Ui, dark: bool) -> bool {
    let p = super::Palette::of(dark);
    let label = if dark {
        "切换到浅色主题"
    } else {
        "切换到深色主题"
    };
    let (rect, r) = ui.allocate_exact_size(egui::vec2(36., 32.), Sense::click());
    r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    let hover = ui.ctx().animate_bool_with_time(
        r.id.with("hover"),
        r.hovered() || r.has_focus(),
        0.12,
    );
    ui.painter()
        .rect_filled(rect.shrink(1.), 7., p.line.gamma_multiply(hover));
    let c = rect.center();
    let icon_color = if dark { p.mint } else { p.accent };
    let stroke = Stroke::new(1.5, icon_color);
    if dark {
        // Sun icon (switch to light)
        ui.painter().circle_stroke(c, 4.2, stroke);
        for i in 0..8 {
            let angle = (i as f32) * std::f32::consts::FRAC_PI_4;
            let dir = egui::vec2(angle.cos(), angle.sin());
            ui.painter()
                .line_segment([c + dir * 6.5, c + dir * 8.6], stroke);
        }
    } else {
        // Crescent moon icon (switch to dark)
        let bg: Color32 = egui::lerp(
            egui::Rgba::from(p.paper)..=egui::Rgba::from(p.line),
            hover,
        )
        .into();
        ui.painter().circle_filled(c, 6.2, icon_color);
        ui.painter()
            .circle_filled(c + egui::vec2(3.0, -2.6), 5.4, bg);
    }
    // Subtle vertical divider before window controls
    ui.spacing_mut().item_spacing.x = 0.;
    let (sep_rect, _) = ui.allocate_exact_size(egui::vec2(12., 32.), Sense::hover());
    ui.painter().line_segment(
        [
            egui::pos2(sep_rect.center().x, sep_rect.top() + 8.),
            egui::pos2(sep_rect.center().x, sep_rect.bottom() - 8.),
        ],
        Stroke::new(1., p.line),
    );
    r.on_hover_text(label)
        .on_hover_cursor(CursorIcon::PointingHand)
        .clicked()
}

pub fn controls(ui: &mut Ui, maximized: bool) {
    let p = super::Palette::of(ui.visuals().dark_mode);
    ui.spacing_mut().item_spacing.x = 0.;
    for (index, label) in [
        "最小化",
        if maximized {
            "还原窗口"
        } else {
            "最大化"
        },
        "关闭",
    ]
    .into_iter()
    .enumerate()
    {
        let (rect, r) = ui.allocate_exact_size(egui::vec2(36., 32.), Sense::click());
        r.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
        let hover =
            ui.ctx()
                .animate_bool_with_time(r.id.with("hover"), r.hovered() || r.has_focus(), 0.12);
        let bg = if index == 2 {
            Color32::from_rgb(181, 49, 57)
        } else {
            p.line
        };
        ui.painter()
            .rect_filled(rect.shrink(1.), 7., bg.gamma_multiply(hover));
        let c = rect.center();
        let color = if index == 2 && hover > 0.5 {
            Color32::WHITE
        } else {
            p.ink
        };
        let stroke = Stroke::new(1.35, color);
        let line = |x, y, a, b| {
            ui.painter()
                .line_segment([c + egui::vec2(x, y), c + egui::vec2(a, b)], stroke)
        };
        match index {
            0 => {
                line(-5., 3., 5., 3.);
            }
            1 => {
                if maximized {
                    line(-3., -6., 6., -6.);
                    line(6., -6., 6., 2.);
                }
                let side = if maximized { 8. } else { 10. };
                ui.painter().rect_stroke(
                    egui::Rect::from_min_size(
                        c + egui::vec2(-5., if maximized { -3. } else { -5. }),
                        egui::vec2(side, side),
                    ),
                    1.,
                    stroke,
                    egui::StrokeKind::Inside,
                );
            }
            _ => {
                line(-5., -5., 5., 5.);
                line(-5., 5., 5., -5.);
            }
        }
        if r.on_hover_text(label).clicked() {
            ui.ctx().send_viewport_cmd(match index {
                0 => ViewportCommand::Minimized(true),
                1 => ViewportCommand::Maximized(!maximized),
                _ => ViewportCommand::Close,
            });
        }
    }
}

pub fn resize_edges(ctx: &Context) {
    if ctx.input(|i| {
        i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)
    }) {
        return;
    }
    let Some(p) = ctx.pointer_hover_pos() else {
        return;
    };
    let r = ctx.screen_rect();
    if !r.contains(p) {
        return;
    }
    let direction = match (
        p.x - r.left() < 8.,
        r.right() - p.x < 8.,
        p.y - r.top() < 8.,
        r.bottom() - p.y < 8.,
    ) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNwSe),
        (_, true, true, _) => (ResizeDirection::NorthEast, CursorIcon::ResizeNeSw),
        (true, _, _, true) => (ResizeDirection::SouthWest, CursorIcon::ResizeNeSw),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeNwSe),
        _ => match (
            p.x - r.left() < 5.,
            r.right() - p.x < 5.,
            p.y - r.top() < 5.,
            r.bottom() - p.y < 5.,
        ) {
            (true, _, _, _) => (ResizeDirection::West, CursorIcon::ResizeHorizontal),
            (_, true, _, _) => (ResizeDirection::East, CursorIcon::ResizeHorizontal),
            (_, _, true, _) => (ResizeDirection::North, CursorIcon::ResizeVertical),
            (_, _, _, true) => (ResizeDirection::South, CursorIcon::ResizeVertical),
            _ => return,
        },
    };
    ctx.set_cursor_icon(direction.1);
    if ctx.input(|i| i.pointer.button_pressed(PointerButton::Primary)) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction.0));
    }
}
