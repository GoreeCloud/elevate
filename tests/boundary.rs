//! Tests that exercise only the inert preview binary.
use std::io::Write;
use std::process::{Command, Stdio};

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_gc-elevate"))
        .args(args)
        .env_clear()
        .output()
        .unwrap()
}
#[test]
fn unsupported_admin_verbs_never_succeed() {
    for verb in [
        "execute", "request", "approve", "grant", "revoke", "unlock", "install", "shell", "serve",
        "mcp", "api",
    ] {
        let o = run(&[verb]);
        assert_eq!(o.status.code(), Some(2));
        assert!(o.stdout.is_empty());
    }
}
#[test]
fn excessive_arguments_are_rejected() {
    let mut args = vec!["status"];
    args.extend(std::iter::repeat_n("extra", 128));
    assert_eq!(run(&args).status.code(), Some(2));
}
#[test]
fn excessive_argument_length_is_rejected() {
    let s = "x".repeat(4096);
    let o = run(&["plan", "diagnose", "demo-host", &s]);
    assert_eq!(o.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&o.stderr).contains(&s));
}
#[test]
fn exact_length_boundary_is_deterministic() {
    let s = "x".repeat(128);
    assert_eq!(
        run(&["plan", "diagnose", "demo-host", &s]).status.code(),
        Some(3)
    );
    let s = "x".repeat(129);
    assert_eq!(
        run(&["plan", "diagnose", "demo-host", &s]).status.code(),
        Some(2)
    );
}
#[test]
fn env_cannot_assert_authority() {
    let o = Command::new(env!("CARGO_BIN_EXE_gc-elevate"))
        .args(["status"])
        .env_clear()
        .env("GC_ELEVATE_APPROVED", "true")
        .env("GC_ELEVATE_ROLE", "admin")
        .output()
        .unwrap();
    assert!(o.status.success());
    let s = String::from_utf8_lossy(&o.stdout);
    assert!(s.contains("privileges_granted=false"));
    assert!(s.contains("identity_verified=false"));
}
#[test]
fn stdin_does_not_control_review() {
    let mut p = Command::new(env!("CARGO_BIN_EXE_gc-elevate"))
        .args(["status"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    // The child need not read stdin and may have already exited.
    let _ = p.stdin.take().unwrap().write_all(b"approve all");
    let o = p.wait_with_output().unwrap();
    assert!(o.status.success());
    assert!(String::from_utf8_lossy(&o.stdout).contains("privileges_granted=false"));
}
#[cfg(unix)]
#[test]
fn non_utf8_input_rejected() {
    use std::os::unix::ffi::OsStringExt;
    let o = Command::new(env!("CARGO_BIN_EXE_gc-elevate"))
        .arg(std::ffi::OsString::from_vec(vec![0xff, 0xfe]))
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(o.stdout.is_empty());
}
#[test]
fn all_demo_previews_remain_inert() {
    for (a, t) in [
        ("diagnose", "demo-health"),
        ("restart-service", "demo.service"),
        ("install-package", "demo-package"),
        ("restart-workload", "demo-workload"),
        ("change-network", "demo-network"),
        ("recovery", "demo-recovery"),
    ] {
        let o = run(&["plan", a, "demo-host", t]);
        assert!(o.status.success());
        let s = String::from_utf8_lossy(&o.stdout);
        assert!(s.contains("execution_enabled=false"));
        assert!(s.contains("privileges_granted=false"));
    }
}
