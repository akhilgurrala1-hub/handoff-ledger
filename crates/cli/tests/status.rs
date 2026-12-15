use std::process::Command;
#[test]
fn statuses() {
    for (arg, status) in [("--demo", 1), ("--bad", 2)] {
        let out = Command::new(env!("CARGO_BIN_EXE_handoff-ledger"))
            .args(["audit", arg, "--json"])
            .output()
            .unwrap();
        assert_eq!(out.status.code(), Some(status));
        assert!(!out.stdout.contains(&27))
    }
}
