#![forbid(unsafe_code)]
use gc_elevate::{preview, Review};
use std::process::ExitCode;
fn usage() {
    println!("GoreeCloud Elevate 0.1.0-dev (simulation only)\nUsage: gc-elevate status | doctor | plan ACTION HOST TARGET [--simulate-lockdown]\nNo operation is executed and no authority is granted.");
}
fn main() -> ExitCode {
    // Limit collection before interpreting input; the sixth argument is a rejection sentinel.
    let a: Vec<_> = std::env::args_os().skip(1).take(6).collect();
    if a.len() > 5 || a.iter().any(|v| v.len() > 128) {
        eprintln!("argument limit exceeded");
        return ExitCode::from(2);
    }
    let Some(a): Option<Vec<&str>> = a.iter().map(|x| x.to_str()).collect() else {
        eprintln!("invalid argument encoding");
        return ExitCode::from(2);
    };
    match a.as_slice() {
        ["--help"] | ["help"] => {
            usage();
            ExitCode::SUCCESS
        }
        ["--version"] => {
            println!("gc-elevate 0.1.0-dev");
            ExitCode::SUCCESS
        }
        ["status"] | ["doctor"] => {
            println!("mode=simulation\nexecution_enabled=false\nidentity_verified=false\nprivileges_granted=false");
            ExitCode::SUCCESS
        }
        ["plan", action, host, target] | ["plan", action, host, target, "--simulate-lockdown"] => {
            let p = preview(action, host, target, a.len() == 5);
            println!("mode=simulation\nreview={}\nreason={}\nexecution_enabled=false\nprivileges_granted=false",p.review.label(),p.reason);
            if p.review == Review::Denied {
                ExitCode::from(3)
            } else {
                ExitCode::SUCCESS
            }
        }
        _ => {
            eprintln!("unsupported or malformed command; no operation executed");
            ExitCode::from(2)
        }
    }
}
