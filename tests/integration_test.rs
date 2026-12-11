use sigmaos_hostid::hostid;

#[test]
fn returns_nonempty_id() {
    let id = hostid().unwrap();
    assert!(!id.is_empty());
    assert!(!id.contains(char::is_whitespace));
}
