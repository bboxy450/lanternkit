// Lanternkit — https://github.com/bboxy450/lanternkit
// Origin and credit policy: ATTRIBUTION.md. Reusing this? Keep this notice and credit it as
// "Copied from", "Adapted from" or "Inspired by" Lanternkit.

//! Lanternkit plays wasm cartridges (bboxy450-wasm) on macOS and iOS.
//!
//!   lanternkit run <cart.wasm | cartridge crate>     a window; edit and save to swap the code in
//!   lanternkit shot <cart.wasm | crate> <out.png> [frames] [WxH]   render headless, for tests; LANTERN_PRESS="frame:key,..." presses keys, LANTERN_AT="x,y" holds the pointer still
//!
//! Given a crate folder, it builds it for wasm32 and rebuilds it whenever a source file changes,
//! off the frame loop; the new code takes over the running world when the world's layout allows.
//! Hold Backspace to rewind time. A game pad plays too (macOS): see `Input::pad` for what it does.

use bboxy450_wasm::{key, Cart, Draw, Input, Limits, Pad, Rewind, Swap};
use bboxy450_wasm::render::{text_width, Renderer};
use std::{
    path::{Path, PathBuf},
    sync::{mpsc, Arc},
    time::{Instant, SystemTime},
};

/// Where a cartridge comes from: a .wasm file, or a crate folder we build.
#[derive(Clone)]
enum Source { File(PathBuf), Crate(PathBuf) }

impl Source {
    fn from(p: &Path) -> Source { if p.is_dir() { Source::Crate(p.to_path_buf()) } else { Source::File(p.to_path_buf()) } }
    /// The newest change among the files that make it.
    fn stamp(&self) -> SystemTime {
        let newest = |p: &Path| std::fs::metadata(p).and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
        match self {
            Source::File(f) => newest(f),
            Source::Crate(d) => {
                let mut t = newest(&d.join("Cargo.toml"));
                let mut stack = vec![d.join("src")];
                while let Some(dir) = stack.pop() {
                    for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                        let p = e.path();
                        if p.is_dir() { stack.push(p) } else { t = t.max(newest(&p)) }
                    }
                }
                t
            }
        }
    }
    /// The cartridge's bytes, building it first if it is a crate.
    fn bytes(&self) -> Result<Vec<u8>, String> {
        match self {
            Source::File(f) => std::fs::read(f).map_err(|e| format!("{}: {e}", f.display())),
            Source::Crate(d) => {
                let out = std::process::Command::new("cargo")
                    .args(["build", "--release", "--target", "wasm32-unknown-unknown", "--manifest-path"])
                    .arg(d.join("Cargo.toml"))
                    .output()
                    .map_err(|e| format!("cargo: {e}"))?;
                if !out.status.success() {
                    let err = String::from_utf8_lossy(&out.stderr);
                    let first: Vec<&str> = err.lines().filter(|l| l.starts_with("error") || l.trim_start().starts_with("-->")).take(6).collect();
                    return Err(if first.is_empty() { err.into_owned() } else { first.join("\n") });
                }
                let toml = std::fs::read_to_string(d.join("Cargo.toml")).unwrap_or_default();
                let name = toml.lines().find_map(|l| l.trim().strip_prefix("name").map(|r| r.trim_start_matches([' ', '=']).trim().trim_matches('"').replace('-', "_"))).ok_or("no package name")?;
                let wasm = d.join("target/wasm32-unknown-unknown/release").join(format!("{name}.wasm"));
                std::fs::read(&wasm).map_err(|e| format!("{}: {e}", wasm.display()))
            }
        }
    }
}

/// A cartridge being played: the code, the world's past, and what the engine says on screen.
struct Play {
    source: Source,
    cart: Option<Cart>,
    rewind: Rewind,
    stamp: SystemTime,
    checked: Instant,
    building: Option<mpsc::Receiver<Result<Vec<u8>, String>>>,
    note: Option<(String, Instant, bool)>, // text, since, is an error
    /// What the last frame drew, the engine's own notes on top.
    draws: Vec<Draw>,
}

impl Play {
    fn new(source: Source) -> Play {
        let mut p = Play { stamp: source.stamp(), source, cart: None, rewind: Rewind::new(60 * 30), checked: Instant::now(), building: None, note: None, draws: vec![] };
        match p.source.bytes().and_then(|b| p.load(&b)) {
            Ok(()) => {}
            Err(e) => p.say(&e, true),
        }
        p
    }
    fn say(&mut self, s: &str, err: bool) { if err { eprintln!("lanternkit: {s}"); } self.note = Some((s.to_string(), Instant::now(), err)); }

    fn load(&mut self, wasm: &[u8]) -> Result<(), String> {
        let meta = bboxy450_wasm::meta(wasm);
        if let Some(cart) = &mut self.cart {
            let how = cart.swap(wasm).map_err(|e| e.to_string())?;
            if how == Swap::Fresh { self.rewind = Rewind::new(60 * 30); }
            self.say(if how == Swap::Kept { "new code: the world goes on" } else { "new code: the world changed shape, so it starts over" }, false);
        } else {
            // LANTERN_BOOT="3 ember vale": a message on the cart's `boot` port, to start a set game (for pictures)
            let mut cart = Cart::new(wasm, &["boot"], Limits::default()).map_err(|e| e.to_string())?;
            if let (Ok(m), Some(p)) = (std::env::var("LANTERN_BOOT"), cart.port("boot")) { p.inbox.push_back(m.into_bytes()); }
            cart.init().map_err(|e| e.to_string())?;
            self.cart = Some(cart);
            if let Some(t) = meta.title { self.say(&t, false); }
        }
        Ok(())
    }

    /// Notice a changed source and rebuild it on another thread; take a finished build.
    fn watch(&mut self) {
        if let Some(rx) = &self.building {
            match rx.try_recv() {
                Ok(r) => { self.building = None; if let Err(e) = r.and_then(|b| self.load(&b)) { self.say(&e, true); } }
                Err(mpsc::TryRecvError::Empty) => {}
                Err(mpsc::TryRecvError::Disconnected) => self.building = None,
            }
        }
        if self.building.is_none() && self.checked.elapsed().as_millis() > 300 {
            self.checked = Instant::now();
            let now = self.source.stamp();
            if now != self.stamp {
                self.stamp = now;
                let (tx, rx) = mpsc::channel();
                let src = self.source.clone();
                std::thread::spawn(move || { let _ = tx.send(src.bytes()); });
                self.building = Some(rx);
                self.say("building...", false);
            }
        }
    }

    /// One frame of play: what to draw, in points.
    fn frame(&mut self, dt: f32, input: &Input) {
        self.watch();
        let rewinding = input.keys.contains(&key::BACKSPACE);
        let mut draws: Vec<Draw> = vec![];
        if let Some(cart) = &mut self.cart {
            if rewinding {
                for _ in 0..2 { if let Some(w) = self.rewind.back() { cart.set_state(&w); } }
            }
            let mut failed = None;
            match cart.frame(if rewinding { 0. } else { dt }, input) {
                Ok(d) => draws = d.to_vec(),
                Err(e) => failed = Some(e.to_string()),
            }
            if !rewinding { if let Some(w) = cart.state() { self.rewind.push(w); } }
            for l in cart.take_log() { println!("{l}"); }
            if let Some(e) = failed { self.say(&e, true); }
        }
        // What the engine has to say, along the bottom: errors stay, the rest fade after 3 seconds.
        let line = if rewinding { Some(("<< rewinding".to_string(), false)) } else { self.note.as_ref().filter(|(_, t, err)| *err || t.elapsed().as_secs_f32() < 3.).map(|(n, _, e)| (n.clone(), *e)) };
        if let Some((text, err)) = line {
            let px = 2.;
            let h = (text.lines().count().max(1) as f32 * 9. + 4.) * px;
            let top = input.h - h;
            draws.push(Draw::Rect { x: 0., y: top, w: (text_width(&text, px) + 8. * px).min(input.w), h, rgb: if err { 0x7a0000 } else { 0 }, alpha: if err { 0.85 } else { 0.6 } });
            draws.push(Draw::Text { x: 4. * px, y: top + 2. * px, text, size: px, rgb: if err { 0xffb3a8 } else { 0xf9edca }, alpha: 1. });
        }
        self.draws = draws;
    }
}

// --- the window -------------------------------------------------------------------------------------------
use winit::{
    application::ApplicationHandler,
    event::{ElementState, MouseButton, Touch, TouchPhase, WindowEvent},
    event_loop::{ActiveEventLoop, EventLoop},
    keyboard::{Key, NamedKey},
    window::{Window, WindowId},
};

struct Live { window: Arc<Window>, surface: wgpu::Surface<'static>, config: wgpu::SurfaceConfiguration, gpu: Renderer }
struct App { play: Play, live: Option<Live>, input: Input, last: Instant, start: Instant, pads: Pads, pad_was: Pad, pad_pointer: bool }

/// The game pads (gilrs): the first one connected, read into the W3C standard layout `Input::pad` folds in.
#[cfg(target_os = "macos")]
struct Pads(Option<gilrs::Gilrs>);
#[cfg(target_os = "macos")]
impl Pads {
    fn new() -> Pads { Pads(gilrs::Gilrs::new().ok()) }
    fn read(&mut self) -> Pad {
        use gilrs::{Axis::*, Button::*};
        let Some(g) = &mut self.0 else { return Pad::default() };
        while g.next_event().is_some() {}
        let Some((_, p)) = g.gamepads().find(|(_, p)| p.is_connected()) else { return Pad::default() };
        let order = [South, East, West, North, LeftTrigger, RightTrigger, LeftTrigger2, RightTrigger2, Select, Start, LeftThumb, RightThumb, DPadUp, DPadDown, DPadLeft, DPadRight, Mode];
        let buttons = order.iter().enumerate().fold(0, |b, (n, &k)| b | (p.is_pressed(k) as u32) << n);
        Pad { buttons, axes: [p.value(LeftStickX), -p.value(LeftStickY), p.value(RightStickX), -p.value(RightStickY)] } // gilrs has y up
    }
}
#[cfg(not(target_os = "macos"))]
struct Pads;
#[cfg(not(target_os = "macos"))]
impl Pads { fn new() -> Pads { Pads } fn read(&mut self) -> Pad { Pad::default() } }

/// Where the pad's pointer is, while it is the pad that moves it: a small cross.
fn mark(draws: &mut Vec<Draw>, x: f32, y: f32) {
    for (o, rgb) in [(1., 0x0a0806), (0., 0xfff4d6)] {
        draws.push(Draw::Rect { x: x - 9. - o, y: y - 2. - o, w: 18. + 2. * o, h: 4. + 2. * o, rgb, alpha: 0.9 });
        draws.push(Draw::Rect { x: x - 2. - o, y: y - 9. - o, w: 4. + 2. * o, h: 18. + 2. * o, rgb, alpha: 0.9 });
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, el: &ActiveEventLoop) {
        if self.live.is_some() { return; }
        let attrs = Window::default_attributes().with_title("Lanternkit");
        #[cfg(not(target_os = "ios"))] // on a phone the window is the screen
        let attrs = attrs.with_inner_size(winit::dpi::LogicalSize::new(1100., 720.));
        let window = Arc::new(el.create_window(attrs).expect("window"));
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends: wgpu::Backends::METAL, ..wgpu::InstanceDescriptor::new_without_display_handle() });
        let surface = instance.create_surface(window.clone()).expect("surface");
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions { compatible_surface: Some(&surface), ..Default::default() })).expect("adapter");
        let caps = surface.get_capabilities(&adapter);
        let format = *caps.formats.iter().find(|f| f.is_srgb()).unwrap_or(&caps.formats[0]);
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor { required_limits: adapter.limits(), ..Default::default() })).expect("device");
        let size = window.inner_size();
        let config = wgpu::SurfaceConfiguration { usage: wgpu::TextureUsages::RENDER_ATTACHMENT, format, width: size.width.max(1), height: size.height.max(1), present_mode: wgpu::PresentMode::AutoVsync, desired_maximum_frame_latency: 2, alpha_mode: caps.alpha_modes[0], view_formats: vec![], color_space: wgpu::SurfaceColorSpace::Srgb };
        surface.configure(&device, &config);
        self.live = Some(Live { window, surface, config, gpu: Renderer::new(device, queue, format) });
    }

    fn window_event(&mut self, el: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(live) = &mut self.live else { return };
        let scale = live.window.scale_factor() as f32;
        match event {
            WindowEvent::CloseRequested => el.exit(),
            WindowEvent::Resized(s) => { live.config.width = s.width.max(1); live.config.height = s.height.max(1); live.surface.configure(&live.gpu.device, &live.config); }
            WindowEvent::CursorMoved { position, .. } => { self.pad_pointer = false; self.input.x = position.x as f32 / scale; self.input.y = position.y as f32 / scale; }
            WindowEvent::MouseInput { state, button: MouseButton::Left, .. } => { let down = state == ElementState::Pressed; if down && !self.input.down { self.input.tap = true; } self.input.down = down; }
            WindowEvent::Touch(Touch { phase, location, .. }) => {
                self.input.x = location.x as f32 / scale; self.input.y = location.y as f32 / scale;
                let down = matches!(phase, TouchPhase::Started | TouchPhase::Moved);
                if down && !self.input.down { self.input.tap = true; }
                self.input.down = down;
            }
            WindowEvent::KeyboardInput { event, .. } => {
                let code = match &event.logical_key {
                    Key::Character(c) => c.chars().next().map(|c| c.to_ascii_lowercase() as u32),
                    Key::Named(n) => match n {
                        NamedKey::ArrowLeft => Some(key::LEFT), NamedKey::ArrowRight => Some(key::RIGHT), NamedKey::ArrowUp => Some(key::UP), NamedKey::ArrowDown => Some(key::DOWN),
                        NamedKey::Space => Some(key::SPACE), NamedKey::Enter => Some(key::ENTER), NamedKey::Escape => Some(key::ESCAPE), NamedKey::Shift => Some(key::SHIFT),
                        NamedKey::Backspace => Some(key::BACKSPACE), NamedKey::Tab => Some(key::TAB), _ => None,
                    },
                    _ => None,
                };
                if let Some(c) = code { if event.state == ElementState::Pressed { self.input.keys.insert(c); } else { self.input.keys.remove(&c); } }
            }
            WindowEvent::RedrawRequested => {
                let size = live.window.inner_size();
                // A turned phone does not always say so: match the surface to the window every frame.
                if size.width.max(1) != live.config.width || size.height.max(1) != live.config.height {
                    live.config.width = size.width.max(1);
                    live.config.height = size.height.max(1);
                    live.surface.configure(&live.gpu.device, &live.config);
                }
                self.input.w = size.width as f32 / scale;
                self.input.h = size.height as f32 / scale;
                self.input.t = self.start.elapsed().as_secs_f64();
                let dt = self.last.elapsed().as_secs_f32().min(0.1);
                self.last = Instant::now();
                let pad = self.pads.read();
                let mut now = self.input.clone();
                if now.pad(pad, self.pad_was, dt) { self.pad_pointer = true; }
                (self.pad_was, self.input.x, self.input.y) = (pad, now.x, now.y);
                self.play.frame(dt, &now);
                if self.pad_pointer { mark(&mut self.play.draws, now.x, now.y); }
                self.input.tap = false;
                let frame = match live.surface.get_current_texture() {
                    wgpu::CurrentSurfaceTexture::Success(f) | wgpu::CurrentSurfaceTexture::Suboptimal(f) => f,
                    wgpu::CurrentSurfaceTexture::Lost | wgpu::CurrentSurfaceTexture::Outdated => { live.surface.configure(&live.gpu.device, &live.config); return; }
                    _ => return,
                };
                let view = frame.texture.create_view(&Default::default());
                live.gpu.draw(&view, live.config.width, live.config.height, &self.play.draws, scale);
                live.gpu.queue.present(frame);
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _: &ActiveEventLoop) { if let Some(l) = &self.live { l.window.request_redraw(); } }
}

/// The cartridge to play when none is named: `LANTERN_CART`, or `cart.wasm` beside the app (iOS).
fn default_cart() -> PathBuf {
    std::env::var_os("LANTERN_CART").map(PathBuf::from).unwrap_or_else(|| std::env::current_exe().ok().and_then(|e| e.parent().map(|d| d.join("cart.wasm"))).unwrap_or_else(|| "cart.wasm".into()))
}

fn shot(src: &Path, out: &Path, frames: usize, w: u32, h: u32) -> Result<(), String> {
    let mut play = Play::new(Source::from(src));
    if let Some((e, _, true)) = &play.note { return Err(e.clone()); }
    let mut gpu = Renderer::headless()?;
    let mut input = Input { w: w as f32, h: h as f32, ..Default::default() };
    // LANTERN_PRESS="1700:i,1760:13": hold a key (a character, or a code) for one frame, to shoot a window
    let press: Vec<(usize, u32)> = std::env::var("LANTERN_PRESS").unwrap_or_default().split(',').filter_map(|p| {
        let (f, k) = p.split_once(':')?;
        Some((f.parse().ok()?, k.parse().unwrap_or_else(|_| k.chars().next().map_or(0, |c| c as u32))))
    }).collect();
    if let Some((x, y)) = std::env::var("LANTERN_AT").ok().and_then(|a| { let (x, y) = a.split_once(',')?; Some((x.parse().ok()?, y.parse().ok()?)) }) { input.x = x; input.y = y; }
    for i in 0..frames {
        input.t = i as f64 / 60.;
        input.keys = press.iter().filter(|p| p.0 == i).map(|p| p.1).collect();
        // a picture of the cart, not of the host: its passing notes (the title, new code) fade by wall clock, so drop them
        if !matches!(play.note, Some((_, _, true))) { play.note = None; }
        play.frame(1. / 60., &input);
    }
    if let Some((e, _, true)) = &play.note { return Err(e.clone()); }
    let rgba = gpu.snapshot(w, h, &play.draws, 1.)?;
    let file = std::fs::File::create(out).map_err(|e| e.to_string())?;
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w, h);
    enc.set_color(png::ColorType::Rgba);
    enc.set_depth(png::BitDepth::Eight);
    enc.write_header().and_then(|mut wr| wr.write_image_data(&rgba)).map_err(|e| e.to_string())?;
    let boxes = play.draws.iter().filter(|d| matches!(d, Draw::Box { .. })).count();
    println!("{boxes} boxes, {} draws, after {frames} frames -> {}", play.draws.len(), out.display());
    Ok(())
}

#[cfg(target_os = "ios")]
unsafe extern "C" { fn lanternkit_scene_link(); }

fn main() {
    #[cfg(target_os = "ios")]
    unsafe { lanternkit_scene_link() };
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("shot") => {
            let (Some(src), Some(out)) = (args.get(2), args.get(3)) else { eprintln!("usage: lanternkit shot <cart.wasm | crate> <out.png> [frames] [WxH]"); std::process::exit(2) };
            let frames = args.get(4).and_then(|f| f.parse().ok()).unwrap_or(120);
            let (w, h) = args.get(5).and_then(|s| s.split_once('x')).and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?))).unwrap_or((960, 600));
            if let Err(e) = shot(Path::new(src), Path::new(out), frames, w, h) { eprintln!("lanternkit: {e}"); std::process::exit(1); }
        }
        cmd => {
            let src = if cmd == Some("run") { args.get(2).map(PathBuf::from).unwrap_or_else(default_cart) } else { default_cart() };
            let el = EventLoop::new().expect("event loop");
            let now = Instant::now();
            let mut app = App { play: Play::new(Source::from(&src)), live: None, input: Input::default(), last: now, start: now, pads: Pads::new(), pad_was: Pad::default(), pad_pointer: false };
            el.run_app(&mut app).expect("run");
        }
    }
}
