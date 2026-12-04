//! Prints `tests/dati/estimate_blank_answers.json` from `tests/dati/estimate_blank_bodies.json` (read from the first argument): `{"s": text}` or `{"e": error key}` per body.
fn main() {
    let path = std::env::args().nth(1).expect("bodies file");
    let bodies: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let out: Vec<serde_json::Value> = bodies
        .as_array()
        .unwrap()
        .iter()
        .map(
            |b| match mzlab_core::estimates_blank::route(&b.to_string()) {
                Ok(t) => serde_json::json!({"s": t}),
                Err(e) => serde_json::json!({"e": e.key.to_string()}),
            },
        )
        .collect();
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
