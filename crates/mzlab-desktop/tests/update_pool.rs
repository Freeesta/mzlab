//! The HTTPS source reuses connections: hundreds of small files must not each open a new one.

use mzlab_desktop::update::{Http, Source};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Local keep-alive server; each accepted connection costs `connect_ms` (stands in for the TCP+TLS handshake).
fn serve(connect_ms: u64, accepted: Arc<AtomicUsize>) -> String {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://{}/", l.local_addr().unwrap());
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            accepted.fetch_add(1, Ordering::SeqCst);
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(connect_ms));
                let mut r = BufReader::new(s.try_clone().unwrap());
                let mut w = s;
                let mut line = String::new();
                while r.read_line(&mut line).map(|n| n > 0).unwrap_or(false) {
                    if line == "\r\n" {
                        let body = b"hello";
                        let mut out =
                            format!("HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n", body.len())
                                .into_bytes();
                        out.extend_from_slice(body); // one write: no Nagle/delayed-ACK stall
                        if w.write_all(&out).is_err() {
                            break;
                        }
                    }
                    line.clear();
                }
            });
        }
    });
    base
}

/// `n` files over 8 threads like `download_all`; returns (connections opened, seconds).
fn run(n: usize) -> (usize, f64) {
    let accepted = Arc::new(AtomicUsize::new(0));
    let http = Arc::new(Http::with_base(&serve(60, accepted.clone())));
    let next = Arc::new(AtomicUsize::new(0));
    let t = Instant::now();
    let hs: Vec<_> = (0..12)
        .map(|_| {
            let (h, next) = (http.clone(), next.clone());
            std::thread::spawn(move || {
                while next.fetch_add(1, Ordering::SeqCst) < n {
                    assert_eq!(h.get("static/a.js").unwrap(), b"hello");
                }
            })
        })
        .collect();
    hs.into_iter().for_each(|h| h.join().unwrap());
    (accepted.load(Ordering::SeqCst), t.elapsed().as_secs_f64())
}

#[test]
fn parallel_downloads_reuse_connections() {
    let (conns, secs) = run(400);
    eprintln!("400 files: {conns} connections, {secs:.2} s");
    assert!(conns <= 14, "{conns} connections for 400 files: not reused");
}
