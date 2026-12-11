//! hostid — print the host's unique identifier.
#![forbid(unsafe_code)]

use std::fs;
use std::io;

/// Candidate machine-id files, in preference order.
const CANDIDATES: &[&str] = &["/etc/machine-id", "/var/lib/dbus/machine-id"];

/// Read the machine identity, trimmed of whitespace.
pub fn hostid() -> io::Result<String> {
    for p in CANDIDATES {
        if let Ok(s) = fs::read_to_string(p) {
            let t = s.trim();
            if !t.is_empty() {
                return Ok(t.to_string());
            }
        }
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        "no machine-id found",
    ))
}
