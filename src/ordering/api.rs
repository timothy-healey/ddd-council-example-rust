use crate::ordering::order::Order;

// PLANTED #5 (primitive obsession at the boundary): `customer_email`, `amount_cents`,
// and `currency` cross the public surface as bare `String`/`i64`/`String` where
// `Email` and `Money` value objects belong.
pub fn place_order(
    customer_email: String,
    amount_cents: i64,
    currency: String,
    order: Order,
) -> u64 {
    let _ = (customer_email, amount_cents, currency);
    order.id
}
