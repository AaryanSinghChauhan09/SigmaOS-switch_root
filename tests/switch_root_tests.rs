// SPDX-License-Identifier: GPL-3.0-or-later
//! Integration tests for sigmaos-switch-root.

use std::process::Command;

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_sigmaos-switch-root"))
}

#[test]
fn no_args_fails() {
    let o = bin().output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("not enough arguments"));
}

#[test]
fn empty_newroot_is_bad_usage() {
    let o = bin().arg("").arg("/bin/true").output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("bad usage"));
}

#[test]
fn nonexistent_newroot_reports_stat() {
    let o = bin()
        .arg("/definitely/not/here")
        .arg("/bin/true")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(1));
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(e.contains("stat of /definitely/not/here failed"));
    assert!(e.contains("failed. Sorry."));
}

#[test]
fn regular_file_newroot_fails_chdir() {
    let o = bin().arg("/etc/hostname").arg("x").output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    let e = String::from_utf8_lossy(&o.stderr);
    assert!(e.contains("failed to change directory to /etc/hostname"));
}

#[test]
fn help_and_version_exit_zero() {
    for a in ["--help", "-h", "--version", "-V"] {
        let o = bin().arg(a).output().unwrap();
        assert_eq!(o.status.code(), Some(0), "{a}");
    }
}

#[test]
fn unknown_option_fails() {
    let o = bin().arg("--bogus").output().unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("unrecognized option"));
}

#[test]
fn double_dash_is_literal_newroot() {
    // argv[1] is used literally: `--` becomes the newroot path.
    let o = bin()
        .arg("--")
        .arg("/tmp")
        .arg("/bin/true")
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&o.stderr).contains("stat of -- failed"));
}
