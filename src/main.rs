use anyhow::{Result, ensure};
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.is_empty() || args[0] == "--help" {
        println!("{}", include_str!("../README.md"));
        return Ok(());
    }
    run(&args)
}

use std::process::Command;
fn policy(script: &str) -> Vec<&str> {
    vec![
        "run",
        "--pull=never",
        "--rm",
        "--network=none",
        "--read-only",
        "--cap-drop=ALL",
        "--security-opt=no-new-privileges",
        "--user=65534:65534",
        "--pids-limit=48",
        "--memory=192m",
        "--memory-swap=192m",
        "--ulimit=nofile=128:128",
        "--log-driver=none",
        "--cpus=1",
        "--tmpfs=/work:rw,nosuid,nodev,size=32m,mode=1777",
        "-w",
        "/work",
        "alpine:3.22",
        "sh",
        "-c",
        r#"timeout -k 2 30 sh -c "$1"; code=$?; echo "--- scratch files ---"; ls -la /work; exit "$code""#,
        "phantom",
        script,
    ]
}
fn run(a: &[String]) -> Result<()> {
    ensure!(
        a.len() == 2 && !a[1].trim().is_empty() && a[1].len() <= 32768,
        "see --help"
    );
    let args = policy(&a[1]);
    match a[0].as_str() {
        "plan" => println!("{args:#?}"),
        "run" => ensure!(
            Command::new("docker").args(args).status()?.success(),
            "task or container failed"
        ),
        _ => anyhow::bail!("see --help"),
    };
    Ok(())
}
#[test]
fn fixed_policy() {
    let args = policy("--privileged");
    assert_eq!(args.last(), Some(&"--privileged"));
    let image = args.iter().position(|x| *x == "alpine:3.22").unwrap();
    for flag in [
        "--network=none",
        "--read-only",
        "--cap-drop=ALL",
        "--rm",
        "--memory-swap=192m",
        "--log-driver=none",
        "--user=65534:65534",
    ] {
        assert!(args[..image].contains(&flag))
    }
    assert!(!args[..image].contains(&"--privileged"))
}
