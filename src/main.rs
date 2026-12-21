#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! PadLink: the phone browser becomes a stream deck for this PC.

mod actions;
mod config;
mod icons;

use std::io::Read;
use std::net::UdpSocket;
use std::path::{Path, PathBuf};

use enigo::{Enigo, Settings};
use qrcode::{QrCode, render::svg};
use serde::Deserialize;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoopBuilder};
use tao::window::{Icon, WindowBuilder};
use tiny_http::{Header, Method, Request, Response, Server};
use wry::WebViewBuilder;

#[cfg(windows)]
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
#[cfg(windows)]
use tray_icon::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};

use crate::config::MAX_ICON_BYTES;

const PAGE: &str = include_str!("../web/index.html");
const ICON_RGBA: &[u8] = include_bytes!("../assets/icon32.rgba");
const ICON_SIZE: u32 = 32;
/// Largest config the editor may send. Keeps a stray upload from filling the disk.
const MAX_CONFIG_BYTES: u64 = 64 * 1024;

#[derive(Debug)]
enum UserEvent {
    ShowWindow,
    OpenConnect,
    Quit,
}

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Press {
    Numpad { key: String },
    Button { index: usize, label: String },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let no_window = args.iter().any(|a| a == "--no-window");
    args.retain(|a| a != "--no-window");

    let path = match args.first() {
        Some(p) => PathBuf::from(p),
        None => default_config_path()?,
    };
    let config = config::load_or_create(&path)?;
    let port = config.port;

    let server = Server::http(("0.0.0.0", port))
        .map_err(|e| format!("port {port} tidak bisa dipakai: {e}"))?;

    let lan_url = format!("http://{}:{}/#t={}", lan_ip(), port, config.token);
    let local_url = format!("http://127.0.0.1:{}/#t={}", port, config.token);
    if no_window {
        let qr = QrCode::new(&lan_url)
            .map_err(|e| e.to_string())?
            .render::<qrcode::render::unicode::Dense1x2>()
            .dark_color(qrcode::render::unicode::Dense1x2::Light)
            .light_color(qrcode::render::unicode::Dense1x2::Dark)
            .build();
        println!("{qr}\n");
        println!("Scan QR di atas dengan HP (Wi-Fi yang sama), atau buka:\n  {lan_url}\n");
        println!("Atur tombol di: {}", path.display());
    }

    // The keyboard is driven from its own thread. One request at a time keeps
    // key presses in the order they arrive.
    let serve_path = path.clone();
    std::thread::spawn(move || {
        let mut enigo = match Enigo::new(&Settings::default()) {
            Ok(e) => e,
            Err(e) => {
                eprintln!("Tidak bisa mengendalikan keyboard: {e}");
                std::process::exit(1);
            }
        };
        for request in server.incoming_requests() {
            handle(request, &serve_path, &mut enigo);
        }
    });

    if no_window {
        println!("Mode tanpa jendela. Tekan Ctrl+C untuk mematikan PadLink.");
        loop {
            std::thread::park();
        }
    }
    open_window(&local_url)
}

/// Opens the PadLink window with a native icon and Windows system tray.
/// Closing the window hides it to the tray so the phone stays connected.
fn open_window(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let window_icon = Icon::from_rgba(ICON_RGBA.to_vec(), ICON_SIZE, ICON_SIZE)?;
    let window = WindowBuilder::new()
        .with_title("PadLink")
        .with_inner_size(LogicalSize::new(1000.0, 620.0))
        .with_window_icon(Some(window_icon))
        .build(&event_loop)?;
    let webview = WebViewBuilder::new().with_url(url).build(&window)?;

    #[cfg(windows)]
    let _tray = {
        let show_item = MenuItem::new("Buka PadLink", true, None);
        let qr_item = MenuItem::new("Hubungkan HP (QR Code)", true, None);
        let quit_item = MenuItem::new("Keluar", true, None);
        let show_id = show_item.id().clone();
        let qr_id = qr_item.id().clone();
        let quit_id = quit_item.id().clone();

        let menu = Menu::new();
        menu.append(&show_item)?;
        menu.append(&qr_item)?;
        menu.append(&PredefinedMenuItem::separator())?;
        menu.append(&quit_item)?;

        let tray_icon = tray_icon::Icon::from_rgba(ICON_RGBA.to_vec(), ICON_SIZE, ICON_SIZE)?;
        let tray = TrayIconBuilder::new()
            .with_menu(Box::new(menu))
            .with_tooltip("PadLink — Stream Deck aktif")
            .with_icon(tray_icon)
            .build()?;

        let menu_proxy = event_loop.create_proxy();
        MenuEvent::set_event_handler(Some(std::sync::Arc::new(move |event: MenuEvent| {
            if event.id == show_id {
                let _ = menu_proxy.send_event(UserEvent::ShowWindow);
            } else if event.id == qr_id {
                let _ = menu_proxy.send_event(UserEvent::OpenConnect);
            } else if event.id == quit_id {
                let _ = menu_proxy.send_event(UserEvent::Quit);
            }
        })));

        let click_proxy = event_loop.create_proxy();
        TrayIconEvent::set_event_handler(Some(move |event: TrayIconEvent| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let _ = click_proxy.send_event(UserEvent::ShowWindow);
            }
        }));

        tray
    };

    let has_tray = cfg!(windows);
    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                if has_tray {
                    window.set_visible(false);
                } else {
                    *control_flow = ControlFlow::Exit;
                }
            }
            Event::UserEvent(UserEvent::ShowWindow) => {
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
            }
            Event::UserEvent(UserEvent::OpenConnect) => {
                window.set_visible(true);
                window.set_minimized(false);
                window.set_focus();
                let _ = webview.evaluate_script("window.openConnect?.();");
            }
            Event::UserEvent(UserEvent::Quit) => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}

fn handle(mut request: Request, path: &Path, enigo: &mut Enigo) {
    let url = request.url().to_string();
    let method = request.method().clone();

    if method == Method::Get && url == "/" {
        return reply(request, 200, "text/html; charset=utf-8", PAGE);
    }

    // Read the file every time, so edits apply without a restart.
    let config = match config::load(path) {
        Ok(c) => c,
        Err(e) => return fail(request, 500, &format!("config.json salah: {e}")),
    };
    // Checked before the body is read: strangers on the network get nothing.
    let authorized = request
        .headers()
        .iter()
        .any(|h| h.field.equiv("X-Token") && h.value.as_str() == config.token);
    if !authorized {
        return fail(request, 401, "Kode salah. Scan ulang QR di PC.");
    }

    let (route, query) = match url.split_once('?') {
        Some((r, q)) => (r.to_string(), q.to_string()),
        None => (url.clone(), String::new()),
    };
    let icon_dir = icons::dir_for(path);

    match (method, route.as_str()) {
        (Method::Get, "/api/buttons") => {
            // Only what the phone draws: the actions themselves stay on the PC.
            let tiles: Vec<_> = config
                .buttons
                .iter()
                .map(|b| {
                    let image = b
                        .icon
                        .as_deref()
                        .and_then(|i| i.strip_prefix(config::IMG_PREFIX))
                        .and_then(|name| icons::data_url(&icon_dir, name));
                    serde_json::json!({
                        "label": b.label, "icon": b.icon, "color": b.color,
                        "page": b.page, "toggle": b.toggle, "image": image,
                    })
                })
                .collect();
            let body = serde_json::to_string(&tiles).unwrap_or_default();
            reply(request, 200, "application/json", &body)
        }
        (Method::Get, "/api/connect") => {
            let lan_url = format!("http://{}:{}/#t={}", lan_ip(), config.port, config.token);
            let qr_svg = match QrCode::new(&lan_url) {
                Ok(code) => code
                    .render::<svg::Color>()
                    .min_dimensions(240, 240)
                    .dark_color(svg::Color("#111827"))
                    .light_color(svg::Color("#ffffff"))
                    .build(),
                Err(e) => return fail(request, 500, &format!("Gagal membuat QR: {e}")),
            };
            let body = serde_json::json!({
                "url": lan_url,
                "svg": qr_svg,
                "port": config.port,
            })
            .to_string();
            reply(request, 200, "application/json", &body)
        }
        (Method::Get, "/api/config") => {
            let body = serde_json::to_string(&config).unwrap_or_default();
            reply(request, 200, "application/json", &body)
        }
        (Method::Put, "/api/config") => save_config(request, path, &config),
        (Method::Post, "/api/icon") => {
            let ext = query
                .split('&')
                .find_map(|kv| kv.strip_prefix("ext="))
                .unwrap_or("")
                .to_string();
            save_icon(request, &icon_dir, &ext)
        }
        (Method::Post, "/api/press") => {
            let mut body = String::new();
            if request.body_length().is_none_or(|n| n > 1024)
                || request.as_reader().read_to_string(&mut body).is_err()
            {
                return fail(request, 400, "Permintaan tidak valid.");
            }
            let result = match serde_json::from_str::<Press>(&body) {
                Ok(Press::Numpad { key }) => actions::numpad(enigo, &key),
                Ok(Press::Button { index, label }) => match config.buttons.get(index) {
                    // The label must still match, or an edited file could run the wrong button.
                    Some(b) if b.label == label => actions::run(enigo, b),
                    _ => Err("Tombol berubah. Muat ulang halaman.".into()),
                },
                Err(_) => Err("Permintaan tidak valid.".into()),
            };
            match result {
                Ok(()) => reply(request, 200, "text/plain", "ok"),
                Err(e) => fail(request, 400, &e),
            }
        }
        _ => fail(request, 404, "Tidak ditemukan."),
    }
}

/// Replaces config.json with the config the editor sent, after checking it.
fn save_config(mut request: Request, path: &Path, current: &config::Config) {
    if request.body_length().is_none_or(|n| n as u64 > MAX_CONFIG_BYTES) {
        return fail(request, 400, "Config terlalu besar.");
    }
    let mut body = String::new();
    let read = request
        .as_reader()
        .take(MAX_CONFIG_BYTES + 1)
        .read_to_string(&mut body);
    if read.is_err() || body.len() as u64 > MAX_CONFIG_BYTES {
        return fail(request, 400, "Config terlalu besar atau rusak.");
    }
    let mut next: config::Config = match serde_json::from_str(&body) {
        Ok(c) => c,
        Err(e) => return fail(request, 400, &format!("Config tidak valid: {e}")),
    };
    // Port and token stay as they are: changing them here would cut off the phone.
    next.port = current.port;
    next.token = current.token.clone();
    match config::save(path, &next) {
        Ok(()) => reply(request, 200, "text/plain", "ok"),
        Err(e) => fail(request, 400, &e),
    }
}

/// Stores an uploaded picture and replies with its file name, which the editor puts in `icon`.
fn save_icon(mut request: Request, dir: &Path, ext: &str) {
    if request.body_length().is_none_or(|n| n as u64 > MAX_ICON_BYTES as u64) {
        return fail(request, 400, "Ukuran gambar maksimal 256 KB.");
    }
    let mut bytes = Vec::new();
    if request
        .as_reader()
        .take(MAX_ICON_BYTES as u64 + 1)
        .read_to_end(&mut bytes)
        .is_err()
    {
        return fail(request, 400, "Gambar tidak bisa dibaca.");
    }
    match icons::store(dir, ext, &bytes) {
        Ok(name) => reply(request, 200, "text/plain", &name),
        Err(e) => fail(request, 400, &e),
    }
}

fn fail(request: Request, status: u16, message: &str) {
    reply(request, status, "text/plain; charset=utf-8", message);
}

fn reply(request: Request, status: u16, kind: &str, body: &str) {
    let header = Header::from_bytes("Content-Type", kind).expect("static header");
    let response = Response::from_string(body)
        .with_status_code(status)
        .with_header(header);
    // A phone that disconnected is not an error worth stopping for.
    let _ = request.respond(response);
}

/// Returns `%APPDATA%\PadLink\config.json` on Windows (keeping Downloads/Desktop clean).
/// If a legacy `config.json` sits next to the exe and AppData has none yet, copy it over once.
fn default_config_path() -> Result<PathBuf, Box<dyn std::error::Error>> {
    let exe_dir = std::env::current_exe()?
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let legacy = exe_dir.join("config.json");

    let base_dir = if let Some(appdata) = std::env::var_os("APPDATA") {
        PathBuf::from(appdata).join("PadLink")
    } else if let Some(home) = std::env::var_os("HOME") {
        PathBuf::from(home).join(".config").join("padlink")
    } else {
        exe_dir.clone()
    };

    if base_dir != exe_dir {
        std::fs::create_dir_all(&base_dir)?;
        let target = base_dir.join("config.json");
        if !target.exists() && legacy.is_file() {
            let _ = std::fs::copy(&legacy, &target);
            let legacy_icons = exe_dir.join("icons");
            let target_icons = base_dir.join("icons");
            if legacy_icons.is_dir() && !target_icons.exists() {
                let _ = std::fs::create_dir_all(&target_icons);
                if let Ok(entries) = std::fs::read_dir(&legacy_icons) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_file() {
                            if let Some(name) = p.file_name() {
                                let _ = std::fs::copy(&p, target_icons.join(name));
                            }
                        }
                    }
                }
            }
        }
        Ok(target)
    } else {
        Ok(legacy)
    }
}

/// Address of the network card used for outside traffic. No packet is sent.
fn lan_ip() -> String {
    UdpSocket::bind("0.0.0.0:0")
        .and_then(|s| {
            s.connect("8.8.8.8:80")?;
            s.local_addr()
        })
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "127.0.0.1".into())
}
