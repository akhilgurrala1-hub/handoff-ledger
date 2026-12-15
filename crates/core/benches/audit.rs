use ledger_core::{audit, parse};
use std::{fmt::Write, hint::black_box, time::Instant};
fn main() {
    let mut data = "lead_id,stage,timestamp,amount_cents\n".to_owned();
    for id in 0..25000 {
        for (i, stage) in ["form", "crm", "calendar", "stripe"].iter().enumerate() {
            writeln!(
                data,
                "HV-{id},{stage},{},42550",
                1796083200 + i * if id % 10 == 0 { 360 } else { 30 }
            )
            .unwrap();
        }
    }
    let mut times = Vec::new();
    for _ in 0..11 {
        let start = Instant::now();
        let report = black_box(audit(parse(black_box(&data)).unwrap()).unwrap());
        times.push(start.elapsed());
        assert_eq!((report.rows, report.findings.len()), (100000, 7500));
    }
    times.sort();
    let secs = times[5].as_secs_f64();
    println!(
        "100000 rows  median {:.3} ms  {:.0} rows/sec",
        secs * 1000.,
        100000. / secs
    )
}
