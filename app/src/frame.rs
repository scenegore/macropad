//! The window's own edge, in place of the desktop's title bar.
use crate::style::{ease, mix, palette};
use eframe::egui::{self, CursorIcon, Id, Rect, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};

/// MACROPAD_SHOT=file.ppm: save a picture of the window and quit.
#[cfg(debug_assertions)]
pub fn shoot(ctx: &egui::Context) {
    let Ok(path) = std::env::var("MACROPAD_SHOT") else { return };
    if let Ok(t) = std::env::var("MACROPAD_THEME") {
        ctx.set_theme(if t == "dark" { egui::Theme::Dark } else { egui::Theme::Light });
    }
    if ctx.input(|i| i.time) > 1.2 && !ctx.data(|d| d.get_temp::<bool>(Id::unique("shot")).unwrap_or(false)) {
        ctx.data_mut(|d| d.insert_temp(Id::unique("shot"), true));
        let done = ctx.clone();
        ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::ScreenshotCallback::new(move |image| {
            let mut out = format!("P6 {} {} 255\n", image.resolution()[0], image.resolution()[1]).into_bytes();
            out.extend(image.pixels().iter().flat_map(|p| [p.r(), p.g(), p.b()]));
            std::fs::write(path, out).expect("the picture's folder");
            done.send_viewport_cmd(egui::ViewportCommand::Close);
        })));
    }
    ctx.request_repaint();
}

/// The window's own edge and buttons, in place of the desktop's title bar.
pub fn window_frame(ui: &mut Ui) {
    use egui::{ResizeDirection as D, ViewportCommand as V};
    let p = palette(ui);
    let all = ui.max_rect();
    let maximized = ui.input(|i| i.viewport().maximized.unwrap_or(false));

    let bar = Rect::from_min_size(all.min, vec2(all.width(), 38.0));
    let r = ui.interact(bar, Id::unique("bar"), Sense::click_and_drag());
    if r.double_clicked() {
        ui.ctx().send_viewport_cmd(V::Maximized(!maximized));
    } else if r.drag_started_by(egui::PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(V::StartDrag);
    }
    for (i, name) in ["Close", "Maximize", "Minimize"].into_iter().enumerate() {
        let c = pos2(all.right() - 24.0 - i as f32 * 30.0, all.top() + 21.0);
        let r = ui.interact(Rect::from_center_size(c, Vec2::splat(28.0)), Id::unique(("window", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        r.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        let over = ease(ui.ctx(), r.id, r.hovered(), 0.12);
        ui.painter().circle_filled(c, 12.0, p.hover.gamma_multiply(over));
        let line = Stroke::new(1.4, mix(p.dim, p.text, over));
        match i {
            0 => {
                ui.painter().line_segment([c + vec2(-4.0, -4.0), c + vec2(4.0, 4.0)], line);
                ui.painter().line_segment([c + vec2(-4.0, 4.0), c + vec2(4.0, -4.0)], line);
            }
            1 => {
                ui.painter().rect_stroke(Rect::from_center_size(c, Vec2::splat(8.0)), 2, line, StrokeKind::Middle);
            }
            _ => {
                ui.painter().line_segment([c + vec2(-4.0, 0.0), c + vec2(4.0, 0.0)], line);
            }
        }
        if r.clicked() {
            ui.ctx().send_viewport_cmd(match i {
                0 => V::Close,
                1 => V::Maximized(!maximized),
                _ => V::Minimized(true),
            });
        }
    }

    if !maximized {
        let (e, k) = (5.0, 14.0); // edge, corner
        let (x, y) = (all.x_range(), all.y_range());
        let zone = |a: f32, b: f32, c: f32, d: f32| Rect::from_min_max(pos2(a, b), pos2(c, d));
        for (i, (rect, dir, cursor)) in [
            (zone(x.min + k, y.min, x.max - k, y.min + e), D::North, CursorIcon::ResizeNorth),
            (zone(x.min + k, y.max - e, x.max - k, y.max), D::South, CursorIcon::ResizeSouth),
            (zone(x.min, y.min + k, x.min + e, y.max - k), D::West, CursorIcon::ResizeWest),
            (zone(x.max - e, y.min + k, x.max, y.max - k), D::East, CursorIcon::ResizeEast),
            (zone(x.min, y.min, x.min + k, y.min + k), D::NorthWest, CursorIcon::ResizeNorthWest),
            (zone(x.max - k, y.min, x.max, y.min + k), D::NorthEast, CursorIcon::ResizeNorthEast),
            (zone(x.min, y.max - k, x.min + k, y.max), D::SouthWest, CursorIcon::ResizeSouthWest),
            (zone(x.max - k, y.max - k, x.max, y.max), D::SouthEast, CursorIcon::ResizeSouthEast),
        ]
        .into_iter()
        .enumerate()
        {
            let r = ui.interact(rect, Id::unique(("edge", i)), Sense::drag()).on_hover_cursor(cursor);
            if r.drag_started_by(egui::PointerButton::Primary) {
                ui.ctx().send_viewport_cmd(V::BeginResize(dir));
            }
        }
    }
}
