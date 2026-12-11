use super::*;

#[test]
fn reads_the_colours_a_page_reports() {
    assert_eq!(
        parse("rgb(20, 23, 27)"),
        Some(Look {
            rgb: [20, 23, 27],
            dark: true
        })
    );
    assert_eq!(
        parse("rgb(247 247 245)"),
        Some(Look {
            rgb: [247, 247, 245],
            dark: false
        })
    );
    assert_eq!(
        parse("rgba(31, 41, 55, 1)"),
        Some(Look {
            rgb: [31, 41, 55],
            dark: true
        })
    );
    assert_eq!(
        parse(" #F7F7F5 "),
        Some(Look {
            rgb: [247, 247, 245],
            dark: false
        })
    );
    assert_eq!(parse("#14171b").map(|l| l.dark), Some(true));
}

#[test]
fn a_colour_it_cannot_trust_changes_nothing() {
    for bad in [
        "",
        "red",
        "transparent",
        "rgba(0, 0, 0, 0)",
        "rgba(0, 0, 0, 0.5)",
        "rgb(300, 0, 0)",
        "rgb(1, 2)",
        "#fff",
        "#12345g",
        "#ééé",
    ] {
        assert_eq!(parse(bad), None, "{bad}");
    }
}

#[test]
fn the_look_round_trips_and_a_damaged_file_is_ignored() {
    let d = std::env::temp_dir().join(format!("mzlab-look-{}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    assert_eq!(read(&d), None);
    let l = Look {
        rgb: [1, 2, 3],
        dark: true,
    };
    write(&d, &l).unwrap();
    assert_eq!(read(&d), Some(l));
    std::fs::write(d.join("look.json"), "{").unwrap();
    assert_eq!(read(&d), None);
    std::fs::remove_dir_all(&d).unwrap();
}
