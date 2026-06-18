//! diesel schema.

// PLANTED #9 (shared-table accidental kernel): the `orders` table — and specifically
// its `shipment_status` column — is read/written by BOTH the Ordering context
// (OrderRepository) and the Fulfilment context (ShipmentRepository), with no declared
// shared-kernel agreement. The two contexts are coupled through one table, invisible to
// the import graph (this is the substrate Track B's schema-aware detector will catch).
diesel::table! {
    orders (id) {
        id -> BigInt,
        total_cents -> BigInt,
        payment_state -> Text,
        shipment_status -> Text,
        customer_id -> BigInt,
    }
}

diesel::table! {
    line_items (id) {
        id -> BigInt,
        order_id -> BigInt,
        product -> Text,
        unit_price_cents -> BigInt,
        quantity -> Integer,
    }
}
