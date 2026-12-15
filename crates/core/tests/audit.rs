use ledger_core::*;
fn check(rows: &str) -> Report {
    audit(parse(&format!("lead_id,stage,timestamp,amount_cents\n{rows}")).unwrap()).unwrap()
}
#[test]
fn closed() {
    let r = check("a,form,120,99\na,crm,0,99\na,calendar,300,99\na,stripe,350,99");
    assert!(r.findings.is_empty());
    assert_eq!(r.counts, [1; 4]);
    assert_eq!(r.risk_cents, 0)
}
#[test]
fn budgets() {
    let r = check("a,form,121,99\na,crm,0,99\na,calendar,301,99");
    assert_eq!(
        r.findings.iter().map(|f| f.issue).collect::<Vec<_>>(),
        ["Clock skew", "Sync drift", "Missing payment"]
    );
    assert_eq!(r.risk_cents, 99)
}
#[test]
fn dedup() {
    let rows = "A,form,0,101\nA,form,0,99\na,form,0,1";
    let r = check(rows);
    assert_eq!((r.risk_cents, r.leads, r.findings.len()), (100, 2, 3));
    assert_eq!(r.findings[0].issue, "Duplicate");
    assert_eq!(r.findings[1].issue, "Dropped lead");
    assert_eq!(
        r.json(),
        check(&rows.lines().rev().collect::<Vec<_>>().join("\n")).json()
    )
}
#[test]
fn orphan() {
    let r = check("a,stripe,123,112");
    assert_eq!(r.findings[0].issue, "Orphan payment");
    assert_eq!(r.findings[1].issue, "Webhook gap");
    assert_eq!(r.risk_cents, 0)
}
#[test]
fn formats() {
    let r = audit(
        parse(r#"[{"lead_id":"abc","stage":"form","timestamp":1,"amount_cents":123}]"#).unwrap(),
    )
    .unwrap();
    assert_eq!(r.json(), check("abc,form,1,123").json());
    assert!(r.markdown().contains("$1.23"));
    assert!(r.markdown().contains(BRAND) && r.json().contains(BRAND))
}
#[test]
fn malformed() {
    for input in [
        "",
        "[]",
        "[{}]",
        "lead_id,stage,timestamp,amount_cents\na,crm,0,-1",
        "lead_id,stage,timestamp,amount_cents\na,bad,0,1",
    ] {
        assert!(parse(input).is_err())
    }
    for row in [
        "<a>,form,0,0",
        ",form,1,1",
        "a,form,1796083200000,1",
        "a,form,0,9007199254740991\nb,form,0,1",
    ] {
        assert!(
            parse(&format!("lead_id,stage,timestamp,amount_cents\n{row}"))
                .and_then(audit)
                .is_err()
        )
    }
}
#[test]
fn totals() {
    let mut v = parse(&demo()).unwrap();
    v.reverse();
    let r = audit(v).unwrap();
    assert_eq!(r.leads, 128);
    assert_eq!(r.gaps, [8, 4, 5]);
    assert_eq!(r.risk_cents, 1116550);
    assert_eq!(
        r.risk_cents,
        r.findings.iter().map(|f| f.risk_cents).sum::<u64>()
    );
    assert_eq!(r.json(), audit(parse(&demo()).unwrap()).unwrap().json())
}
