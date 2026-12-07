//! Tests of `update_trial.rs`: the previous folder is kept after an update, a confirmed trial ends, two starts without a confirmation
//! put the previous version back (a folder or the embedded copy), a manual return, and the notice that is read only once.
use super::*;

const A: &[u8] = b"a-old";
const B: &[u8] = b"b-new";
const C: &[u8] = b"c-newer";

/// Applies an update from `from` (`None` = the embedded copy is shown) to version `to`, whose `static/a.js` is `body`.
fn update(data: &Path, from: &Manifest, to: &str, body: &[u8]) -> Manifest {
    let remote = manifest(
        to,
        "0.1.0",
        &[("index.html", INDEX.as_bytes()), ("static/a.js", body)],
    );
    let src = mem(&[("index.html", INDEX.as_bytes()), ("static/a.js", body)]);
    apply(data, from, &remote, "0.1.0", &src, |_| {}).unwrap();
    remote
}

fn shown(data: &Path) -> Option<Vec<u8>> {
    fs::read(data.join("web/static/a.js")).ok()
}

fn embedded() -> Manifest {
    manifest(
        "e",
        "0.1.0",
        &[("index.html", INDEX.as_bytes()), ("static/a.js", A)],
    )
}

#[test]
fn update_keeps_the_previous_folder_and_opens_a_trial() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path();
    let b = update(data, &embedded(), "b", B);
    // first update: the embedded copy was shown, there is no folder to keep
    assert_eq!(
        trial::previous(data),
        Some(trial::Prev {
            version: "e".into(),
            embedded: true
        })
    );
    trial::confirm(data);
    update(data, &b, "c", C);
    assert_eq!(shown(data).unwrap(), C);
    assert_eq!(fs::read(data.join("web.prev/static/a.js")).unwrap(), B);
    assert!(validate_web(&data.join("web.prev")));
    assert_eq!(
        trial::pending(data),
        Some(trial::Trial {
            version: "c".into(),
            starts: 0
        })
    );
    assert!(!data.join("web.old").exists());
}

#[test]
fn a_confirmed_trial_stays() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path();
    let b = update(data, &embedded(), "b", B);
    trial::confirm(data);
    update(data, &b, "c", C);
    recover(data, "0.1.0");
    trial::confirm(data);
    for _ in 0..4 {
        recover(data, "0.1.0");
    }
    assert_eq!(shown(data).unwrap(), C);
    assert!(trial::pending(data).is_none());
    // the manual return stays possible
    assert_eq!(trial::previous(data).unwrap().version, "b");
}

#[test]
fn two_starts_without_the_engine_go_back_to_the_previous_folder() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path();
    let b = update(data, &embedded(), "b", B);
    trial::confirm(data);
    update(data, &b, "c", C);
    recover(data, "0.1.0");
    recover(data, "0.1.0");
    assert_eq!(shown(data).unwrap(), C, "two starts are still the trial");
    recover(data, "0.1.0");
    assert_eq!(shown(data).unwrap(), B);
    assert!(validate_web(&data.join("web")));
    assert!(trial::pending(data).is_none() && trial::previous(data).is_none());
    assert_eq!(
        trial::take_rolled(data),
        Some(trial::Rolled {
            from: "c".into(),
            to: "b".into(),
            reason: "starts".into()
        })
    );
    assert_eq!(trial::take_rolled(data), None, "the notice is given once");
    // the local manifest is the restored one: the next check offers "c" again (the page decides whether to show it)
    assert_eq!(local_manifest(data, b"{}").unwrap(), b);
}

#[test]
fn failing_first_update_goes_back_to_the_embedded_copy() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path();
    update(data, &embedded(), "b", B);
    let r = trial::roll_back(data, "failed").unwrap();
    assert_eq!((r.from.as_str(), r.to.as_str()), ("b", "e"));
    recover(data, "0.1.0");
    assert!(
        shown(data).is_none(),
        "no folder: the embedded copy answers"
    );
    assert!(
        trial::roll_back(data, "manual").is_none(),
        "nothing further back"
    );
}

#[test]
fn manual_return_and_a_new_update_after_it() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path();
    let b = update(data, &embedded(), "b", B);
    trial::confirm(data);
    let c = update(data, &b, "c", C);
    trial::confirm(data);
    assert_eq!(trial::roll_back(data, "manual").unwrap().reason, "manual");
    recover(data, "0.1.0");
    assert_eq!(shown(data).unwrap(), B);
    // updating again works from the restored folder
    update(data, &b, "c", C);
    assert_eq!(shown(data).unwrap(), C);
    assert_eq!(local_manifest(data, b"{}").unwrap(), c);
    assert_eq!(trial::previous(data).unwrap().version, "b");
}

#[test]
fn a_trial_without_its_folder_ends() {
    let tmp = tempfile::tempdir().unwrap();
    let data = tmp.path();
    update(data, &embedded(), "b", B);
    fs::remove_dir_all(data.join("web")).unwrap();
    recover(data, "0.1.0");
    assert!(trial::pending(data).is_none());
    assert!(trial::take_rolled(data).is_none());
}
