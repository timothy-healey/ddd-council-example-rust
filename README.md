# order-fulfilment — the ddd-council planted-pattern exemplar

A deliberately flawed order-fulfilment backend the [ddd-council](https://github.com/timothy-healey/ddd-council)
is run on, to confirm each tactical verb fires on the pattern it owns.

- The flaws are **planted on purpose**. The answer key is `PLANTED.md`.
- `DOMAIN.md` states the domain *as intended* and never names the planted flaws — the
  council reads it as operator intent.
- The crate `cargo check`s; it is read and parsed, not executed.

**Honest limit:** this validates *"does the verb fire on the canonical pattern"*, **not**
*"is the verb good on ambiguous code"*. Plant patterns; don't teach to the test.
