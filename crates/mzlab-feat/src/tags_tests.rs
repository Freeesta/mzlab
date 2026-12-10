use super::*;

#[test]
fn words_are_checked() {
    assert_eq!(word(" TP? ").unwrap(), "TP?");
    for bad in ["", "a b", "a,b", "a\"b", &"x".repeat(WORD_MAX + 1)] {
        assert_eq!(word(bad).unwrap_err().key, "err.tags.word", "{bad}");
    }
    assert!(word(&"x".repeat(WORD_MAX)).is_ok());
}

#[test]
fn edits_are_logged_once_and_undone() {
    let mut d = Doc::default();
    assert!(d.edit(7, "IS", true, Actor::User).unwrap());
    assert!(d.edit(7, "check", true, Actor::Agent).unwrap());
    assert!(
        !d.edit(7, "IS", true, Actor::User).unwrap(),
        "already there: no edit"
    );
    assert!(
        !d.edit(9, "IS", false, Actor::User).unwrap(),
        "not there: no edit"
    );
    assert_eq!(d.log.len(), 2);
    assert_eq!(d.tags.of(7), ["IS", "check"]);
    assert_eq!(d.undo().unwrap().word, "check");
    assert_eq!(d.tags.of(7), ["IS"]);
    d.edit(7, "IS", false, Actor::User).unwrap();
    assert!(d.tags.is_empty());
    d.undo();
    assert!(d.tags.has(7, "IS"));
    d.undo();
    assert!(d.tags.is_empty() && d.undo().is_none());
}

#[test]
fn the_document_round_trips_and_is_canonical() {
    let mut d = Doc::default();
    d.edit(12, "b", true, Actor::User).unwrap();
    d.edit(3, "a", true, Actor::Agent).unwrap();
    let text = d.to_json();
    assert_eq!(
        text,
        r#"{"log":[{"actor":"user","id":12,"op":"add","word":"b"},{"actor":"agent","id":3,"op":"add","word":"a"}],"schema":"tags/1","tags":{"3":["a"],"12":["b"]}}"#
    );
    assert_eq!(Doc::parse(&text).unwrap(), d);
    assert_eq!(Doc::parse("").unwrap(), Doc::default());
    assert_eq!(Doc::parse("{}").unwrap_err().key, "err.tags.read");
    assert_eq!(d.tags.words(), ["a", "b"]);
}
