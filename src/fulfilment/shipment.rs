#[derive(Clone, PartialEq)]
pub enum ShipmentStatus { Pending, Shipped, Delivered }

// `Shipment` aggregate root (Fulfilment).
//
// PLANTED #6 (missing domain event): `mark_shipped` flips the status
// `Pending -> Shipped` — a real business moment — but raises no `Shipped` event.
// Nothing downstream (billing, notifications, read models) can react to it.
pub struct Shipment {
    pub id: u64,
    pub order_id: u64,
    pub status: ShipmentStatus,
}

impl Shipment {
    pub fn new(id: u64, order_id: u64) -> Self {
        Shipment { id, order_id, status: ShipmentStatus::Pending }
    }

    /// Business moment with no event emitted (the plant).
    pub fn mark_shipped(&mut self) {
        self.status = ShipmentStatus::Shipped;
    }

    pub fn mark_delivered(&mut self) {
        self.status = ShipmentStatus::Delivered;
    }
}
