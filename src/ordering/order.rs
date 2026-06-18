use crate::ordering::line_item::LineItem;
use crate::ordering::customer::Customer;
use crate::ordering::address::Address;

#[derive(Clone, PartialEq)]
pub enum PaymentState { Unpaid, Paid, Refunded }

#[derive(Clone, PartialEq)]
pub enum ShipmentState { NotShipped, Shipped, Delivered }

// `Order` aggregate root.
//
// PLANTED #1 (god aggregate): the root drags in line items, full payment state,
// shipment state, a whole copy of the customer profile, and a billing address — far
// wider than its true invariant (the order total) needs.
//
// PLANTED #2 (leaked invariant): the rule "total_cents == sum of line-item subtotals"
// is enforced only in `OrderService::recalculate` (see repository.rs). The public
// `items`/`total_cents` fields and `add_line_item` let callers change state without
// re-checking, so the invariant leaks out of the aggregate.
pub struct Order {
    pub id: u64,
    pub items: Vec<LineItem>,
    pub total_cents: i64,
    pub payment: PaymentState,
    pub shipment: ShipmentState,
    pub customer: Customer,
    pub billing_address: Address,
}

impl Order {
    /// Mutates items without recomputing `total_cents` — the leak.
    pub fn add_line_item(&mut self, item: LineItem) {
        self.items.push(item);
    }
}
