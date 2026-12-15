# Snapshot reconciliation

One ID represents one expected paid appointment. Normalize exports to a common
lead_id and UTC Unix seconds before auditing. Use a closed cohort where all
four milestones are due. A missing event is evidence of a gap. Confirm delivery
failures against webhook logs before retrying.

1. Parse UTF-8 CSV or JSON arrays into typed events. Reject empty input, unsafe
   identifiers and invalid numbers. Group by case-sensitive trimmed lead_id in
   a sorted map. Never infer identity from similar names or amounts.
2. Advance through Form → CRM → Calendar → Stripe. The earliest timestamp at
   each stage wins, breaking ties by lowest cents. Flag every repeated stage.
   A hole followed by a later stage suggests a missed webhook. A terminal
   gap signals a dropped lead, missing booking or missing payment. A payment
   without a booking or originating form is orphaned.
3. Compare adjacent populated stages. Allow 120 seconds of clock reversal.
   Larger reversals signal clock skew. Forward delays over 300 seconds indicate
   drift against the sync budget. Use replication timestamps for this check.
4. Count the originating quote in USD cents once for each unpaid ID. A Stripe
   row means settled in full. Orphans, duplicates and slow paid leads never
   increase exposure. This estimates open quoted value, not proven loss.
   Partial settlements, refunds and currency conversion are outside this model.

For n rows and k IDs, grouping takes O(n log(k+1)) time and O(k) state.
Parsing buffers O(n) rows. Scanning four slots per ID takes O(k). Sorted output
and fixed rule order make reports independent of input order. Both clients call
the same Rust library. The browser keeps imported text in memory only.

## Scope

GitHub searches for Stripe reconciliation surfaced payout and bank matching
tools such as sfount/pay-stripe-reconciliation. Searches combining CRM, Stripe
and reconciliation or Rust webhook reconciliation yielded no direct match.
This instrument audits pre-payment handoffs alongside settled payments locally.
