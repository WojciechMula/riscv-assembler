//! Reads the versions of the checked out repositories, as saved by the scripts
//! from `assets`.

use crate::err;
use crate::ir;
use std::path::Path;

pub fn load(path: &Path) -> crate::Result<ir::Version> {
    let text = match std::fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) => return err!("can't read {}: {e}", path.display()),
    };

    match parse(&text) {
        Some(version) => Ok(version),
        None => err!("{}: expected URL, commit and date", path.display()),
    }
}

fn parse(text: &str) -> Option<ir::Version> {
    let mut lines = text.lines();

    Some(ir::Version {
        url: lines.next()?.to_owned(),
        hash: lines.next()?.strip_prefix("commit ")?.to_owned(),
        date: lines.next()?.strip_prefix("date ")?.to_owned(),
    })
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_parse() {
        let version = parse("https://example.com/repo\ncommit 0123abc\ndate 2026-01-31\n").unwrap();

        assert_eq!(version.url, "https://example.com/repo");
        assert_eq!(version.hash, "0123abc");
        assert_eq!(version.date, "2026-01-31");
    }

    #[test]
    fn test_parse_incomplete() {
        assert!(parse("https://example.com/repo\ncommit 0123abc\n").is_none());
    }
}
