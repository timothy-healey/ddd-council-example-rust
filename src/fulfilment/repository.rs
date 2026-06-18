use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use crate::schema::orders;

// PLANTED #9 (shared-table accidental kernel, Fulfilment half): the Fulfilment context
// writes `orders.shipment_status` directly — reaching into the Ordering context's
// `orders` table rather than owning its own shipment store. Two contexts, one table, no
// agreement.
pub struct ShipmentRepository;

impl ShipmentRepository {
    pub fn mark_shipped(conn: &mut SqliteConnection, order_id: i64) -> QueryResult<usize> {
        diesel::update(orders::table.find(order_id))
            .set(orders::shipment_status.eq("Shipped"))
            .execute(conn)
    }
}
