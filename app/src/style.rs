//! Colours, type and the few controls the app is made of. Everything that changes, moves there.
use eframe::egui::{self, Color32, CursorIcon, FontId, Id, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};

#[derive(Clone, Copy)]
pub struct Palette {
    pub back: Color32,
    pub card: Color32,
    pub line: Color32,
    pub raised: Color32,
    pub hover: Color32,
    pub text: Color32,
    pub dim: Color32,
    pub accent: Color32,
    pub on_accent: Color32,
}

const DARK: Palette = Palette {
    back: Color32::BLACK,
    card: Color32::from_gray(10),
    line: Color32::from_gray(30),
    raised: Color32::from_gray(22),
    hover: Color32::from_gray(40),
    text: Color32::from_gray(240),
    dim: Color32::from_gray(135),
    accent: Color32::WHITE,
    on_accent: Color32::BLACK,
};
const LIGHT: Palette = Palette {
    back: Color32::WHITE,
    card: Color32::from_gray(250),
    line: Color32::from_gray(228),
    raised: Color32::from_gray(238),
    hover: Color32::from_gray(222),
    text: Color32::from_gray(18),
    dim: Color32::from_gray(110),
    accent: Color32::from_gray(16),
    on_accent: Color32::WHITE,
};

pub fn palette(ui: &Ui) -> Palette {
    if ui.visuals().dark_mode { DARK } else { LIGHT }
}

pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    a.lerp_to_gamma(b, t.clamp(0.0, 1.0))
}

/// 0 to 1 and back, quickly out and gently in.
pub fn ease(ctx: &egui::Context, id: Id, on: bool, seconds: f32) -> f32 {
    ctx.animate_bool_with_time_and_easing(id, on, seconds, egui::emath::easing::cubic_out)
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("sans".into(), egui::FontData::from_static(include_bytes!("../assets/AdwaitaSans-Regular.ttf")).into());
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "sans".into());
    ctx.set_fonts(fonts);
    ctx.set_theme(egui::ThemePreference::System);
    for (theme, p) in [(egui::Theme::Dark, DARK), (egui::Theme::Light, LIGHT)] {
        ctx.style_mut_of(theme, |s| {
            use egui::TextStyle::*;
            s.text_styles = [(Heading, 24.0), (Body, 14.0), (Button, 14.0), (Small, 12.0)].map(|(t, z)| (t, FontId::proportional(z))).into();
            s.text_styles.insert(Monospace, FontId::monospace(13.0));
            s.animation_time = 0.14;
            s.interaction.selectable_labels = false;
            s.spacing.item_spacing = vec2(10.0, 10.0);
            s.spacing.button_padding = vec2(12.0, 7.0);
            s.spacing.interact_size.y = 32.0;
            s.spacing.slider_width = 190.0;
            s.spacing.menu_margin = 8.into();
            let v = &mut s.visuals;
            v.panel_fill = p.back;
            v.window_fill = p.card;
            v.window_stroke = Stroke::new(1.0, p.line);
            v.menu_corner_radius = 12.into();
            v.extreme_bg_color = p.raised;
            v.text_edit_bg_color = Some(p.raised);
            v.weak_text_color = Some(p.dim);
            v.popup_shadow = egui::Shadow { offset: [0, 10], blur: 30, spread: 0, color: Color32::from_black_alpha(if theme == egui::Theme::Dark { 200 } else { 40 }) };
            v.selection.bg_fill = p.accent;
            v.selection.stroke = Stroke::new(1.0, p.on_accent);
            v.slider_trailing_fill = true;
            v.handle_shape = egui::style::HandleShape::Circle;
            v.widgets.noninteractive.fg_stroke = Stroke::new(1.0, p.text);
            v.widgets.noninteractive.bg_stroke = Stroke::new(1.0, p.line);
            for (w, fill) in [(&mut v.widgets.inactive, p.raised), (&mut v.widgets.hovered, p.hover), (&mut v.widgets.active, p.hover), (&mut v.widgets.open, p.hover)] {
                w.corner_radius = 9.into();
                w.bg_stroke = Stroke::NONE;
                w.expansion = 0.0;
                w.fg_stroke = Stroke::new(1.0, p.text);
                (w.bg_fill, w.weak_bg_fill) = (fill, fill);
            }
        });
    }
}

pub fn text(ui: &Ui, at: Pos2, anchor: egui::Align2, s: &str, size: f32, color: Color32) -> Rect {
    ui.painter().text(at, anchor, s, FontId::proportional(size), color)
}

fn width(ui: &Ui, s: &str, size: f32) -> f32 {
    ui.painter().layout_no_wrap(s.to_owned(), FontId::proportional(size), Color32::WHITE).size().x
}

/// A titled box. Its title sits above the content, and an optional line of help under it.
pub fn card<R>(ui: &mut Ui, title: &str, help: &str, content: impl FnOnce(&mut Ui) -> R) -> R {
    let p = palette(ui);
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0, p.line))
        .corner_radius(16)
        .inner_margin(18)
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            if !title.is_empty() {
                ui.label(egui::RichText::new(title).size(15.0));
            }
            if !help.is_empty() {
                ui.add_space(-6.0);
                ui.label(egui::RichText::new(help).size(12.5).color(p.dim));
            }
            content(ui)
        })
        .inner
}

/// One of a few choices, with a pill that slides to the chosen one.
pub fn segmented<T: PartialEq + Copy>(ui: &mut Ui, id: &str, value: &mut T, options: &[(T, &str)]) -> bool {
    let p = palette(ui);
    let id = ui.make_persistent_id(id);
    let widths: Vec<f32> = options.iter().map(|o| width(ui, o.1, 13.5) + 28.0).collect();
    let (space, _) = ui.allocate_exact_size(vec2(widths.iter().sum::<f32>() + 6.0, 34.0), Sense::hover());
    ui.painter().rect_filled(space, 11, p.raised);
    let mut x = space.left() + 3.0;
    let mut changed = false;
    let slots: Vec<Rect> = widths
        .iter()
        .map(|w| {
            let r = Rect::from_min_size(pos2(x, space.top() + 3.0), vec2(*w, 28.0));
            x += w;
            r
        })
        .collect();
    let now = options.iter().position(|o| o.0 == *value);
    if let Some(i) = now {
        let left = ui.ctx().animate_value_with_time(id.with("x"), slots[i].left() - space.left(), 0.16) + space.left();
        let w = ui.ctx().animate_value_with_time(id.with("w"), slots[i].width(), 0.16);
        ui.painter().rect_filled(Rect::from_min_size(pos2(left, slots[i].top()), vec2(w, 28.0)), 9, p.accent);
    }
    for (i, (v, name)) in options.iter().enumerate() {
        let r = ui.interact(slots[i], id.with(i), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        r.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, now == Some(i), *name));
        if r.clicked() && now != Some(i) {
            *value = *v;
            changed = true;
        }
        let on = ease(ui.ctx(), id.with((i, "on")), now == Some(i), 0.16);
        let over = ease(ui.ctx(), id.with((i, "over")), r.hovered(), 0.12);
        text(ui, slots[i].center(), egui::Align2::CENTER_CENTER, name, 13.5, mix(mix(p.dim, p.text, over), p.on_accent, on));
    }
    changed
}

/// A button for a choice among many: outlined, filled white when chosen.
pub fn chip(ui: &mut Ui, name: &str, chosen: bool) -> Response {
    let p = palette(ui);
    let w = (width(ui, name, 13.0) + 22.0).max(40.0);
    let (space, r) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
    r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, chosen, name));
    let on = ease(ui.ctx(), r.id.with("on"), chosen, 0.14);
    let over = ease(ui.ctx(), r.id.with("over"), r.hovered(), 0.12);
    let down = ease(ui.ctx(), r.id.with("down"), r.is_pointer_button_down_on(), 0.06);
    let face = space.shrink(down * 1.5);
    ui.painter().rect(face, 10, mix(mix(p.card, p.hover, over), p.accent, on), Stroke::new(1.0, mix(p.line, p.accent, on)), StrokeKind::Inside);
    text(ui, face.center(), egui::Align2::CENTER_CENTER, name, 13.0, mix(p.text, p.on_accent, on));
    r.on_hover_cursor(CursorIcon::PointingHand)
}
