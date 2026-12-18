use super::*;

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("mzlab-portable-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn marker_turns_it_on() {
    let h = tmp("marker");
    assert_eq!(data_root(&h, None), None);
    std::fs::write(h.join(MARKER), "").unwrap();
    assert_eq!(data_root(&h, None), Some(h.join(DATA)));
}

#[test]
fn env_flag_wins_over_the_marker() {
    let h = tmp("flag");
    assert_eq!(data_root(&h, Some("1")), Some(h.join(DATA)));
    std::fs::write(h.join(MARKER), "").unwrap();
    assert_eq!(data_root(&h, Some("0")), None);
    assert_eq!(data_root(&h, Some("yes")), Some(h.join(DATA)));
}

#[test]
fn home_is_beside_the_program() {
    let exe = Path::new("/stick/mzlab/mzlab.exe");
    assert_eq!(home_of(exe, None), Some(PathBuf::from("/stick/mzlab")));
    let app = Path::new("/stick/mzLab.AppImage");
    assert_eq!(
        home_of(Path::new("/tmp/.mount_x/usr/bin/mzlab"), Some(app)),
        Some(PathBuf::from("/stick"))
    );
    let mac = Path::new("/stick/mzLab.app/Contents/MacOS/mzlab");
    assert_eq!(home_of(mac, None), Some(PathBuf::from("/stick")));
}

#[test]
fn unwritable_stick_falls_back_to_the_system_folder() {
    let sys = Some(PathBuf::from("/sys/data"));
    assert_eq!(pick(Some(PathBuf::from("/x")), sys.clone(), |_| false), sys);
    assert_eq!(
        pick(Some(PathBuf::from("/x")), sys.clone(), |_| true),
        Some(PathBuf::from("/x"))
    );
    assert_eq!(pick(None, sys.clone(), |_| true), sys);
}
