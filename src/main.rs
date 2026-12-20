//! PadLink: the phone browser becomes a stream deck for this PC.

mod actions;
mod config;
mod icons;

use std::io::Read;
use std::net::UdpSocket;
use std::path::{Path, PathBuf};

use enigo::{Enigo, Settings};
use qrcode::{QrCode, render::unicode::Dense1x2};
use serde::Deserialize;
use tao::dpi::LogicalSize;
use tao::event::{Event, WindowEvent};
use tao::event_loop::{ControlFlow, EventLoop};
use tao::window::WindowBuilder;
use tiny_http::{Header, Method, Request, Response, Server};
use wry::WebViewBuilder;

use crate::config::MAX_ICON_BYTES;

const PAGE: &str = include_str!("../web/index.html");
/// Largest config the editor may send. Keeps a stray upload from filling the disk.
const MAX_CONFIG_BYTES: u64 = 64 * 1024;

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

    // config.json lives next to the program so that double-clicking it works.
    let path = match args.first() {
        Some(p) => PathBuf::from(p),
        None => std::env::current_exe()?.with_file_name("config.json"),
    };
    let config = config::load_or_create(&path)?;
    let port = config.port;

    let server = Server::http(("0.0.0.0", port))
        .map_err(|e| format!("port {port} tidak bisa dipakai: {e}"))?;

    let lan_url = format!("http://{}:{}/#t={}", lan_ip(), port, config.token);
    let local_url = format!("http://127.0.0.1:{}/#t={}", port, config.token);
    let qr = QrCode::new(&lan_url)
        .map_err(|e| e.to_string())?
        .render::<Dense1x2>()
        .dark_color(Dense1x2::Light)
        .light_color(Dense1x2::Dark)
        .build();
    println!("{qr}\n");
    println!("Scan QR di atas dengan HP (Wi-Fi yang sama), atau buka:\n  {lan_url}\n");
    println!("Atur tombol di: {}", path.display());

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

/// Opens the PadLink window, which shows the same editor as the phone.
/// Closing the window stops PadLink.
fn open_window(url: &str) -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new();
    let window = WindowBuilder::new()
        .with_title("PadLink")
        .with_inner_size(LogicalSize::new(1000.0, 720.0))
        .build(&event_loop)?;
    let _webview = WebViewBuilder::new().with_url(url).build(&window)?;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        if let Event::WindowEvent { event: WindowEvent::CloseRequested, .. } = event {
            *control_flow = ControlFlow::Exit;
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
