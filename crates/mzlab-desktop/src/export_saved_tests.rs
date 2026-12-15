use super::*;

#[test]
fn a_name_never_overwrites() {
    let have = ["a.png", "a (2).png", "noext", ".hid"];
    let taken = |n: &str| have.contains(&n);
    assert_eq!(free_name("b.png", taken), "b.png");
    assert_eq!(free_name("a.png", taken), "a (3).png");
    assert_eq!(free_name("noext", taken), "noext (2)");
    assert_eq!(free_name(".hid", taken), ".hid (2)");
}

#[test]
fn suggested_names_are_made_safe() {
    assert_eq!(clean_name("../../etc/passwd"), "passwd");
    assert_eq!(clean_name("C:\\x\\fig 1.svg"), "fig 1.svg");
    assert_eq!(clean_name("..."), "export");
    assert_eq!(clean_name(""), "export");
    assert_eq!(clean_name("a\nb.png"), "ab.png");
}

#[test]
fn destination_skips_files_on_disk() {
    let d = std::env::temp_dir().join(format!("mzlab-export-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("t.csv"), b"x").unwrap();
    assert_eq!(destination(&d, "t.csv"), d.join("t (2).csv"));
    assert_eq!(destination(&d, "u.csv"), d.join("u.csv"));
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn the_page_gets_names_not_paths() {
    let p = payload(Path::new("/home/x/Downloads/fig.png"), true, 7);
    assert_eq!(p["name"], "fig.png");
    assert_eq!(p["folder"], "Downloads");
    assert_eq!(p["ok"], true);
    assert_eq!(p["id"], 7);
    assert!(!p.to_string().contains("/home"));
    let (prog, args) = reveal_command(Path::new("/a/b/c.png"));
    assert!(!prog.is_empty() && args.iter().any(|a| a.contains("c.png") || a == "/a/b"));
}

#[test]
fn a_finished_download_without_a_path_uses_the_noted_destination() {
    begin("blob:a", Path::new("/d/a.png"));
    begin("blob:b", Path::new("/d/b.png"));
    assert_eq!(take("blob:a", None), Some(PathBuf::from("/d/a.png")));
    assert_eq!(
        take("blob:b", Some(PathBuf::from("/d/b (x).png"))),
        Some(PathBuf::from("/d/b (x).png"))
    );
    assert_eq!(take("blob:a", None), None, "taken once");
}

#[test]
fn each_notice_reveals_its_own_file() {
    let a = remember(Path::new("/d/a.png"));
    let b = remember(Path::new("/d/b.png"));
    assert_ne!(a, b);
    assert_eq!(path_of(a), Some(PathBuf::from("/d/a.png")));
    assert_eq!(path_of(b), Some(PathBuf::from("/d/b.png")));
    assert_eq!(path_of(0), None);
}
