use ledger_core::{audit, demo, money, parse};
use std::{
    env, fs,
    io::{self, IsTerminal},
    process::ExitCode,
};
const USAGE: &str = "handoff-ledger audit (--demo | --file PATH [--file PATH ...]) [--json | --markdown]\nExit 0 clean, 1 findings, 2 invalid input";
fn run() -> Result<bool, String> {
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("--help" | "-h") => {
            println!("{USAGE}");
            return Ok(false);
        }
        Some("audit") => (),
        _ => return Err(USAGE.into()),
    }
    let mut events = Vec::new();
    let mut format = None;
    let mut sample = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--demo" if events.is_empty() => {
                sample = true;
                events = parse(&demo())?
            }
            "--file" if !sample => {
                let path = args.next().ok_or(USAGE)?;
                events.extend(
                    parse(&fs::read_to_string(&path).map_err(|e| format!("{path} {e}"))?)
                        .map_err(|e| format!("{path} {e}"))?,
                );
            }
            "--json" | "--markdown" if format.is_none() => format = Some(arg),
            _ => return Err(USAGE.into()),
        }
    }
    let r = audit(events)?;
    match format.as_deref() {
        Some("--json") => println!("{}", r.json()),
        Some("--markdown") => print!("{}", r.markdown()),
        _ => {
            let title = if io::stdout().is_terminal() && env::var_os("NO_COLOR").is_none() {
                "\x1b[36mHandoff Ledger\x1b[0m"
            } else {
                "Handoff Ledger"
            };
            println!(
                "{title}   {} events   {} IDs\n{} findings   {} at risk\n",
                r.rows,
                r.leads,
                r.findings.len(),
                money(r.risk_cents)
            );
            let width = r
                .findings
                .iter()
                .map(|f| f.id.len())
                .max()
                .unwrap_or(0)
                .max(8);
            println!(
                "{:<width$}  {:<8}  {:<16}  {:>12}",
                "Lead", "Stage", "Finding", "USD at risk"
            );
            for f in &r.findings {
                println!(
                    "{:<width$}  {:<8}  {:<16}  {:>12}",
                    f.id,
                    f.stage,
                    f.issue,
                    money(f.risk_cents)
                )
            }
            println!("\n{}", r.brand);
        }
    }
    Ok(!r.findings.is_empty())
}
fn main() -> ExitCode {
    match run() {
        Ok(found) => ExitCode::from(found as u8),
        Err(e) => {
            eprintln!("{e}");
            ExitCode::from(2)
        }
    }
}
