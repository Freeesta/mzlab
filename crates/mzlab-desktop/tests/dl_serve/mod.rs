//! The local HTTP server of the download tests: it answers each path with a body, a status or a dropped connection.

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use mzlab_desktop::download::Package;

pub enum Reply {
    Body(Vec<u8>),
    Drop,
    Status(u16),
}

pub type Behave = Box<dyn Fn(&str, usize) -> Reply + Send + Sync>;

pub struct Server {
    pub port: u16,
    pub hits: Arc<Mutex<HashMap<String, usize>>>,
}

pub fn serve(behave: Behave) -> Server {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = l.local_addr().unwrap().port();
    let hits: Arc<Mutex<HashMap<String, usize>>> = Arc::default();
    let h2 = hits.clone();
    std::thread::spawn(move || {
        for mut c in l.incoming().flatten() {
            let mut buf = [0u8; 4096];
            let n = c.read(&mut buf).unwrap_or(0);
            let req = String::from_utf8_lossy(&buf[..n]).to_string();
            let path = req.split(' ').nth(1).unwrap_or("/").to_string();
            let hit = {
                let mut m = h2.lock().unwrap();
                let e = m.entry(path.clone()).or_insert(0);
                *e += 1;
                *e
            };
            match behave(&path, hit) {
                Reply::Body(b) => {
                    let _ = c.write_all(
                        format!(
                            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                            b.len()
                        )
                        .as_bytes(),
                    );
                    let _ = c.write_all(&b);
                }
                Reply::Status(s) => {
                    let _ = c.write_all(
                        format!("HTTP/1.1 {s} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                            .as_bytes(),
                    );
                }
                Reply::Drop => {}
            }
        }
    });
    Server { port, hits }
}

pub fn no_cancel() -> AtomicBool {
    AtomicBool::new(false)
}

pub fn pieces_of(pkg: &Package, bodies: Vec<Vec<u8>>) -> Behave {
    let map: HashMap<String, Vec<u8>> = pkg
        .pieces
        .iter()
        .zip(bodies)
        .map(|(p, b)| (format!("/static/librerie/{}", p.file), b))
        .collect();
    Box::new(move |path, _| {
        map.get(path)
            .cloned()
            .map_or(Reply::Status(404), Reply::Body)
    })
}
