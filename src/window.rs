use eframe::egui::{
    self, Color32, Context, CursorIcon, PointerButton, ResizeDirection, Sense, Stroke, Ui,
    ViewportCommand,
};

pub fn drag_area(drag: &egui::Response, maximized: bool) {
    if drag.double_clicked_by(PointerButton::Primary) {
        drag.ctx
            .send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if drag.drag_started_by(PointerButton::Primary) {
        drag.ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

pub fn controls(ui: &mut Ui, maximized: bool) {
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
            super::LINE
        };
        ui.painter()
            .rect_filled(rect.shrink(1.), 5., bg.gamma_multiply(hover));
        let c = rect.center();
        let color = if index == 2 && hover > 0.5 {
            Color32::WHITE
        } else {
            super::INK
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
        p.x - r.left() < 5.,
        r.right() - p.x < 5.,
        p.y - r.top() < 5.,
        r.bottom() - p.y < 5.,
    ) {
        (true, _, true, _) => (ResizeDirection::NorthWest, CursorIcon::ResizeNwSe),
        (_, true, true, _) => (ResizeDirection::NorthEast, CursorIcon::ResizeNeSw),
        (true, _, _, true) => (ResizeDirection::SouthWest, CursorIcon::ResizeNeSw),
        (_, true, _, true) => (ResizeDirection::SouthEast, CursorIcon::ResizeNwSe),
        (true, _, _, _) => (ResizeDirection::West, CursorIcon::ResizeHorizontal),
        (_, true, _, _) => (ResizeDirection::East, CursorIcon::ResizeHorizontal),
        (_, _, true, _) => (ResizeDirection::North, CursorIcon::ResizeVertical),
        (_, _, _, true) => (ResizeDirection::South, CursorIcon::ResizeVertical),
        _ => return,
    };
    ctx.set_cursor_icon(direction.1);
    if ctx.input(|i| i.pointer.button_pressed(PointerButton::Primary)) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(direction.0));
    }
}
