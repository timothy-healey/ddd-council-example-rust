use crate::fulfilment::shipment::Shipment;

/// Public surface of the Fulfilment context.
pub fn dispatch(shipment: &mut Shipment) {
    shipment.mark_shipped();
}
