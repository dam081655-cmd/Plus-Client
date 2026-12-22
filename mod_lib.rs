// Mod LeviLauncher: ClickGUI cuma ada di dalam proses Minecraft
#![cfg(target_os = "android")]
mod gl;
mod ui;

use std::cell::RefCell;
use std::ffi::{c_char, c_int, c_void};
use std::sync::{atomic::{AtomicBool, AtomicUsize, Ordering::SeqCst}, Arc, Mutex};

type Egl = *mut c_void;
type Swap = unsafe extern "C" fn(Egl, Egl) -> u32;
type Touch = extern "C" fn(c_int, c_int, f32, f32) -> bool;

#[link(name = "EGL")]
extern "C" {
    fn eglQuerySurface(d: Egl, s: Egl, attr: i32, out: *mut i32) -> u32;
    fn eglGetCurrentContext() -> Egl;
    fn eglGetProcAddress(name: *const c_char) -> *const c_void;
}

#[repr(C)]
struct Input { touch: unsafe extern "C" fn(Touch) }

struct Shared {
    events: Vec<(i32, i32, f32, f32)>,
    button: [f32; 4], // tombol P+ dalam piksel
    open: bool,
    grabbed: u32,
}

static SHARED: Mutex<Shared> = Mutex::new(Shared { events: Vec::new(), button: [0.0; 4], open: false, grabbed: 0 });
static ORIGINAL: AtomicUsize = AtomicUsize::new(0);
static ENABLED: AtomicBool = AtomicBool::new(false);

extern "C" fn on_touch(action: c_int, id: c_int, x: f32, y: f32) -> bool {
    if !ENABLED.load(SeqCst) { return false; }
    let Ok(mut s) = SHARED.lock() else { return false };
    let action = action & 0xff;
    let bit = 1u32 << (id & 31);
    if action == 0 || action == 5 {
        let [x0, y0, x1, y1] = s.button;
        if s.open || (x >= x0 && x <= x1 && y >= y0 && y <= y1) { s.grabbed |= bit; } else { s.grabbed &= !bit; }
    }
    let grabbed = s.grabbed & bit != 0;
    if s.events.len() < 256 { s.events.push((action, id, x, y)); }
    grabbed
}

struct Render {
    context: Egl,
    gl: Arc<glow::Context>,
    painter: egui_glow::Painter,
    egui: egui::Context,
    pointer: Option<i32>,
}

thread_local! {
    static RENDER: RefCell<Option<Render>> = const { RefCell::new(None) };
    static UI: RefCell<Option<ui::Ui>> = const { RefCell::new(None) };
}

fn create(context: Egl) -> Option<Render> {
    let gl = Arc::new(unsafe {
        glow::Context::from_loader_function(|n| {
            let n = std::ffi::CString::new(n).unwrap();
            eglGetProcAddress(n.as_ptr())
        })
    });
    let painter = egui_glow::Painter::new(gl.clone(), "", None, false).ok()?;
    let egui = egui::Context::default();
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert("poppins".into(), egui::FontData::from_static(include_bytes!("../../assets/Poppins.ttf")));
    fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0, "poppins".into());
    egui.set_fonts(fonts);
    Some(Render { context, gl, painter, egui, pointer: None })
}

fn draw(r: &mut Render, ui: &mut ui::Ui, width: i32, height: i32) {
    let scale = height as f32 / 400.0;
    let mut input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(width as f32 / scale, 400.0))),
        time: Some(std::time::UNIX_EPOCH.elapsed().map_or(0.0, |d| d.as_secs_f64())),
        ..Default::default()
    };
    input.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(scale);
    let events = SHARED.lock().map(|mut s| std::mem::take(&mut s.events)).unwrap_or_default();
    for (action, id, x, y) in events {
        let pos = egui::pos2(x / scale, y / scale);
        let press = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        if action == 0 || action == 5 {
            ui.tap(pos);
            if r.pointer.is_none() {
                r.pointer = Some(id);
                input.events.extend([egui::Event::PointerMoved(pos), press(true)]);
            }
        } else if r.pointer == Some(id) {
            if action == 2 {
                input.events.push(egui::Event::PointerMoved(pos));
            } else if matches!(action, 1 | 3 | 6) {
                r.pointer = None;
                input.events.extend([press(false), egui::Event::PointerGone]);
            }
        }
    }
    let out = r.egui.run(input, |ctx| ui.show(ctx));
    let shapes = r.egui.tessellate(out.shapes, out.pixels_per_point);
    let size = [width as u32, height as u32];
    let painter = &mut r.painter;
    unsafe { gl::guard(&r.gl, || painter.paint_and_update_textures(size, out.pixels_per_point, &shapes, &out.textures_delta)) };
    if let Ok(mut s) = SHARED.lock() {
        let b = ui.button;
        s.button = [b.min.x * scale, b.min.y * scale, b.max.x * scale, b.max.y * scale];
        s.open = ui.open;
    }
}

unsafe extern "C" fn swap(display: Egl, surface: Egl) -> u32 {
    if ENABLED.load(SeqCst) {
        let (mut w, mut h) = (0, 0);
        eglQuerySurface(display, surface, 0x3057, &mut w);
        eglQuerySurface(display, surface, 0x3056, &mut h);
        let context = eglGetCurrentContext();
        if w > 0 && h > 0 && !context.is_null() {
            let _ = std::panic::catch_unwind(|| {
                RENDER.with_borrow_mut(|r| {
                    if r.as_ref().map_or(true, |r| r.context != context) { *r = create(context); }
                    if let Some(r) = r {
                        UI.with_borrow_mut(|u| draw(r, u.get_or_insert_with(ui::Ui::new), w, h));
                    }
                })
            });
        }
    }
    let original: Swap = std::mem::transmute(ORIGINAL.load(SeqCst));
    original(display, surface)
}

unsafe fn install() -> Option<()> {
    let sym = |lib: &std::ffi::CStr, name: &std::ffi::CStr| {
        let h = libc::dlopen(lib.as_ptr(), libc::RTLD_NOW);
        let p = if h.is_null() { h } else { libc::dlsym(h, name.as_ptr()) };
        (!p.is_null()).then_some(p)
    };
    let input: unsafe extern "C" fn() -> *const Input = std::mem::transmute(sym(c"libpreloader.so", c"GetPreloaderInput")?);
    let hook: unsafe extern "C" fn(*mut c_void, *mut c_void, *mut *mut c_void, c_int) -> c_int = std::mem::transmute(sym(c"libpreloader.so", c"pl_hook")?);
    let target = sym(c"libEGL.so", c"eglSwapBuffers")?;
    let mut original = std::ptr::null_mut();
    if hook(target, swap as Swap as *mut c_void, &mut original, 200) != 0 { return None; }
    ORIGINAL.store(original as usize, SeqCst);
    (input().as_ref()?.touch)(on_touch);
    Some(())
}

#[no_mangle]
pub extern "C" fn PLMod_Load(_vm: *mut c_void, _info: *const c_void) -> bool { true }

#[no_mangle]
pub extern "C" fn PLMod_Enable() -> bool {
    ENABLED.store(true, SeqCst);
    static DONE: AtomicBool = AtomicBool::new(false);
    DONE.load(SeqCst) || unsafe { install() }.map(|_| DONE.store(true, SeqCst)).is_some()
}

#[no_mangle]
pub extern "C" fn PLMod_Disable() -> bool { ENABLED.store(false, SeqCst); true }
