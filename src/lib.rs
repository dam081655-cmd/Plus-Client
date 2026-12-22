#![cfg(target_os = "android")]

use eframe::egui;
use winit::platform::android::{activity::AndroidApp, EventLoopBuilderExtAndroid};

struct PlusApp;

impl eframe::App for PlusApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let blue = egui::Color32::from_rgb(12, 110, 253);
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_space(48.0);
            ui.vertical_centered(|ui| {
                ui.label(egui::RichText::new("PLUS+ CLIENT").size(32.0).color(blue).strong());
                ui.label("Versi 0.1.0 (tahap awal)");
                ui.add_space(24.0);
                for fitur in ["FPS Display", "CPS Counter", "Fullbright"] {
                    ui.label(egui::RichText::new(format!("{fitur}: segera hadir")).size(18.0));
                    ui.add_space(8.0);
                }
            });
        });
    }
}

#[no_mangle]
fn android_main(app: AndroidApp) {
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(move |builder| {
            builder.with_android_app(app);
        })),
        ..Default::default()
    };
    let _ = eframe::run_native("Plus+ Client", options, Box::new(|_| Ok(Box::new(PlusApp))));
}
