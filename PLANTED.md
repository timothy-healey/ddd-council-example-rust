# PLANTED.md — answer key (NOT council input)

The nine deliberately planted anti-patterns in this crate, with the council signal each
should trip and the verb that owns it. The council never reads this file; it is the golden
manifest for regression and the token-usage analytics benchmark. Signal names are taken
verbatim from the council's `reference/signals.md`.

| # | Signal (verbatim) | Section | Verb / detector | Location |
|---|---|---|---|---|
| 1 | god aggregate | §D | aggregate | `src/ordering/order.rs` — `Order` holds items, payment, shipment, customer, billing address |
| 2 | leaked invariant | §D | aggregate | `src/ordering/order.rs` `add_line_item` + public `items`/`total_cents` bypass the invariant home `OrderService::recalculate` (`src/ordering/repository.rs`) |
| 3 | anaemic domain model | §D | aggregate | `src/ordering/customer.rs` — `Customer` getters/setters + `CustomerService` |
| 4 | entity/value-object misclassification | §D | entities | `src/ordering/address.rs` — `Address` has unused `id`, equality by value |
| 5 | primitive obsession at the boundary | §C | entities | `src/ordering/api.rs` — `place_order(email: String, amount_cents: i64, currency: String, …)` |
| 6 | missing domain events | §D | events | `src/fulfilment/shipment.rs` — `mark_shipped` flips status, raises nothing |
| 7 | repository-per-entity | §D | repositories | `src/ordering/repository.rs` — `LineItemRepository` persists an inside-aggregate child |
| 8 | domain logic in the application/service layer (persistence seam) | §D | repositories | `src/ordering/repository.rs` — `OrderService::find_high_value_order_ids` buries the rule in a query |
| 9 | accidental shared kernel | §B | detector / Track B | `src/schema.rs` + `src/fulfilment/repository.rs` — both contexts write `orders.shipment_status` |

**Honest limit:** validates *"does the verb fire on the canonical pattern"*, not *"is the
verb good on ambiguous code"*. Plant patterns; don't teach to the test.
