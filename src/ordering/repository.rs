use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use crate::schema::{orders, line_items};
use crate::ordering::order::Order;

/// Repository for the Order aggregate root (the correct one).
pub struct OrderRepository;

impl OrderRepository {
    pub fn shipment_status(conn: &mut SqliteConnection, order_id: i64) -> QueryResult<String> {
        orders::table
            .find(order_id)
            .select(orders::shipment_status)
            .first(conn)
    }
}

// PLANTED #7 (repository-per-entity): `LineItem` lives *inside* the `Order` aggregate,
// but here it gets its own repository that loads and saves line items directly,
// bypassing the root — so the order's total invariant can be violated behind its back.
pub struct LineItemRepository;

impl LineItemRepository {
    pub fn save(conn: &mut SqliteConnection, order_id: i64, product: &str, unit_price_cents: i64, quantity: i32) -> QueryResult<usize> {
        diesel::insert_into(line_items::table)
            .values((
                line_items::order_id.eq(order_id),
                line_items::product.eq(product),
                line_items::unit_price_cents.eq(unit_price_cents),
                line_items::quantity.eq(quantity),
            ))
            .execute(conn)
    }
}

// PLANTED #8 (domain logic in the service/persistence layer): the "high-value order"
// business rule (total over 500.00) is embedded in a diesel query here instead of being
// a named concept on the Order aggregate.
pub struct OrderService;

impl OrderService {
    /// The order-total invariant lives here (the home referenced by PLANTED #2):
    /// callers must call this after changing items. `Order::add_line_item` does not —
    /// so the invariant leaks out of the aggregate.
    pub fn recalculate(&self, order: &mut Order) {
        order.total_cents = order.items.iter().map(|i| i.subtotal_cents()).sum();
    }

    pub fn find_high_value_order_ids(conn: &mut SqliteConnection) -> QueryResult<Vec<i64>> {
        orders::table
            .filter(orders::total_cents.gt(50_000)) // domain rule buried in the query
            .select(orders::id)
            .load(conn)
    }
}
