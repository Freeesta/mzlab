//! Writes the synthetic `.raw` set (`mzlab_rawsynth::set`) into a folder, with `set.json` (name, what it shows, MS levels of the first run, SHA-256
//! left to the caller). For the comparison with msconvert on the owner's Mac: `tools/rawsynth_msconvert.py` runs it.
//! `cargo run -p mzlab-rawsynth --example write_set -- FOLDER`

fn main() {
    let dir = std::env::args().nth(1).expect("usage: write_set FOLDER");
    let dir = std::path::Path::new(&dir);
    std::fs::create_dir_all(dir).expect("create the folder");
    let mut rows = Vec::new();
    for f in mzlab_rawsynth::set::files() {
        std::fs::write(dir.join(f.name), &f.bytes).expect("write a file");
        let levels: Vec<String> = f.levels.iter().map(u8::to_string).collect();
        rows.push(format!(
            "  {{\"name\": \"{}\", \"what\": \"{}\", \"bytes\": {}, \"levels\": [{}]}}",
            f.name,
            f.what,
            f.bytes.len(),
            levels.join(", ")
        ));
        println!("{}\t{}", f.name, f.what);
    }
    let json = format!("[\n{}\n]\n", rows.join(",\n"));
    std::fs::write(dir.join("set.json"), json).expect("write set.json");
}
