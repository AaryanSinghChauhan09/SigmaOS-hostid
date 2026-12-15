// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for the SigmaOS `hostid` port.

use pretty_assertions::assert_eq;
use sigmaos_hostid::host_id;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::process::{Command, Output};

fn our_hostid(args: &[&[u8]]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_hostid"));
    c.arg0("hostid");
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

fn gnu_hostid(args: &[&[u8]]) -> Output {
    let mut c = Command::new("hostid");
    c.arg0("hostid");
    for a in args {
        c.arg(OsStr::from_bytes(a));
    }
    c.output().unwrap()
}

#[test]
fn prints_hex_id() {
    let out = our_hostid(&[]);
    assert!(out.status.success());
    let s = String::from_utf8_lossy(&out.stdout);
    let id = s.trim();
    assert_eq!(id.len(), 8);
    assert!(id.chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(id, format!("{:08x}", host_id()));
}

#[test]
fn bare_output_matches_gnu() {
    let ours = our_hostid(&[]);
    let gnu = gnu_hostid(&[]);
    assert_eq!(ours.stdout, gnu.stdout);
    assert_eq!(ours.status.code(), gnu.status.code());
}

#[test]
fn gnu_parity() {
    for args in [
        &[b"-x".as_slice()][..],
        &[b"--h".as_slice()][..],
        &[b"--help".as_slice(), b"x".as_slice()][..],
        &[b"x".as_slice(), b"--help".as_slice()][..],
        &[b"--version".as_slice(), b"x".as_slice()][..],
        &[b"-".as_slice()][..],
        &[b"--".as_slice(), b"--help".as_slice()][..],
        &[b"--".as_slice()][..],
        &[b"--bogus".as_slice()][..],
        &[b"--=x".as_slice()][..],
        &[b"a".as_slice(), b"b".as_slice()][..],
    ] {
        let ours = our_hostid(args);
        let gnu = gnu_hostid(args);
        assert_eq!(ours.status.code(), gnu.status.code(), "rc for {args:?}");
        assert_eq!(ours.stdout, gnu.stdout, "stdout for {args:?}");
        assert_eq!(ours.stderr, gnu.stderr, "stderr for {args:?}");
    }
}
