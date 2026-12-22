// ClickGUI: tidak bergantung pada app, supaya bisa dipakai lagi di mod .so
use eframe::egui::{self, vec2, Align2, Color32, Id, Order, RichText, Sense};

const BLUE: Color32 = Color32::from_rgb(12, 110, 253);

struct Module {
    name: &'static str,
    on: bool,
    size: f32,
    background: bool,
}

pub struct ClickGui {
    pub open: bool,
    modules: Vec<Module>,
    search: String,
    keyboard: bool,
    setting: Option<usize>,
    pos: egui::Pos2,
}

impl Default for ClickGui {
    fn default() -> Self {
        let modules = ["FPS Display", "CPS Counter", "Fullbright"]
            .into_iter()
            .map(|name| Module { name, on: false, size: 1.0, background: true })
            .collect();
        Self { open: false, modules, search: String::new(), keyboard: false, setting: None, pos: egui::pos2(24.0, 120.0) }
    }
}

fn button(text: &str, fill: Color32) -> egui::Button<'_> {
    egui::Button::new(RichText::new(text).color(Color32::WHITE).size(15.0))
        .fill(fill)
        .rounding(8.0)
        .min_size(vec2(34.0, 32.0))
}

impl ClickGui {
    pub fn show(&mut self, ctx: &egui::Context, logo: egui::TextureId) {
        let t = ctx.animate_bool_with_time(Id::new("gui_anim"), self.open, 0.25);
        let screen = ctx.screen_rect();

        // tombol P+ melayang, bisa digeser
        if !self.open && t == 0.0 {
            egui::Area::new(Id::new("float")).order(Order::Foreground).fixed_pos(self.pos).show(ctx, |ui| {
                let (rect, resp) = ui.allocate_exact_size(vec2(56.0, 56.0), Sense::click_and_drag());
                ui.painter().circle_filled(rect.center(), 28.0, Color32::from_black_alpha(190));
                egui::Image::new((logo, vec2(40.0, 40.0))).paint_at(ui, rect.shrink(8.0));
                self.pos += resp.drag_delta();
                if resp.clicked() {
                    self.open = true;
                }
            });
            return;
        }

        egui::Area::new(Id::new("dim")).order(Order::Middle).fixed_pos(screen.min).show(ctx, |ui| {
            let (rect, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            ui.painter().rect_filled(rect, 0.0, Color32::from_black_alpha((170.0 * t) as u8));
        });

        egui::Area::new(Id::new("panel"))
            .order(Order::Foreground)
            .anchor(Align2::CENTER_CENTER, vec2(0.0, (1.0 - t) * 60.0))
            .show(ctx, |ui| {
                ui.set_opacity(t);
                egui::Frame::none()
                    .fill(Color32::from_rgb(12, 18, 34))
                    .rounding(16.0)
                    .inner_margin(14.0)
                    .show(ui, |ui| self.panel(ui, screen.height(), logo));
            });
    }

    fn panel(&mut self, ui: &mut egui::Ui, height: f32, logo: egui::TextureId) {
        ui.set_width(440.0);
        ui.horizontal(|ui| {
            ui.add(egui::Image::new((logo, vec2(32.0, 32.0))));
            let text = if self.search.is_empty() { "Cari modul..." } else { &self.search };
            if ui.add(button(text, Color32::from_gray(45)).min_size(vec2(220.0, 32.0))).clicked() {
                self.keyboard = !self.keyboard;
            }
            if ui.add(button("X", Color32::from_rgb(170, 40, 50))).clicked() {
                self.open = false;
                self.keyboard = false;
            }
        });
        ui.add_space(8.0);

        // keyboard sendiri, karena keyboard HP belum jalan di sini
        if self.keyboard {
            ui.horizontal_wrapped(|ui| {
                for c in 'A'..='Z' {
                    if ui.add(button(&c.to_string(), Color32::from_gray(45))).clicked() {
                        self.search.push(c);
                    }
                }
                if ui.add(button("Hapus", Color32::from_gray(70))).clicked() {
                    self.search.pop();
                }
                if ui.add(button("OK", BLUE)).clicked() {
                    self.keyboard = false;
                }
            });
            return;
        }

        let query = self.search.to_lowercase().replace(' ', "");
        egui::ScrollArea::vertical().max_height(height - 110.0).show(ui, |ui| {
            for (i, m) in self.modules.iter_mut().enumerate() {
                if !m.name.to_lowercase().replace(' ', "").contains(&query) {
                    continue;
                }
                ui.horizontal(|ui| {
                    ui.add_sized([250.0, 32.0], egui::Label::new(RichText::new(m.name).size(17.0).color(Color32::WHITE)));
                    let (text, fill) = if m.on { ("ON", BLUE) } else { ("OFF", Color32::from_gray(60)) };
                    if ui.add(button(text, fill).min_size(vec2(60.0, 32.0))).clicked() {
                        m.on = !m.on;
                    }
                    if ui.add(button("Setting", Color32::from_gray(45))).clicked() {
                        self.setting = if self.setting == Some(i) { None } else { Some(i) };
                    }
                });
                if self.setting == Some(i) {
                    ui.add(egui::Slider::new(&mut m.size, 0.5..=2.0).text("Ukuran"));
                    ui.checkbox(&mut m.background, "Tampilkan latar");
                }
                ui.add_space(6.0);
            }
        });
    }
}
