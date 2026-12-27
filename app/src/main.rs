#![cfg_attr(windows, windows_subsystem = "windows")]

mod codes;
mod desktop;
mod device;
mod frame;
mod style;

use codes::{Action, BUTTONS, NOTHING, SLOTS};
use device::{Event, Keys, Problem, Setup};
use eframe::egui::{self, Align2, Color32, CursorIcon, Id, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use std::sync::mpsc::{Receiver, Sender};
use style::{card, chip, ease, mix, palette, segmented, text};

struct App {
    /// None once the window is closing.
    orders: Option<Sender<Setup>>,
    thread: Option<std::thread::JoinHandle<()>>,
    events: Receiver<Event>,
    problem: Option<Problem>,
    /// As they are seen in the drawing, however the pad lies.
    keys: Keys,
    /// The knob is on top instead of on the right.
    upright: bool,
    slot: usize,
    kind: usize,
    saving: bool,
    failed: bool,
    /// When each was last pressed on the pad itself.
    pressed: [f64; 7],
    angle: f32,
}

fn main() -> eframe::Result {
    if std::env::args().nth(1).as_deref() == Some("install") {
        match desktop::install() {
            Ok(done) => println!("{done}"),
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1);
            }
        }
        return Ok(());
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Macropad")
            .with_app_id("ch552-macropad")
            .with_icon(eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png")).expect("our own icon"))
            .with_inner_size([820.0, 760.0])
            .with_min_inner_size([680.0, 560.0])
            .with_decorations(false)
            .with_transparent(true),
        ..Default::default()
    };
    eframe::run_native("ch552-macropad", options, Box::new(|cc| Ok(Box::new(App::new(&cc.egui_ctx)))))
}

fn kind_of(a: &Action) -> usize {
    match a {
        Action::Key(..) => 0,
        Action::Media(_) => 1,
        _ => 2,
    }
}

impl App {
    fn new(ctx: &egui::Context) -> Self {
        style::install(ctx);
        let wake = ctx.clone();
        // development builds can show made-up settings, without a macropad
        let demo = std::env::var("MACROPAD_DEMO").ok().filter(|_| cfg!(debug_assertions));
        let (orders, events, thread) = if demo.is_some() {
            let (o, orders) = std::sync::mpsc::channel();
            let (tx, events) = std::sync::mpsc::channel();
            std::mem::forget((orders, tx));
            (o, events, None)
        } else {
            let (o, events, thread) = device::start(move || wake.request_repaint());
            (o, events, Some(thread))
        };
        let (pad, upright) = if demo.is_some() { (codes::original(), false) } else { device::known() };
        let keys = codes::seen(&pad, upright);
        let mut app = App { orders: Some(orders), thread, events, problem: Some(Problem::Missing), kind: kind_of(&keys[0]), keys, upright, slot: 0, saving: false, failed: false, pressed: [-9.0; 7], angle: 0.0 };
        if let Some(d) = demo {
            app.problem = (d == "missing").then_some(Problem::Missing);
            app.upright = d == "upright";
            if !app.upright {
                app.keys[0] = Action::Key(3, 6);
            }
            if d == "media" {
                app.choose(5);
            }
        }
        app
    }

    fn choose(&mut self, slot: usize) {
        (self.slot, self.kind) = (slot, kind_of(&self.keys[slot]));
    }

    fn set(&mut self, a: Action) {
        if self.keys[self.slot] != a {
            self.keys[self.slot] = a;
            self.send();
        }
    }

    fn send(&mut self) {
        if cfg!(windows) {
            return; // see `page`
        }
        (self.saving, self.failed) = (true, false);
        if let Some(o) = &self.orders {
            let _ = o.send((codes::stored(&self.keys, self.upright), self.upright));
        }
    }

    fn listen(&mut self, now: f64) {
        while let Ok(e) = self.events.try_recv() {
            match e {
                Event::Connected => self.problem = None,
                Event::Gone(p) => self.problem = Some(p),
                Event::Saved => self.saving = false,
                Event::NotSaved => (self.saving, self.failed) = (false, true),
                Event::Pressed(button) => {
                    let i = (0..SLOTS.len()).find(|s| codes::button_at(*s, self.upright) == button).unwrap_or(button);
                    self.pressed[i] = now;
                    self.angle += match i {
                        4 => -0.3,
                        6 => 0.3,
                        _ => 0.0,
                    };
                }
            }
        }
    }

    /// The pad from above. A press on the real one lights up here.
    fn drawing(&mut self, ui: &mut Ui) {
        const KEY: f32 = 104.0;
        const GAP: f32 = 10.0;
        let p = palette(ui);
        let now = ui.input(|i| i.time);
        // from lying (0) to standing (1)
        let turn = ease(ui.ctx(), Id::unique("upright"), self.upright, 0.3);
        let (lying, standing) = (vec2(2.0 * KEY + 200.0 + 4.0 * GAP, 2.0 * KEY + 3.0 * GAP + 8.0), vec2(2.0 * KEY + 3.0 * GAP + 8.0, 2.0 * KEY + 176.0 + 4.0 * GAP));
        let size = lying + (standing - lying) * turn;
        let (space, _) = ui.allocate_exact_size(vec2(ui.available_width(), size.y + 8.0), Sense::hover());
        let body = Rect::from_center_size(space.center(), size);
        ui.painter().rect(body, 26, p.card, Stroke::new(1.0, p.line), StrokeKind::Inside);
        let at = body.min + vec2(GAP + 4.0, GAP + 4.0 + (168.0 + GAP) * turn);
        let knob = pos2(body.right() - GAP - 100.0, body.center().y - 34.0).lerp(pos2(body.center().x, body.top() + 56.0), turn);
        let below = 88.0 - 6.0 * turn;
        let angle = ui.ctx().animate_value_with_time(Id::unique("angle"), self.angle, 0.12);
        let mut chosen = None;
        for i in 0..SLOTS.len() {
            let rect = if i < 4 {
                Rect::from_min_size(at + vec2((i % 2) as f32 * (KEY + GAP), (i / 2) as f32 * (KEY + GAP)), Vec2::splat(KEY))
            } else {
                match i {
                    5 => Rect::from_center_size(knob, Vec2::splat(76.0)),
                    4 => Rect::from_center_size(knob + vec2(-51.0, below), vec2(96.0, 60.0)),
                    _ => Rect::from_center_size(knob + vec2(51.0, below), vec2(96.0, 60.0)),
                }
            };
            let r = ui.interact(rect, Id::unique(("slot", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            r.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, self.slot == i, SLOTS[i]));
            if r.clicked() {
                chosen = Some(i);
            }
            let on = ease(ui.ctx(), r.id.with("on"), self.slot == i, 0.16);
            let over = ease(ui.ctx(), r.id.with("over"), r.hovered(), 0.12);
            let glow = (1.0 - (now - self.pressed[i]) as f32 / 0.35).clamp(0.0, 1.0);
            if glow > 0.0 {
                ui.ctx().request_repaint();
            }
            let face = mix(mix(mix(p.raised, p.hover, over), p.accent, on), Color32::from_rgb(70, 200, 120), glow);
            let ink = mix(p.text, p.on_accent, on);
            if i == 5 {
                ui.painter().circle_filled(knob, 38.0 - 2.0 * glow, face);
                let d = Vec2::angled(angle - std::f32::consts::FRAC_PI_2);
                ui.painter().line_segment([knob + d * 20.0, knob + d * 31.0], Stroke::new(3.0, ink));
                let label = short(&self.keys[i], 7);
                text(ui, knob, Align2::CENTER_CENTER, &label, 12.0, ink);
            } else {
                ui.painter().rect_filled(rect.shrink(2.0 * glow), if i < 4 { 16 } else { 12 }, face);
                let (lift, wide) = if i < 4 { (0.0, 12) } else { (8.0, 12) };
                if i >= 4 {
                    text(ui, rect.center() - vec2(0.0, 12.0), Align2::CENTER_CENTER, SLOTS[i], 11.0, mix(p.dim, p.on_accent, on));
                }
                text(ui, rect.center() + vec2(0.0, lift), Align2::CENTER_CENTER, &short(&self.keys[i], wide), if i < 4 { 14.0 } else { 12.5 }, ink);
            }
        }
        if let Some(i) = chosen {
            self.choose(i);
        }
        // Every key stays where it is seen, so turning stores them in other buttons.
        if !cfg!(windows) {
            // beside the drawing, without moving what comes below
            let place = Rect::from_min_size(space.min + vec2(0.0, 4.0), vec2(74.0, 32.0));
            let b = ui.new_child(egui::UiBuilder::new().max_rect(place)).add_sized(place.size(), egui::Button::new("Rotate"));
            if b.on_hover_text(if self.upright { "Lay it down, with the knob on the right" } else { "Stand it up, with the knob on top" }).clicked() {
                self.upright = !self.upright;
                self.send();
            }
        }
    }

    fn keys_editor(&mut self, ui: &mut Ui) {
        let before = if let Action::Key(m, k) = self.keys[self.slot] { (m, k) } else { (0, 0) };
        let (mut mods, mut key) = before;
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
            for (bit, name) in codes::MODS {
                if chip(ui, name, mods & bit != 0).clicked() {
                    mods ^= bit;
                }
            }
            ui.end_row();
            for (code, name) in codes::KEYS {
                if chip(ui, name, key == *code).clicked() {
                    key = if key == *code { 0 } else { *code };
                }
            }
        });
        // only looking at the list must not replace something of another kind
        if (mods, key) != before {
            self.set(Action::Key(mods, key));
        }
    }

    fn page(&mut self, ui: &mut Ui) {
        self.drawing(ui);
        ui.add_space(4.0);
        card(ui, SLOTS[self.slot], "", |ui| {
            if self.slot >= BUTTONS {
                let dim = palette(ui).dim;
                ui.label(RichText::new(format!("Knob: {}. It can't be changed over USB.", self.keys[self.slot].label())).color(dim));
                return;
            }
            if cfg!(windows) {
                let text = "Windows always sends this pad 64 bytes at once, which makes it stop until it is plugged in again. Change its keys on Linux; they work on Windows afterwards.";
                ui.label(RichText::new(text).color(palette(ui).dim));
                return;
            }
            segmented(ui, "kind", &mut self.kind, &[(0, "Keys"), (1, "Media"), (2, "Mouse")]);
            ui.add_space(2.0);
            if self.kind == 0 {
                return self.keys_editor(ui);
            }
            let now = self.keys[self.slot].clone();
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                let media: Vec<(Action, &str)> = codes::MEDIA.iter().map(|m| (Action::Media(m.0), m.1)).collect();
                for (a, name) in if self.kind == 1 { &media[..] } else { codes::MOUSE } {
                    if chip(ui, name, now == *a).clicked() {
                        self.set(if now == *a { NOTHING } else { a.clone() });
                    }
                }
            });
        });
        ui.add_space(2.0);
        if self.keys != codes::original() {
            let sure = Id::unique("sure");
            let time = ui.input(|i| i.time);
            let asked = ui.data(|d| d.get_temp::<f64>(sure)).is_some_and(|t| time - t < 4.0);
            if !cfg!(windows) && ui.button(if asked { "Click again to reset" } else { "Original keys" }).clicked() {
                if asked {
                    self.keys = codes::original();
                    self.choose(self.slot);
                    self.send();
                }
                ui.data_mut(|d| d.insert_temp(sure, if asked { -9.0 } else { time }));
                ui.ctx().request_repaint_after(std::time::Duration::from_secs_f32(4.1));
            }
        }
    }

    fn missing(&mut self, ui: &mut Ui, problem: Problem) {
        let p = palette(ui);
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.32);
            let (space, _) = ui.allocate_exact_size(vec2(120.0, 80.0), Sense::hover());
            let c = space.center();
            for i in 0..4 {
                ui.painter().rect_stroke(Rect::from_center_size(c + vec2(-40.0 + 28.0 * (i % 2) as f32, -14.0 + 28.0 * (i / 2) as f32), Vec2::splat(22.0)), 6, Stroke::new(2.0, p.dim), StrokeKind::Middle);
            }
            let k = c + vec2(32.0, 0.0);
            ui.painter().circle_stroke(k, 18.0, Stroke::new(2.0, p.dim));
            let d = Vec2::angled(ui.input(|i| i.time) as f32);
            ui.painter().line_segment([k + d * 6.0, k + d * 13.0], Stroke::new(2.0, p.dim));
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(33));
            ui.add_space(8.0);
            let (head, line) = match problem {
                Problem::Missing => ("Plug in the macropad", ""),
                Problem::NoAccess => ("No permission to talk to the macropad", "Allow it once; your password is asked for."),
            };
            ui.label(RichText::new(head).size(20.0));
            ui.label(RichText::new(line).color(p.dim));
            if problem == Problem::NoAccess && ui.button("Allow").clicked() {
                std::thread::spawn(device::grant);
            }
        });
    }
}

fn short(a: &Action, most: usize) -> String {
    let s = a.label();
    if s.chars().count() <= most { s } else { s.chars().take(most - 1).collect::<String>().trim_end_matches([',', ' ', '+']).to_owned() + "…" }
}

impl eframe::App for App {
    /// A change made just before closing still has to get into the pad, and never by half.
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        self.orders = None;
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        [0.0; 4] // the rounded corners
    }

    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.listen(ui.input(|i| i.time));
        #[cfg(debug_assertions)]
        frame::shoot(ui.ctx());
        let p = palette(ui);
        let round = if ui.input(|i| i.viewport().maximized.unwrap_or(false)) { 0 } else { 14 };
        ui.painter().rect(ui.max_rect(), round, p.back, Stroke::new(if round == 0 { 0.0 } else { 1.0 }, p.line), StrokeKind::Inside);
        frame::window_frame(ui);
        let top = ui.max_rect().left_top() + vec2(24.0, 24.0);
        text(ui, top, Align2::LEFT_CENTER, "Macropad", 19.0, p.text);
        let busy = ease(ui.ctx(), Id::unique("saving"), self.problem.is_none() && (self.saving || self.failed), 0.25);
        text(ui, top + vec2(106.0, 1.0), Align2::LEFT_CENTER, if self.failed { "Couldn't save" } else { "Saving" }, 12.5, p.dim.gamma_multiply(busy));
        egui::CentralPanel::default().frame(egui::Frame::new().inner_margin(egui::Margin { left: 2, right: 2, top: 46, bottom: 2 })).show(ui, |ui| {
            if let Some(problem) = self.problem {
                return self.missing(ui, problem);
            }
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                egui::Frame::new().inner_margin(egui::Margin { left: 22, right: 22, top: 4, bottom: 18 }).show(ui, |ui| self.page(ui));
            });
        });
    }
}
