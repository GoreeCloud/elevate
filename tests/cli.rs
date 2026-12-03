use std::process::Command;
fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_gc-elevate"))
        .args(args)
        .output()
        .unwrap()
}
#[test]
fn status_no_grants() {
    let o = run(&["status"]);
    assert!(o.status.success());
    assert!(String::from_utf8_lossy(&o.stdout).contains("privileges_granted=false"));
}
#[test]
fn plan_is_preview_only() {
    let o = run(&["plan", "restart-service", "demo-host", "demo.service"]);
    assert!(o.status.success());
    let s = String::from_utf8_lossy(&o.stdout);
    assert!(s.contains("review=owner-review"));
    assert!(s.contains("execution_enabled=false"));
}
#[test]
fn unknown_action_fails_closed() {
    let o = run(&["plan", "execute", "demo-host", "demo.service"]);
    assert_eq!(o.status.code(), Some(3));
}
#[test]
fn unsupported_execution_rejected() {
    assert_eq!(run(&["execute", "anything"]).status.code(), Some(2));
}
#[test]
fn no_fake_approval() {
    assert_eq!(
        run(&["plan", "diagnose", "demo-host", "demo-health", "--approved"])
            .status
            .code(),
        Some(2)
    );
}
#[test]
fn extra_arg_rejected() {
    assert_eq!(run(&["status", "extra"]).status.code(), Some(2));
}
#[test]
fn no_untrusted_output() {
    let o = run(&["plan", "diagnose", "demo-host", "sensitive-input"]);
    assert_eq!(o.status.code(), Some(3));
    assert!(!String::from_utf8_lossy(&o.stdout).contains("sensitive-input"));
}
#[test]
fn lockdown_preview() {
    assert_eq!(
        run(&[
            "plan",
            "diagnose",
            "demo-host",
            "demo-health",
            "--simulate-lockdown"
        ])
        .status
        .code(),
        Some(3)
    );
}
