# Handoff Ledger

[Open the live audit](https://handoff-ledger-ashy.vercel.app) · [Input rules and matching](ARCHITECTURE.md)

![Handoff Ledger showing the demo service pipeline and unpaid quotes](docs/screenshots/desktop.png)

A form submission can disappear before it reaches the CRM. A booked job can have no matching payment. Comparing totals hides both problems when duplicates or unrelated payments fill the gap.

Handoff Ledger follows each job ID through Form → CRM → Calendar → Stripe. The sample HVAC audit finds **15 unpaid quotes worth $11,165.50**. Upload CSV or JSON to run the same Rust engine locally in your browser. No login or data transfer is required.

## Run an audit

```sh
cargo install --path crates/cli --locked
handoff-ledger audit --demo
handoff-ledger audit --file forms.csv --file crm.json --file calendar.csv --file stripe.csv --json > audit.json
```

Use `--markdown` for a shareable report. Exit codes are `0` for clean, `1` for findings (including the demo) and `2` for invalid input.

Normalize exports to this header or a JSON array with the same keys. Select all files together. Download a complete CSV from **File format** in the workbench.

```csv
lead_id,stage,timestamp,amount_cents
HV-1,form,1796083200,42550
HV-1,crm,1796083242,42550
HV-1,calendar,1796083284,42550
HV-1,stripe,1796083326,42550
```

- Use one shared ID per job, Unix sync timestamps in seconds and whole USD cents.
- Audit jobs already due for payment. Each missing settlement contributes the earliest form quote once. Any Stripe row means paid in full. Exclude refunds and partial payments.
- Check suspected webhook gaps against delivery logs. The audit flags delays over 300 seconds and clock reversals over 120 seconds.

## Native throughput

| CSV rows | Unique jobs | Drift findings | Median ms | Rows/sec |
| -------: | ----------: | -------------: | --------: | -------: |
|  100,000 |      25,000 |          7,500 |    37.868 | 2,640,717 |

Apple M5 Pro, macOS 27.2.1 arm64, Rust 1.99.1, optimized build. Median of 11 in-memory runs including CSV parsing, matching and classification. Excludes generation, disk I/O and report serialization. Reproduce with `cargo bench -p ledger-core --bench audit`.

## Architecture

```mermaid
flowchart LR
    A[CSV or JSON] --> B[Rust parser]
    B --> C[Group by job ID]
    C --> D[Check handoffs and sum cents]
    D --> E[Native CLI]
    D --> F[WebAssembly]
    F --> G[Browser ledger]
    E --> H[JSON or Markdown]
    G --> H
```

## Build locally

With stable Rust, Node.js and Python 3 installed, run from the repository root.

1. Install the browser target and matching bindings.
   ```sh
   rustup target add wasm32-unknown-unknown
   cargo install wasm-bindgen-cli --version 0.2.130 --locked
   ```
2. Test and build both clients.
   ```sh
   cargo test && cargo build --release && sh build.sh
   ```
3. Serve the static workbench at [localhost](http://localhost:8000).
   ```sh
   python3 -m http.server 8000 --bind 127.0.0.1 -d web
   ```

Powered by [ARG Core Solutions](https://argcoresolutions.com?utm_source=github&utm_medium=tool&utm_campaign=handoff-ledger)
