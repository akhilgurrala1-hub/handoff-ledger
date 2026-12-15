use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fmt::Write};

pub const BRAND: &str = "Powered by ARG Core Solutions";
pub const STAGES: [&str; 4] = ["Form", "CRM", "Calendar", "Stripe"];
const MAX_SAFE: u64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Stage {
    Form,
    Crm,
    Calendar,
    Stripe,
}

#[derive(Deserialize)]
pub struct Event {
    pub lead_id: String,
    pub stage: Stage,
    pub timestamp: u64,
    pub amount_cents: u64,
}

pub fn parse(input: &str) -> Result<Vec<Event>, String> {
    let input = input.trim_start_matches('\u{feff}').trim();
    let events: Vec<Event> = if input.starts_with('[') {
        serde_json::from_str(input).map_err(|e| e.to_string())?
    } else {
        csv::ReaderBuilder::new()
            .trim(csv::Trim::All)
            .from_reader(input.as_bytes())
            .deserialize()
            .collect::<Result<_, _>>()
            .map_err(|e| e.to_string())?
    };
    if events.is_empty() {
        return Err("Expected event rows. Check the CSV header or JSON array.".into());
    }
    Ok(events)
}

#[derive(Default, Serialize)]
pub struct Report {
    pub brand: &'static str,
    pub rows: usize,
    pub leads: usize,
    pub counts: [usize; 4],
    pub gaps: [usize; 3],
    pub risk_cents: u64,
    pub findings: Vec<Finding>,
}
#[derive(Serialize)]
pub struct Finding {
    pub id: String,
    pub stage: &'static str,
    pub issue: &'static str,
    pub detail: String,
    pub risk_cents: u64,
}
#[derive(Default, Copy, Clone)]
struct Slot {
    first: Option<(u64, u64)>,
    count: usize,
}
pub fn audit(events: Vec<Event>) -> Result<Report, String> {
    if events.is_empty() {
        return Err("No events".into());
    }
    let mut report = Report {
        brand: BRAND,
        rows: events.len(),
        ..Report::default()
    };
    let mut groups = BTreeMap::<String, [Slot; 4]>::new();
    for e in events {
        let id = e.lead_id.trim();
        if id.is_empty()
            || id.len() > 80
            || !id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
        {
            return Err(
                "Use 1–80 letters, digits, dots, underscores or hyphens for lead_id (ASCII)".into(),
            );
        }
        if e.timestamp > 253402300799 || e.amount_cents > MAX_SAFE {
            return Err("Timestamp or amount outside supported range".into());
        }
        let slot = &mut groups.entry(id.to_owned()).or_default()[e.stage as usize];
        slot.count += 1;
        let key = (e.timestamp, e.amount_cents);
        slot.first = Some(slot.first.map_or(key, |old| old.min(key)));
    }
    report.leads = groups.len();
    for (id, slots) in groups {
        let has = |i: usize| slots[i].count > 0;
        let risk = if has(3) {
            0
        } else {
            slots[0].first.map_or(0, |x| x.1)
        };
        report.risk_cents = report
            .risk_cents
            .checked_add(risk)
            .filter(|v| *v <= MAX_SAFE)
            .ok_or("Total exceeds supported cents")?;
        let mut flag = |i: usize, issue, detail, risk_cents| {
            report.findings.push(Finding {
                id: id.clone(),
                stage: STAGES[i],
                issue,
                detail,
                risk_cents,
            })
        };
        if has(3) && (!has(2) || !has(0)) {
            flag(
                3,
                "Orphan payment",
                format!("{} received", money(slots[3].first.unwrap().1)),
                0,
            );
        }
        for (i, s) in slots.iter().enumerate() {
            if s.count == 0 {
                if (i + 1..4).any(has) {
                    flag(i, "Webhook gap", "Missing upstream event".into(), 0);
                } else {
                    flag(
                        i,
                        [
                            "Missing form",
                            "Dropped lead",
                            "Missing booking",
                            "Missing payment",
                        ][i],
                        "No downstream event".into(),
                        risk,
                    );
                    break;
                }
                continue;
            }
            report.counts[i] += 1;
            if i < 3 && !has(i + 1) {
                report.gaps[i] += 1;
            }
            if s.count > 1 {
                flag(i, "Duplicate", format!("{} records", s.count), 0)
            }
            if i > 0
                && let Some((prev, _)) = slots[i - 1].first
            {
                let now = s.first.unwrap().0;
                if now > prev + 300 {
                    flag(i, "Sync drift", format!("{} s delay", now - prev), 0)
                }
                if prev > now + 120 {
                    flag(i, "Clock skew", format!("{} s early", prev - now), 0)
                }
            }
        }
    }
    Ok(report)
}

pub fn money(cents: u64) -> String {
    format!("${}.{:02}", cents / 100, cents % 100)
}
impl Report {
    pub fn json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap()
    }
    pub fn markdown(&self) -> String {
        let mut out = format!(
            "# Handoff Ledger\n\n{} events · {} IDs · {} at risk\n\n| Lead | Stage | Finding | Evidence | USD at risk |\n| --- | --- | --- | --- | ---: |\n",
            self.rows,
            self.leads,
            money(self.risk_cents)
        );
        for f in &self.findings {
            writeln!(
                out,
                "| `{}` | {} | {} | {} | {} |",
                f.id,
                f.stage,
                f.issue,
                f.detail,
                money(f.risk_cents)
            )
            .unwrap()
        }
        format!("{out}\n{}\n", self.brand)
    }
}

/// Synthetic service jobs with a shared reference across all exports.
pub fn demo() -> String {
    let mut out = "lead_id,stage,timestamp,amount_cents\n".to_owned();
    for n in 0..128 {
        let amount = [42500, 87500, 125000, 31500, 67000, 195000, 48550, 92000][n % 8];
        for (i, name) in ["form", "crm", "calendar", "stripe"].iter().enumerate() {
            if (matches!(n, 0 | 12 | 44 | 77 | 83 | 104) && i >= 1)
                || (matches!(n, 2 | 17 | 56 | 99) && i >= 2)
                || (matches!(n, 5 | 14 | 60 | 72 | 91) && i == 3)
                || (matches!(n, 7 | 43) && i != 3)
                || (matches!(n, 4 | 24) && i == 1)
            {
                continue;
            }
            let ts = 1796083200
                + n * 1800
                + i * 42
                + if matches!(n, 1 | 22 | 37 | 63) && i >= 1 {
                    642
                } else {
                    0
                };
            for _ in 0..if matches!(n, 3 | 28 | 49) && i == 1 {
                2
            } else {
                1
            } {
                writeln!(out, "HV-{},{name},{ts},{amount}", 4201 + n).unwrap()
            }
        }
    }
    out
}
