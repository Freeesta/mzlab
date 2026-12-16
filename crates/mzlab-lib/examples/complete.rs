//! `cargo run --release -p mzlab-lib --example complete -- FILE.mzlib [SCRATCH]`
//! Adds the Flash index to a slim library in place (`mzlab_lib::build::complete_index`) and prints the time and the size. Exit 0 also when the file already had it.
use mzlab_lib::build::complete_index;
use mzlab_lib::io::{FileIo, Source};
use mzlab_lib::read::{Library, CACHE_BYTES};
use std::fs::File;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let path = &a[1];
    let scratch = a
        .get(2)
        .cloned()
        .unwrap_or_else(|| format!("{path}.scratch"));
    let t0 = std::time::Instant::now();
    let f = File::options().read(true).write(true).open(path).unwrap();
    let io = FileIo::new(f);
    let lib = Library::open(io.clone(), CACHE_BYTES).unwrap();
    // a stale scratch file of an earlier run goes first; the new one is created exclusively, so it can never be the library itself or a link to it
    assert_ne!(&scratch, path, "the scratch file must not be the library");
    let _ = std::fs::remove_file(&scratch);
    let sc = File::options()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&scratch)
        .unwrap();
    let c = complete_index(&lib, &mut io.clone(), FileIo::new(sc)).unwrap();
    let _ = std::fs::remove_file(&scratch);
    println!(
        "{}: {} spectra, {} -> {} bytes ({}), {:.2} s",
        path,
        lib.n_spectra(),
        io.len().min(c.bytes),
        c.bytes,
        if c.added {
            "index added"
        } else {
            "already complete"
        },
        t0.elapsed().as_secs_f64()
    );
}
