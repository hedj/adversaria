//! The memex reads the dates of the seals and writes no seal
//! (docs/design.md § Seals and keys): this test, not the memex, writes the
//! seals file, as the sealer would.

use format::record::{EntryId, SEALS, Seal, Stamp};
use memex::seals::SealDates;

fn seal_line(seq: u64, date: &str) -> String {
    let entry = EntryId {
        seq,
        hash: "0".repeat(64),
    };
    let stamp = Stamp::new(date, &"a".repeat(64), &"b".repeat(128));
    Seal::new(entry, stamp, None).unwrap().to_line().unwrap()
}

#[test]
fn a_seal_is_read_once_it_is_written_whole() {
    // Catches a seal's date not read, a seal written after the first read
    // never read, a line still being written read as a seal or lost once
    // it is whole, or a line that is no seal stopping the seals after it.
    let dir = std::env::temp_dir().join(format!("seal-dates-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join(SEALS);
    let first = seal_line(1, "2026-12-10T09:30:00Z");
    std::fs::write(&path, format!("no seal\n{first}\n")).unwrap();
    let mut dates = SealDates::default();
    assert_eq!(dates.date(&dir, 1), Some("2026-12-10T09:30:00Z"));
    assert_eq!(dates.date(&dir, 2), None);
    let second = seal_line(2, "2026-12-17T08:00:00Z");
    let (head, tail) = second.split_at(20);
    let append = |s: &str| {
        use std::io::Write;
        let mut f = std::fs::OpenOptions::new()
            .append(true)
            .open(&path)
            .unwrap();
        f.write_all(s.as_bytes()).unwrap();
    };
    append(head);
    assert_eq!(dates.date(&dir, 2), None);
    append(&format!("{tail}\n"));
    assert_eq!(dates.date(&dir, 2), Some("2026-12-17T08:00:00Z"));
    assert_eq!(dates.date(&dir, 1), Some("2026-12-10T09:30:00Z"));
    std::fs::remove_dir_all(&dir).unwrap();
}
