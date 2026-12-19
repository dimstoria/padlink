//! PadLink: the phone browser becomes a stream deck for this PC.

mod actions;
mod config;

use std::net::UdpSocket;
use std::path::PathBuf;

use enigo::{Enigo, Settings};
use qrcode::{QrCode, render::unicode::Dense1x2};
use serde::Deserialize;
use tiny_http::{Header, Method, Request, Response, Server};

const PAGE: &str = include_str!("../web/index.html");

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Press {
    Numpad { key: String },
    Button { index: usize, label: String },
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // config.json lives next to the program so that double-clicking it works.
    let path = match std::env::args().nth(1) {
        Some(p) => PathBuf::from(p),
        None => std::env::current_exe()?.with_file_name("config.json"),
    };
    let config = config::load_or_create(&path)?;

    let server = Server::http(("0.0.0.0", config.port))
        .map_err(|e| format!("port {} tidak bisa dipakai: {e}", config.port))?;
    let mut enigo = Enigo::new(&Settings::default())?;

    let url = format!("http://{}:{}/#t={}", lan_ip(), config.port, config.token);
    let qr = QrCode::new(&url)
        .map_err(|e| e.to_string())?
        .render::<Dense1x2>()
        .dark_color(Dense1x2::Light)
        .light_color(Dense1x2::Dark)
        .build();
    println!("{qr}\n");
    println!("Scan QR di atas dengan HP (Wi-Fi yang sama), atau buka:\n  {url}\n");
    println!("Atur tombol di: {}", path.display());
    println!("Tutup jendela ini untuk mematikan PadLink.");

    // One request at a time keeps key presses in the order they arrive.
    for request in server.incoming_requests() {
        handle(request, &path, &mut enigo);
    }
    Ok(())
}

fn handle(mut request: Request, path: &std::path::Path, enigo: &mut Enigo) {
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

    match (method, url.as_str()) {
        (Method::Get, "/api/buttons") => {
            // Only what the phone draws: the actions themselves stay on the PC.
            let tiles: Vec<_> = config
                .buttons
                .iter()
                .map(|b| {
                    serde_json::json!({
                        "label": b.label, "icon": b.icon, "color": b.color, "page": b.page,
                    })
                })
                .collect();
            let body = serde_json::to_string(&tiles).unwrap_or_default();
            reply(request, 200, "application/json", &body)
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
