// HUD + ClickGUI
use egui::{pos2, vec2, Align2, Color32, FontId, Id, Order, Pos2, Rect, Sense, Stroke};
use std::{collections::VecDeque, time::Instant};

const BLUE: Color32 = Color32::from_rgb(12, 110, 253);
const PANEL: Color32 = Color32::from_rgb(17, 21, 32);
const CARD: Color32 = Color32::from_rgb(28, 34, 50);
const NAMES: [&str; 7] = ["FPS", "CPS", "Jam", "Waktu main", "RAM", "Crosshair", "Efek tap"];

#[derive(Clone, Copy)]
struct Module { on: bool, size: f32, bg: bool, pos: Pos2 }

pub struct Ui {
    pub open: bool,
    pub button: Rect,
    mods: [Module; 7],
    setting: Option<usize>,
    frames: VecDeque<Instant>,
    taps: VecDeque<(Instant, Pos2)>,
    start: Instant,
}

fn config() -> String {
    let cmd = std::fs::read_to_string("/proc/self/cmdline").unwrap_or_default();
    format!("/data/data/{}/files/plusclient.cfg", cmd.split(['\0', ':']).next().unwrap_or(""))
}

fn clock() -> String {
    unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut tm);
        format!("{:02}:{:02}", tm.tm_hour, tm.tm_min)
    }
}

fn ram() -> String {
    let s = std::fs::read_to_string("/proc/self/statm").unwrap_or_default();
    let pages: u64 = s.split(' ').nth(1).and_then(|v| v.parse().ok()).unwrap_or(0);
    format!("RAM {} MB", pages * unsafe { libc::sysconf(libc::_SC_PAGESIZE) } as u64 / 1_048_576)
}

fn text(p: &egui::Painter, at: Pos2, s: &str, size: f32, color: Color32) {
    p.text(at, Align2::CENTER_CENTER, s, FontId::proportional(size), color);
}

fn button(ui: &mut egui::Ui, rect: Rect, label: &str, fill: Color32) -> bool {
    let r = ui.interact(rect, Id::new(("btn", label, rect.min.x as i32, rect.min.y as i32)), Sense::click());
    let k = ui.ctx().animate_bool_with_time(r.id, r.is_pointer_button_down_on(), 0.1);
    ui.painter().rect_filled(rect.shrink(2.0 * k), 9.0, fill);
    text(ui.painter(), rect.center(), label, 13.0, Color32::WHITE);
    r.clicked()
}

impl Ui {
    pub fn new() -> Self {
        let mut mods: [Module; 7] = std::array::from_fn(|i| Module { on: false, size: 1.0, bg: true, pos: pos2(70.0, 30.0 + i as f32 * 34.0) });
        let saved = std::fs::read_to_string(config()).unwrap_or_default();
        for (m, line) in mods.iter_mut().zip(saved.lines()) {
            let v: Vec<f32> = line.split(' ').filter_map(|x| x.parse().ok()).collect();
            if let [on, size, bg, x, y] = v[..] {
                *m = Module { on: on > 0.0, size, bg: bg > 0.0, pos: pos2(x, y) };
            }
        }
        Self { open: false, button: Rect::from_min_size(pos2(10.0, 120.0), vec2(44.0, 44.0)), mods, setting: None, frames: VecDeque::new(), taps: VecDeque::new(), start: Instant::now() }
    }

    fn save(&self) {
        let s: String = self.mods.iter().map(|m| format!("{} {} {} {} {}\n", m.on as u8, m.size, m.bg as u8, m.pos.x, m.pos.y)).collect();
        let _ = std::fs::write(config(), s);
    }

    pub fn tap(&mut self, at: Pos2) {
        self.taps.push_back((Instant::now(), at));
    }

    pub fn show(&mut self, ctx: &egui::Context) {
        let now = Instant::now();
        self.frames.push_back(now);
        while self.frames.front().is_some_and(|t| now.duration_since(*t).as_secs_f32() > 1.0) { self.frames.pop_front(); }
        while self.taps.front().is_some_and(|t| now.duration_since(t.0).as_secs_f32() > 1.0) { self.taps.pop_front(); }
        self.hud(ctx);
        let t = ctx.animate_bool_with_time(Id::new("menu"), self.open, 0.22);
        if t > 0.0 {
            self.menu(ctx, t * t * (3.0 - 2.0 * t));
            return;
        }
        egui::Area::new(Id::new("float")).order(Order::Foreground).fixed_pos(self.button.min).show(ctx, |ui| {
            let (rect, r) = ui.allocate_exact_size(self.button.size(), Sense::click_and_drag());
            ui.painter().circle(rect.center(), 21.0, Color32::from_black_alpha(170), Stroke::new(2.0, BLUE));
            text(ui.painter(), rect.center(), "P+", 16.0, Color32::WHITE);
            self.button = self.button.translate(r.drag_delta());
            if r.clicked() { self.open = true; }
        });
    }

    fn hud(&mut self, ctx: &egui::Context) {
        let screen = ctx.screen_rect();
        let effects = ctx.layer_painter(egui::LayerId::new(Order::Background, Id::new("fx")));
        if self.mods[5].on {
            let (c, s) = (screen.center(), 7.0 * self.mods[5].size);
            for d in [vec2(s, 0.0), vec2(0.0, s)] {
                effects.line_segment([c - d, c + d], Stroke::new(1.6, Color32::WHITE));
            }
        }
        if self.mods[6].on {
            for (when, at) in &self.taps {
                let a = when.elapsed().as_secs_f32() / 0.4;
                if a < 1.0 {
                    effects.circle_stroke(*at, (8.0 + 22.0 * a) * self.mods[6].size, Stroke::new(2.0, BLUE.gamma_multiply(1.0 - a)));
                }
            }
        }
        let played = self.start.elapsed().as_secs();
        let values = [
            format!("{} FPS", self.frames.len()),
            format!("{} CPS", self.taps.len()),
            clock(),
            format!("{:02}:{:02}:{:02}", played / 3600, played / 60 % 60, played % 60),
            ram(),
        ];
        for (i, value) in values.iter().enumerate() {
            let fade = ctx.animate_bool_with_time(Id::new(("hud", i)), self.mods[i].on, 0.25);
            if fade == 0.0 { continue; }
            let m = self.mods[i];
            egui::Area::new(Id::new(("mod", i))).order(Order::Middle).fixed_pos(m.pos).interactable(self.open).show(ctx, |ui| {
                ui.set_opacity(fade);
                let galley = ui.painter().layout_no_wrap(value.clone(), FontId::proportional(15.0 * m.size), Color32::WHITE);
                let (rect, r) = ui.allocate_exact_size(galley.size() + vec2(18.0, 8.0) * m.size, Sense::drag());
                if m.bg { ui.painter().rect_filled(rect, 7.0, Color32::from_black_alpha(140)); }
                ui.painter().galley(rect.center() - galley.size() / 2.0, galley, Color32::WHITE);
                if self.open { self.mods[i].pos += r.drag_delta(); }
            });
        }
    }

    fn menu(&mut self, ctx: &egui::Context, t: f32) {
        let screen = ctx.screen_rect();
        egui::Area::new(Id::new("panel")).order(Order::Foreground).fixed_pos(screen.center() - vec2(235.0, 135.0 - (1.0 - t) * 40.0)).show(ctx, |ui| {
            ui.set_opacity(t);
            let (r, _) = ui.allocate_exact_size(vec2(470.0, 270.0), Sense::click());
            ui.painter().rect_filled(r, 16.0, PANEL);
            text(ui.painter(), r.min + vec2(72.0, 28.0), "Plus+ Client", 19.0, Color32::WHITE);
            let close = Rect::from_min_size(pos2(r.right() - 44.0, r.top() + 12.0), vec2(32.0, 30.0));
            if button(ui, close, "X", CARD) {
                self.open = false;
                self.save();
            }
            if let Some(i) = self.setting {
                self.settings(ui, r, i);
                return;
            }
            for (i, name) in NAMES.iter().enumerate() {
                let at = r.min + vec2(14.0 + (i % 4) as f32 * 112.0, 56.0 + (i / 4) as f32 * 102.0);
                let card = Rect::from_min_size(at, vec2(106.0, 96.0));
                ui.painter().rect_filled(card, 12.0, CARD);
                text(ui.painter(), at + vec2(53.0, 22.0), name, 13.0, Color32::WHITE);
                if button(ui, Rect::from_min_size(at + vec2(10.0, 38.0), vec2(86.0, 22.0)), "Atur", PANEL) {
                    self.setting = Some(i);
                }
                let m = &mut self.mods[i];
                let k = ui.ctx().animate_bool_with_time(Id::new(("on", i)), m.on, 0.18);
                let toggle = Rect::from_min_size(at + vec2(32.0, 68.0), vec2(42.0, 20.0));
                if ui.interact(toggle.expand(6.0), Id::new(("toggle", i)), Sense::click()).clicked() {
                    m.on = !m.on;
                }
                let off = Color32::from_rgb(60, 66, 84);
                ui.painter().rect_filled(toggle, 10.0, off.lerp_to_gamma(BLUE, k));
                ui.painter().circle_filled(pos2(toggle.left() + 10.0 + 22.0 * k, toggle.center().y), 7.0, Color32::WHITE);
            }
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui, r: Rect, i: usize) {
        let m = &mut self.mods[i];
        text(ui.painter(), pos2(r.center().x, r.top() + 72.0), NAMES[i], 17.0, Color32::WHITE);
        text(ui.painter(), pos2(r.center().x, r.top() + 108.0), &format!("Ukuran {:.1}x", m.size), 13.0, Color32::GRAY);
        let row = |y: f32, x: f32, w: f32| Rect::from_min_size(pos2(r.center().x + x, r.top() + y), vec2(w, 32.0));
        if button(ui, row(122.0, -70.0, 60.0), "-", CARD) { m.size = (m.size - 0.1).max(0.6); }
        if button(ui, row(122.0, 10.0, 60.0), "+", CARD) { m.size = (m.size + 0.1).min(2.0); }
        if i < 5 {
            let label = if m.bg { "Latar: nyala" } else { "Latar: mati" };
            if button(ui, row(166.0, -70.0, 140.0), label, CARD) { m.bg = !m.bg; }
        }
        if button(ui, row(216.0, -70.0, 140.0), "Kembali", BLUE) { self.setting = None; }
    }
}
