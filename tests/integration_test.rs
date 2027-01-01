// SPDX-License-Identifier: GPL-3.0-or-later
use std::process::Command;

#[test]
fn cli_help_version_and_json_plan_work() {
    // Arrange
    let bin = env!("CARGO_BIN_EXE_a2x");

    // Act
    let help = Command::new(bin).arg("--help").output().expect("help");
    let ver = Command::new(bin)
        .arg("--version")
        .output()
        .expect("version");
    let plan = Command::new(bin)
        .args(["-b", "manpage", "--json", "guide.adoc"])
        .output()
        .expect("plan");
    let bad = Command::new(bin)
        .arg("--unknown-flag")
        .output()
        .expect("bad");

    // Assert
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).contains("usage: a2x"));
    assert!(ver.status.success());
    assert!(String::from_utf8_lossy(&ver.stdout).contains("a2x"));
    assert!(plan.status.success());
    let plan_out = String::from_utf8_lossy(&plan.stdout);
    assert!(plan_out.contains("\"dry_run\":true"));
    assert!(plan_out.contains("\"input\":\"guide.adoc\""));
    assert_eq!(bad.status.code(), Some(2));
}
