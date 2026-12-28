// SPDX-License-Identifier: GPL-3.0-or-later
//! `switch_root` — switch to new root directory and start init.
//!
//! Faithful port of util-linux 2.41.3 `sys-utils/switch_root.c`.

#![forbid(unsafe_code)]

use sigmaos_switch_root as sr;
use std::env;
use std::os::unix::ffi::OsStrExt;
use std::process::exit;
use std::sync::OnceLock;

static ARGV0: OnceLock<Vec<u8>> = OnceLock::new();
static PROG: OnceLock<Vec<u8>> = OnceLock::new();

fn argv0_raw() -> &'static [u8] {
    ARGV0.get().map(Vec::as_slice).unwrap_or(b"switch_root")
}
fn prog() -> &'static [u8] {
    PROG.get().map(Vec::as_slice).unwrap_or(b"switch_root")
}

const USAGE_PREFIX: &str = "\nUsage:\n ";
const USAGE_SUFFIX: &str = " [options] <newrootdir> <init> <args to init>\n\nSwitch to another filesystem as the root of the mount tree.\n\nOptions:\n -h, --help     display this help\n -V, --version  display version\n\nFor more details see switch_root(8).\n";

const VERSION: &str = "switch_root from util-linux 2.41.3\n";

fn usage() -> ! {
    let mut b = Vec::new();
    b.extend_from_slice(USAGE_PREFIX.as_bytes());
    b.extend_from_slice(prog());
    b.extend_from_slice(USAGE_SUFFIX.as_bytes());
    sr::stdout_write_bytes(&b);
    sr::close_stdout_or_exit(0);
}

fn version() -> ! {
    sr::stdout_write(VERSION);
    sr::close_stdout_or_exit(0);
}

/// `errtryhelp`: diagnostic + Try-line then exit 1. `a0` is the raw
/// argv[0] (glibc getopt prints it verbatim).
fn gopt_err(a0: &[u8], msg: &[u8]) -> ! {
    let mut b = Vec::with_capacity(a0.len() + msg.len() + 3);
    b.extend_from_slice(a0);
    b.extend_from_slice(b": ");
    b.extend_from_slice(msg);
    b.push(b'\n');
    sr::stderr_write_bytes(&b);
    let mut t = Vec::new();
    t.extend_from_slice(b"Try '");
    t.extend_from_slice(prog());
    t.extend_from_slice(b" --help' for more information.\n");
    sr::stderr_write_bytes(&t);
    exit(1);
}

/// Long option table in declaration order: (name, char).
const LONGOPTS: &[(&str, u8)] = &[("version", b'V'), ("help", b'h')];

/// getopt_long("+Vh") emulation — POSIX mode: stops at the first
/// non-option or `--`. Every option outcome exits inside getopt, so
/// at most the first argument is ever examined.
fn getopt(args: &[Vec<u8>]) {
    let Some(a) = args.first() else { return };
    {
        let b = a.as_slice();
        if b == b"--" || b.len() <= 1 || b[0] != b'-' {
            return; // `--` or first non-option ends option processing
        }
        if b[1] == b'-' {
            // long option
            let body = &b[2..];
            let eq = body.iter().position(|&c| c == b'=');
            let (name, attached) = match eq {
                Some(pp) => (&body[..pp], Some(&body[pp + 1..])),
                None => (body, None),
            };
            let mut cands: Vec<&'static str> = Vec::new();
            for (lname, _) in LONGOPTS {
                if lname.as_bytes().starts_with(name) {
                    cands.push(*lname);
                }
            }
            let chosen = if cands.len() == 1 {
                cands[0]
            } else if cands.iter().any(|l| l.as_bytes() == name) {
                *cands.iter().find(|l| l.as_bytes() == name).unwrap()
            } else if cands.is_empty() {
                let mut m = Vec::with_capacity(b.len() + 22);
                m.extend_from_slice(b"unrecognized option '");
                m.extend_from_slice(b);
                m.push(b'\'');
                gopt_err(argv0_raw(), &m);
            } else {
                let mut m = Vec::with_capacity(b.len() + 40);
                m.extend_from_slice(b"option '");
                m.extend_from_slice(b);
                m.extend_from_slice(b"' is ambiguous; possibilities:");
                for c in &cands {
                    m.extend_from_slice(b" '--");
                    m.extend_from_slice(c.as_bytes());
                    m.push(b'\'');
                }
                gopt_err(argv0_raw(), &m);
            };
            let (_, ch) = *LONGOPTS.iter().find(|(l, _)| *l == chosen).unwrap();
            if attached.is_some() {
                let mut m = Vec::with_capacity(chosen.len() + 40);
                m.extend_from_slice(b"option '--");
                m.extend_from_slice(chosen.as_bytes());
                m.extend_from_slice(b"' doesn't allow an argument");
                gopt_err(argv0_raw(), &m);
            }
            match ch {
                b'V' => version(),
                _ => usage(),
            }
        }
        // short cluster — the first char decides; every outcome exits.
        let c = b[1];
        match c {
            b'h' => usage(),
            b'V' => version(),
            _ => {
                let mut bytes = argv0_raw().to_vec();
                bytes.extend_from_slice(b": invalid option -- '");
                bytes.push(c);
                bytes.extend_from_slice(b"'\n");
                sr::stderr_write_bytes(&bytes);
                let mut t = Vec::new();
                t.extend_from_slice(b"Try '");
                t.extend_from_slice(prog());
                t.extend_from_slice(b" --help' for more information.\n");
                sr::stderr_write_bytes(&t);
                exit(1);
            }
        }
    }
}

fn basename(a0: &[u8]) -> Vec<u8> {
    match a0.iter().rposition(|&c| c == b'/') {
        Some(i) => a0[i + 1..].to_vec(),
        None => a0.to_vec(),
    }
}

fn main() {
    let raw0: Vec<u8> = env::args_os()
        .next()
        .map(|s| s.as_bytes().to_vec())
        .unwrap_or_else(|| b"switch_root".to_vec());
    let _ = ARGV0.set(raw0);
    let _ = PROG.set(basename(argv0_raw()));
    sr::set_prog(prog());
    sr::init();

    // Raw argv bytes — C indexes argv[1]/argv[2] literally after
    // getopt (which never modifies argc/argv contents here).
    let raw_args: Vec<Vec<u8>> = env::args_os().map(|a| a.as_bytes().to_vec()).collect();
    let argc = raw_args.len(); // includes argv[0]
    let args: Vec<Vec<u8>> = raw_args[1..].to_vec();

    getopt(&args);

    if argc < 3 {
        sr::warnx("not enough arguments");
        sr::tryhelp_exit(1);
    }

    // argv[1] and argv[2] — literal indices, not optind-adjusted.
    let newroot = raw_args[1].clone();
    let init = raw_args[2].clone();

    if newroot.is_empty() || init.is_empty() {
        sr::warnx("bad usage");
        sr::tryhelp_exit(1);
    }

    if !sr::switchroot(&newroot) {
        sr::errx(1, "failed. Sorry.");
    }

    if let Err(e) = sr::access_xok(&init) {
        let mut m = Vec::with_capacity(init.len() + 16);
        m.extend_from_slice(b"cannot access ");
        m.extend_from_slice(&init);
        sr::warn_errno_b(&m, e);
    }

    // initargs = &argv[2] — init itself is argv[0] of the new image.
    let initargs: Vec<Vec<u8>> = raw_args[2..].to_vec();
    if let Err(e) = sr::execv_init(&initargs) {
        let code = if e == libc::ENOENT { 127 } else { 126 };
        let mut m = Vec::with_capacity(init.len() + 20);
        m.extend_from_slice(b"failed to execute ");
        m.extend_from_slice(&init);
        sr::err_errno_b(code, &m, e);
    }
    exit(0);
}
