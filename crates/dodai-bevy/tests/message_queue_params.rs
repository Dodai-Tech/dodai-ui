//! A system whose parameters reach the same message queue twice (`Res<Messages<_>>` or
//! `ResMut<Messages<_>>` next to a `MessageWriter<_>`/`MessageReader<_>`) panics on the first
//! frame, which no per-component test sees. This reads the sources and rejects the pattern.

use std::fs;

#[test]
fn no_system_takes_the_message_queue_twice() {
    let mut bad = Vec::new();
    for entry in fs::read_dir(concat!(env!("CARGO_MANIFEST_DIR"), "/src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let src = fs::read_to_string(&path).unwrap();
        // Everything before the tests module is production code.
        let body = src.split("#[cfg(test)]").next().unwrap_or(&src);
        for f in body
            .split("\nfn ")
            .chain(body.split("\npub(crate) fn "))
            .chain(body.split("\npub fn "))
        {
            let head = f.split(") {").next().unwrap_or(f);
            let raw = head.contains("Messages<");
            let typed = head.contains("MessageWriter<") || head.contains("MessageReader<");
            if raw && typed {
                bad.push(format!(
                    "{}: {}",
                    path.display(),
                    head.lines().next().unwrap_or("")
                ));
            }
        }
    }
    assert!(bad.is_empty(), "queue taken twice in: {bad:#?}");
}
