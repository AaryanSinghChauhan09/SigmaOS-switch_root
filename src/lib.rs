// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-switch_root engine — faithful port of util-linux 2.41.3
//! `sys-utils/switch_root.c` (282 lines).
//!
//! `unsafe` is used for the libc calls — no safe-std equivalent exists.

#![warn(missing_docs)]

use std::ffi::{CStr, CString};
use std::sync::OnceLock;

static PROG: OnceLock<Vec<u8>> = OnceLock::new();

/// Set the program name used in diagnostics (raw argv bytes).
pub fn set_prog(name: &[u8]) {
    let _ = PROG.set(name.to_vec());
}

fn prog() -> &'static [u8] {
    PROG.get().map(Vec::as_slice).unwrap_or(b"switch_root")
}

/// Write bytes to the real glibc `stdout` FILE.
pub fn stdout_write_bytes(b: &[u8]) {
    if b.is_empty() {
        return;
    }
    // SAFETY: stdout is a valid FILE*; fwrite on a plain buffer.
    unsafe {
        libc::fwrite(b.as_ptr() as *const libc::c_void, 1, b.len(), stdout);
    }
}

/// Write a string to stdout.
pub fn stdout_write(s: &str) {
    stdout_write_bytes(s.as_bytes());
}

extern "C" {
    /// The real glibc `stdout` global.
    static stdout: *mut libc::FILE;
}

/// Write bytes to stderr without panicking.
pub fn stderr_write_bytes(s: &[u8]) {
    use std::io::Write;
    let mut e = std::io::stderr().lock();
    let _ = e.write_all(s);
    let _ = e.flush();
}

/// Write a string to stderr without panicking.
pub fn stderr_write(s: &str) {
    stderr_write_bytes(s.as_bytes());
}

/// `warnx`: `<prog>: <msg>`.
pub fn warnx(msg: &str) {
    warnx_b(msg.as_bytes());
}

/// `warnx` on raw bytes — C `%s` writes bytes verbatim.
pub fn warnx_b(msg: &[u8]) {
    let mut b = Vec::with_capacity(prog().len() + msg.len() + 3);
    b.extend_from_slice(prog());
    b.extend_from_slice(b": ");
    b.extend_from_slice(msg);
    b.push(b'\n');
    stderr_write_bytes(&b);
}

/// `warn`: `<prog>: <msg>: <strerror(errno)>` with the given errno.
pub fn warn_errno(msg: &str, errno: i32) {
    warn_errno_b(msg.as_bytes(), errno);
}

/// `warn` on raw bytes.
pub fn warn_errno_b(msg: &[u8], errno: i32) {
    let mut b = Vec::with_capacity(prog().len() + msg.len() + 40);
    b.extend_from_slice(prog());
    b.extend_from_slice(b": ");
    b.extend_from_slice(msg);
    b.extend_from_slice(b": ");
    b.extend_from_slice(&errno_str_b(errno));
    b.push(b'\n');
    stderr_write_bytes(&b);
}

/// `warn` reading the current errno — call immediately after the
/// failing libc call, before any formatting can clobber it.
pub fn warn_now(msg: &str) {
    warn_now_b(msg.as_bytes());
}

/// `warn_now` on raw bytes.
pub fn warn_now_b(msg: &[u8]) {
    warn_errno_b(msg, errno_now());
}

/// `errx`: `<prog>: <msg>` then exit `code`.
pub fn errx(code: i32, msg: &str) -> ! {
    errx_b(code, msg.as_bytes())
}

/// `errx` on raw bytes.
pub fn errx_b(code: i32, msg: &[u8]) -> ! {
    let mut b = Vec::with_capacity(prog().len() + msg.len() + 3);
    b.extend_from_slice(prog());
    b.extend_from_slice(b": ");
    b.extend_from_slice(msg);
    b.push(b'\n');
    stderr_write_bytes(&b);
    std::process::exit(code);
}

/// `err`: `<prog>: <msg>: <strerror(errno)>` then exit `code`.
pub fn err_errno(code: i32, msg: &str, errno: i32) -> ! {
    err_errno_b(code, msg.as_bytes(), errno)
}

/// `err` on raw bytes.
pub fn err_errno_b(code: i32, msg: &[u8], errno: i32) -> ! {
    let mut b = Vec::with_capacity(prog().len() + msg.len() + 40);
    b.extend_from_slice(prog());
    b.extend_from_slice(b": ");
    b.extend_from_slice(msg);
    b.extend_from_slice(b": ");
    b.extend_from_slice(&errno_str_b(errno));
    b.push(b'\n');
    stderr_write_bytes(&b);
    std::process::exit(code);
}

/// Bare `Try 'prog --help' ...` line then exit `code`.
pub fn tryhelp_exit(code: i32) -> ! {
    let mut b = Vec::new();
    b.extend_from_slice(b"Try '");
    b.extend_from_slice(prog());
    b.extend_from_slice(b" --help' for more information.\n");
    stderr_write_bytes(&b);
    std::process::exit(code);
}

/// `errtryhelp`: diagnostic + Try-line then exit `code`.
pub fn errtryhelp(code: i32, msg: &str) -> ! {
    warnx(msg);
    tryhelp_exit(code);
}

/// `strerror(3)` text.
pub fn errno_str(e: i32) -> String {
    String::from_utf8_lossy(&errno_str_b(e)).into_owned()
}

/// `strerror(3)` raw bytes.
pub fn errno_str_b(e: i32) -> Vec<u8> {
    // SAFETY: strerror returns a pointer to a static/thread-local
    // buffer; contents are copied out immediately.
    unsafe {
        let p = libc::strerror(e);
        if p.is_null() {
            Vec::new()
        } else {
            CStr::from_ptr(p).to_bytes().to_vec()
        }
    }
}

fn errno_now() -> i32 {
    // SAFETY: thread-local errno.
    unsafe { *libc::__errno_location() }
}

/// Flush stdout; `Err(errno)` on pending write error (`close_stdout`).
pub fn flush_stdout() -> Result<(), i32> {
    // SAFETY: stdout is a valid FILE* for the process lifetime.
    unsafe {
        if libc::ferror(stdout) != 0 {
            return Err(errno_now());
        }
        libc::fflush(stdout);
        if libc::ferror(stdout) != 0 {
            return Err(errno_now());
        }
    }
    Ok(())
}

/// `close_stdout_atexit` behaviour.
pub fn close_stdout_or_exit(code: i32) -> ! {
    if let Err(e) = flush_stdout() {
        if e == 0 {
            let mut b = Vec::new();
            b.extend_from_slice(prog());
            b.extend_from_slice(b": write error\n");
            stderr_write_bytes(&b);
        } else {
            let mut m = Vec::new();
            m.extend_from_slice(b"write error");
            err_errno_b(1, &m, e);
        }
    }
    std::process::exit(code);
}

/// Apply the locale from the environment.
pub fn init() {
    // SAFETY: setlocale is a plain libc call.
    unsafe {
        libc::setlocale(libc::LC_ALL, c"".as_ptr());
    }
}

const MS_MOVE: libc::c_ulong = 8192;
const MNT_DETACH: libc::c_int = 0x0000_0002;
const MNT_FORCE: libc::c_int = 0x0000_0001;
const STATFS_RAMFS_MAGIC: i64 = 0x8584_58f6;
const STATFS_TMPFS_MAGIC: i64 = 0x0102_1994;
const PATH_MAX: usize = 4096;

const UMOUNTS: [&std::ffi::CStr; 4] = [c"/dev", c"/proc", c"/sys", c"/run"];

/// `fstat(2)` on an fd.
fn fstat_fd(fd: i32) -> Result<libc::stat, i32> {
    let mut st: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: st is a valid out-pointer.
    let rc = unsafe { libc::fstat(fd, &mut st) };
    if rc == 0 {
        Ok(st)
    } else {
        Err(errno_now())
    }
}

/// `fstatfs(2)` on an fd — returns the filesystem type word.
fn fstatfs_type(fd: i32) -> Result<i64, i32> {
    let mut st: libc::statfs = unsafe { std::mem::zeroed() };
    // SAFETY: st is a valid out-pointer.
    let rc = unsafe { libc::fstatfs(fd, &mut st) };
    if rc == 0 {
        Ok(st.f_type)
    } else {
        Err(errno_now())
    }
}

fn cstr_bytes(p: *const libc::c_char) -> Vec<u8> {
    if p.is_null() {
        return Vec::new();
    }
    // SAFETY: p points into a NUL-terminated C string owned by the
    // caller (dirent name buffer or argv).
    unsafe { CStr::from_ptr(p) }.to_bytes().to_vec()
}

/// `recursiveRemove`: delete everything below the directory open on
/// `fd`, without crossing mount points. Closes `fd` (via fdopendir).
/// Returns 0 on success, -1 on error — C semantics.
pub fn recursive_remove(fd: i32) -> i32 {
    // SAFETY: fd is a valid open fd; fdopendir takes ownership.
    let dir = unsafe { libc::fdopendir(fd) };
    if dir.is_null() {
        warn_now("failed to open directory");
        // SAFETY: fd is still ours on fdopendir failure.
        unsafe { libc::close(fd) };
        return -1;
    }

    // SAFETY: dir is a valid DIR*.
    let dfd = unsafe { libc::dirfd(dir) };
    let rb = match fstat_fd(dfd) {
        Ok(st) => st,
        Err(_) => {
            warn_now("stat failed");
            // SAFETY: dir owns the fd.
            unsafe { libc::closedir(dir) };
            return -1;
        }
    };

    let mut rc = 0i32;
    loop {
        // SAFETY: dir is valid; errno cleared before readdir like C.
        unsafe {
            *libc::__errno_location() = 0;
        }
        let d = unsafe { libc::readdir(dir) };
        if d.is_null() {
            let e = errno_now();
            if e != 0 {
                warn_errno("failed to read directory", e);
                rc = -1;
            }
            break;
        }
        // SAFETY: d points to a valid dirent for this call.
        let de = unsafe { &*d };
        let name = cstr_bytes(de.d_name.as_ptr());
        if name == b"." || name == b".." {
            continue;
        }
        let mut isdir = 0i32;
        // d_type == DT_DIR || DT_UNKNOWN gates the stat block.
        if de.d_type == libc::DT_DIR || de.d_type == libc::DT_UNKNOWN {
            let c_name = match CString::new(name.as_slice()) {
                Ok(c) => c,
                Err(_) => continue,
            };
            let mut sb: libc::stat = unsafe { std::mem::zeroed() };
            // SAFETY: valid pointers.
            let frc =
                unsafe { libc::fstatat(dfd, c_name.as_ptr(), &mut sb, libc::AT_SYMLINK_NOFOLLOW) };
            if frc != 0 {
                let e = errno_now();
                let mut m = Vec::with_capacity(name.len() + 16);
                m.extend_from_slice(b"stat of ");
                m.extend_from_slice(&name);
                m.extend_from_slice(b" failed");
                warn_errno_b(&m, e);
                continue;
            }
            // skip if device is not the same
            if sb.st_dev != rb.st_dev {
                continue;
            }
            if sb.st_mode & libc::S_IFMT == libc::S_IFDIR {
                let c_name2 = CString::new(name.as_slice()).unwrap_or_default();
                // SAFETY: valid fd and path.
                let cfd = unsafe { libc::openat(dfd, c_name2.as_ptr(), libc::O_RDONLY) };
                if cfd >= 0 {
                    recursive_remove(cfd); // it closes cfd too
                }
                isdir = 1;
            }
        }
        let c_name = match CString::new(name.as_slice()) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let flags = if isdir != 0 { libc::AT_REMOVEDIR } else { 0 };
        // SAFETY: valid fd/path/flags.
        let urc = unsafe { libc::unlinkat(dfd, c_name.as_ptr(), flags) };
        if urc != 0 {
            let e = errno_now();
            let mut m = Vec::with_capacity(name.len() + 16);
            m.extend_from_slice(b"failed to unlink ");
            m.extend_from_slice(&name);
            warn_errno_b(&m, e);
        }
    }

    // SAFETY: dir owns the fd.
    unsafe { libc::closedir(dir) };
    if rc != 0 {
        -1
    } else {
        0
    }
}

/// `switchroot(newroot)` — move mounts, chroot, fork the cleanup
/// child. Returns `true` on success (C returns 0).
pub fn switchroot(newroot: &[u8]) -> bool {
    let mut oldroot_stat: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: "/" is a valid path; st is a valid out-pointer.
    if unsafe { libc::stat(c"/".as_ptr(), &mut oldroot_stat) } != 0 {
        warn_now("stat of / failed");
        return false;
    }

    let newroot_c = match CString::new(newroot) {
        Ok(c) => c,
        Err(_) => return false,
    };
    let mut newroot_stat: libc::stat = unsafe { std::mem::zeroed() };
    // SAFETY: valid path and out-pointer.
    if unsafe { libc::stat(newroot_c.as_ptr(), &mut newroot_stat) } != 0 {
        let e = errno_now();
        let mut m = Vec::with_capacity(newroot.len() + 16);
        m.extend_from_slice(b"stat of ");
        m.extend_from_slice(newroot);
        m.extend_from_slice(b" failed");
        warn_errno_b(&m, e);
        return false;
    }

    for um in UMOUNTS {
        let um_bytes = um.to_bytes();
        // snprintf(newmount, PATH_MAX, "%s%s", newroot, um) — C
        // truncates at PATH_MAX-1 bytes.
        let mut buf = Vec::with_capacity(PATH_MAX);
        buf.extend_from_slice(newroot);
        buf.extend_from_slice(um_bytes);
        buf.truncate(PATH_MAX - 1);
        let newmount = buf;

        let mut sb: libc::stat = unsafe { std::mem::zeroed() };
        // SAFETY: um is a valid C string; st is a valid out-pointer.
        let src_ok = unsafe { libc::stat(um.as_ptr(), &mut sb) } == 0;
        if src_ok && sb.st_dev == oldroot_stat.st_dev {
            // mount point to move seems to be a normal directory
            continue;
        }

        let nm_c = match CString::new(newmount.as_slice()) {
            Ok(c) => c,
            Err(_) => continue,
        };
        let mut sb2: libc::stat = unsafe { std::mem::zeroed() };
        // SAFETY: valid path.
        let dst_ok = unsafe { libc::stat(nm_c.as_ptr(), &mut sb2) } == 0;
        if !dst_ok || sb2.st_dev != newroot_stat.st_dev {
            // mount point seems to be mounted already or stat failed
            // SAFETY: um is NUL-terminated.
            unsafe { libc::umount2(um.as_ptr(), MNT_DETACH) };
            continue;
        }

        // SAFETY: all pointers valid; mount may fail (EPERM).
        let mrc = unsafe {
            libc::mount(
                um.as_ptr(),
                nm_c.as_ptr(),
                std::ptr::null(),
                MS_MOVE,
                std::ptr::null(),
            )
        };
        if mrc < 0 {
            let e = errno_now();
            let mut m = Vec::with_capacity(newmount.len() + 32);
            m.extend_from_slice(b"failed to mount moving ");
            m.extend_from_slice(um_bytes);
            m.extend_from_slice(b" to ");
            m.extend_from_slice(&newmount);
            warn_errno_b(&m, e);
            let mut m2 = Vec::with_capacity(um_bytes.len() + 20);
            m2.extend_from_slice(b"forcing unmount of ");
            m2.extend_from_slice(um_bytes);
            warnx_b(&m2);
            // SAFETY: um is NUL-terminated.
            unsafe { libc::umount2(um.as_ptr(), MNT_FORCE) };
        }
    }

    let nr_c = newroot_c.clone();
    // SAFETY: valid path.
    if unsafe { libc::chdir(nr_c.as_ptr()) } != 0 {
        let e = errno_now();
        let mut m = Vec::with_capacity(newroot.len() + 32);
        m.extend_from_slice(b"failed to change directory to ");
        m.extend_from_slice(newroot);
        warn_errno_b(&m, e);
        return false;
    }

    // SAFETY: plain open.
    let cfd = unsafe { libc::open(c"/".as_ptr(), libc::O_RDONLY) };
    if cfd < 0 {
        warn_now("cannot open /");
        return false;
    }

    // SAFETY: valid pointers; MS_MOVE mount.
    let mrc = unsafe {
        libc::mount(
            nr_c.as_ptr(),
            c"/".as_ptr(),
            std::ptr::null(),
            MS_MOVE,
            std::ptr::null(),
        )
    };
    if mrc < 0 {
        let e = errno_now();
        let mut m = Vec::with_capacity(newroot.len() + 32);
        m.extend_from_slice(b"failed to mount moving ");
        m.extend_from_slice(newroot);
        m.extend_from_slice(b" to /");
        warn_errno_b(&m, e);
        // SAFETY: close the fd.
        unsafe { libc::close(cfd) };
        return false;
    }

    // SAFETY: chroot(".") via literal path.
    if unsafe { libc::chroot(c".".as_ptr()) } != 0 {
        warn_now("failed to change root");
        unsafe { libc::close(cfd) };
        return false;
    }

    // SAFETY: chdir("/").
    if unsafe { libc::chdir(c"/".as_ptr()) } != 0 {
        let e = errno_now();
        warn_errno(&format!("cannot change directory to {}", "/"), e);
        unsafe { libc::close(cfd) };
        return false;
    }

    // SAFETY: fork is a plain libc call.
    match unsafe { libc::fork() } {
        0 => {
            // child
            match fstatfs_type(cfd) {
                Ok(t) if t == STATFS_RAMFS_MAGIC || t == STATFS_TMPFS_MAGIC => {
                    recursive_remove(cfd);
                }
                _ => {
                    warnx("old root filesystem is not an initramfs");
                    // SAFETY: close the fd.
                    unsafe { libc::close(cfd) };
                }
            }
            std::process::exit(0);
        }
        -1 => {
            // error — C breaks out of the switch and hits `fail:`
            // SAFETY: close the fd.
            unsafe { libc::close(cfd) };
            false
        }
        _ => {
            // parent
            // SAFETY: close the fd.
            unsafe { libc::close(cfd) };
            true
        }
    }
}

/// `execv(init, initargs)` where `initargs` are raw argv bytes
/// starting at `init` itself. Returns Err(errno) on failure.
pub fn execv_init(args: &[Vec<u8>]) -> Result<(), i32> {
    if args.is_empty() {
        return Err(libc::ENOENT);
    }
    let mut ptrs: Vec<*const libc::c_char> = Vec::with_capacity(args.len() + 1);
    let mut owned: Vec<CString> = Vec::with_capacity(args.len());
    for a in args {
        let c = CString::new(a.as_slice()).unwrap_or_default();
        ptrs.push(c.as_ptr());
        owned.push(c);
    }
    ptrs.push(std::ptr::null());
    // SAFETY: ptrs/owned keep the CStrings alive for the call; argv[0]
    // is args[0] exactly like C's `initargs = &argv[2]`.
    let rc = unsafe { libc::execv(ptrs[0], ptrs.as_ptr()) };
    let _ = rc;
    Err(errno_now())
}

/// `access(path, X_OK)` — `Err(errno)` on failure like C's `access`.
pub fn access_xok(path: &[u8]) -> Result<(), i32> {
    let c = match CString::new(path) {
        Ok(c) => c,
        Err(_) => return Err(libc::EINVAL),
    };
    // SAFETY: valid path.
    if unsafe { libc::access(c.as_ptr(), libc::X_OK) } == 0 {
        Ok(())
    } else {
        Err(errno_now())
    }
}
