#![cfg(target_os = "android")]

mod clickgui;

use eframe::egui::{self, pos2, vec2, Align2, Color32, FontId, Pos2, Rect};
use jni::objects::{JObject, JString, JValue};
use std::time::Instant;
use winit::platform::android::{activity::AndroidApp, EventLoopBuilderExtAndroid};

const BLUE: Color32 = Color32::from_rgb(12, 110, 253);
const MC: &str = "com.mojang.minecraftpe";
const PLAY_STORE: &str = "com.android.vending";

// Buka Minecraft hanya kalau dipasang dari Play Store
fn launch(app: &AndroidApp) -> Result<(), String> {
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.map_err(|e| e.to_string())?;
    let mut env = vm.attach_current_thread().map_err(|e| e.to_string())?;
    let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };

    let result = (|| -> jni::errors::Result<Result<(), String>> {
        let pm = env
            .call_method(&activity, "getPackageManager", "()Landroid/content/pm/PackageManager;", &[])?
            .l()?;
        let name = env.new_string(MC)?;
        let intent = env
            .call_method(&pm, "getLaunchIntentForPackage", "(Ljava/lang/String;)Landroid/content/Intent;", &[JValue::Object(&name)])?
            .l()?;
        if intent.is_null() {
            return Ok(Err("Minecraft belum terpasang".into()));
        }
        let installer = env
            .call_method(&pm, "getInstallerPackageName", "(Ljava/lang/String;)Ljava/lang/String;", &[JValue::Object(&name)])?
            .l()?;
        let source: String = if installer.is_null() {
            String::new()
        } else {
            let text = JString::from(installer);
            let value = env.get_string(&text)?.into();
            value
        };
        if source != PLAY_STORE {
            return Ok(Err("Cuma bisa untuk Minecraft ORI dari Play Store".into()));
        }
        env.call_method(&activity, "startActivity", "(Landroid/content/Intent;)V", &[JValue::Object(&intent)])?;
        Ok(Ok(()))
    })();

    match result {
        Ok(inner) => inner,
        Err(e) => {
            let _ = env.exception_clear();
            Err(format!("Gagal membuka Minecraft: {e}"))
        }
    }
}

struct PlusApp {
    android: AndroidApp,
    logo: egui::TextureHandle,
    start: Option<Instant>,
    selected: usize,
    message: String,
    gui: clickgui::ClickGui,
}

// 0 sampai 1 di antara detik a dan b, dengan gerakan halus
fn anim(t: f32, a: f32, b: f32) -> f32 {
    let x = ((t - a) / (b - a)).clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

impl PlusApp {
    fn new(cc: &eframe::CreationContext<'_>, android: AndroidApp) -> Self {
        let png = include_bytes!("../res/mipmap-xxxhdpi/ic_launcher.png");
        let mut img = image::load_from_memory(png).expect("logo rusak").to_rgba8();
        // latar hitam ikon dibuat transparan
        for p in img.pixels_mut() {
            let alpha = p.0[2];
            p.0 = [BLUE.r(), BLUE.g(), BLUE.b(), alpha];
        }
        let size = [img.width() as usize, img.height() as usize];
        let color = egui::ColorImage::from_rgba_unmultiplied(size, img.as_raw());
        let logo = cc.egui_ctx.load_texture("logo", color, Default::default());
        Self { android, logo, start: None, selected: 0, message: String::new(), gui: Default::default() }
    }
}

fn background(p: &egui::Painter, r: Rect) {
    let top = Color32::from_rgb(4, 8, 20);
    let bottom = Color32::from_rgb(10, 28, 60);
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(r.left_top(), top);
    mesh.colored_vertex(r.right_top(), top);
    mesh.colored_vertex(r.right_bottom(), bottom);
    mesh.colored_vertex(r.left_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    p.add(mesh);
}

impl eframe::App for PlusApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(native) = ctx.native_pixels_per_point() {
            if (ctx.pixels_per_point() - native.round()).abs() > 0.01 {
                ctx.set_pixels_per_point(native.round());
            }
        }
        let t = self.start.get_or_insert_with(Instant::now).elapsed().as_secs_f32();
        egui::CentralPanel::default().frame(egui::Frame::none()).show(ctx, |ui| {
            let r = ctx.screen_rect();
            let p = ui.painter().clone();
            background(&p, r);
            let c = r.center();
            let white = Color32::from_gray(225);
            let big = r.height() * 0.30;

            // posisi logo: tengah -> geser kiri -> pojok kiri atas
            let font = FontId::proportional(big * 0.32);
            let title_w = p.layout_no_wrap("Plus+ Client".into(), font.clone(), white).size().x;
            let left = pos2(c.x - (title_w + big * 0.7) / 2.0 + big * 0.3, c.y);
            let corner = pos2(r.left() + 70.0, r.top() + 60.0);
            let slide = anim(t, 2.6, 3.2);
            let fly = anim(t, 4.2, 4.9);
            let mut pos: Pos2 = c + (left - c) * slide;
            pos = pos + (corner - pos) * fly;
            let size = egui::lerp(big..=big * 0.45, fly);
            let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            p.image(self.logo.id(), Rect::from_center_size(pos, vec2(size, size)), uv, Color32::WHITE);

            // loading bar
            let bar_alpha = 1.0 - anim(t, 2.3, 2.6);
            if bar_alpha > 0.0 {
                let bar = Rect::from_center_size(pos2(c.x, c.y + big * 0.72), vec2(big * 1.3, 8.0));
                let fill = 0.25 * anim(t, 0.1, 1.2) + 0.75 * anim(t, 1.4, 2.2);
                p.rect_filled(bar, 4.0, Color32::from_gray(80).gamma_multiply(bar_alpha));
                let done = Rect::from_min_size(bar.min, vec2(bar.width() * fill, bar.height()));
                p.rect_filled(done, 4.0, BLUE.gamma_multiply(bar_alpha));
            }

            // nama client muncul lalu hilang
            let title_alpha = anim(t, 2.8, 3.3) * (1.0 - anim(t, 4.2, 4.6));
            if title_alpha > 0.0 {
                p.text(pos2(left.x + big * 0.55, c.y), Align2::LEFT_CENTER, "Plus+ Client", font, white.gamma_multiply(title_alpha));
            }

            let menu = anim(t, 4.7, 5.3);
            if menu > 0.0 {
                let faded = |color: Color32| color.gamma_multiply(menu);
                let small = FontId::proportional(12.0);
                p.text(r.left_top() + vec2(8.0, 6.0), Align2::LEFT_TOP, concat!("Plus+ Client v", env!("CARGO_PKG_VERSION")), small.clone(), faded(Color32::GRAY));
                p.text(r.left_bottom() + vec2(12.0, -10.0), Align2::LEFT_BOTTOM, "TIDAK BERAFILIASI DENGAN MOJANG AB", small.clone(), faded(Color32::GRAY));
                p.text(r.right_top() + vec2(-24.0, 20.0), Align2::RIGHT_TOP, "Player", FontId::proportional(20.0), faded(white));
                p.text(r.right_top() + vec2(-24.0, 46.0), Align2::RIGHT_TOP, "Selamat datang!", small, faded(Color32::GRAY));

                for (i, name) in ["Main", "Opsi", "Plugin"].iter().enumerate() {
                    let y = c.y - 20.0 + i as f32 * 44.0 + (1.0 - menu) * 12.0;
                    let area = Rect::from_min_size(pos2(r.left() + 36.0, y - 20.0), vec2(200.0, 40.0));
                    let clicked = ui.interact(area, egui::Id::new(("menu", i)), egui::Sense::click()).clicked();
                    if clicked && menu >= 1.0 {
                        self.selected = i;
                        self.message = match i {
                            0 => launch(&self.android).err().unwrap_or_default(),
                            1 => {
                                self.gui.open = true;
                                String::new()
                            }
                            _ => format!("{name}: segera hadir"),
                        };
                    }
                    let active = self.selected == i;
                    let shift = if active { 10.0 } else { 0.0 };
                    if active {
                        let a = pos2(area.left(), y - 8.0);
                        p.add(egui::Shape::convex_polygon(vec![a, a + vec2(10.0, 8.0), a + vec2(0.0, 16.0)], faded(BLUE), egui::Stroke::NONE));
                    }
                    let color = if active { BLUE } else { white };
                    p.text(pos2(area.left() + 8.0 + shift, y), Align2::LEFT_CENTER, *name, FontId::proportional(24.0), faded(color));
                }
                p.text(pos2(c.x, r.bottom() - 40.0), Align2::CENTER_CENTER, &self.message, FontId::proportional(16.0), faded(white));
            }
            if menu >= 1.0 {
                self.gui.show(ctx, self.logo.id());
            }
            if t < 5.4 {
                ctx.request_repaint();
            }
        });
    }
}

#[no_mangle]
fn android_main(app: AndroidApp) {
    let android = app.clone();
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "Plus+ Client",
        options,
        Box::new(move |cc| Ok(Box::new(PlusApp::new(cc, android)))),
    );
}
