use crate::ordering::address::Address;

// PLANTED #3 (anaemic domain model): `Customer` is public fields + getters/setters
// with no behaviour; the rule that should live on it (awarding loyalty points) is
// stranded in `CustomerService`.
#[derive(Clone)]
pub struct Customer {
    pub id: u64,
    pub name: String,
    pub email: String,
    pub shipping_address: Address,
    pub loyalty_points: u32,
}

impl Customer {
    pub fn name(&self) -> &str { &self.name }
    pub fn set_name(&mut self, name: String) { self.name = name; }
    pub fn email(&self) -> &str { &self.email }
    pub fn set_email(&mut self, email: String) { self.email = email; }
    pub fn loyalty_points(&self) -> u32 { self.loyalty_points }
    pub fn set_loyalty_points(&mut self, points: u32) { self.loyalty_points = points; }
}

/// The behaviour that should be a method on `Customer` lives here instead.
pub struct CustomerService;

impl CustomerService {
    pub fn award_loyalty_points(&self, customer: &mut Customer, order_total_cents: i64) {
        let earned = (order_total_cents / 100) as u32; // 1 point per currency unit
        customer.set_loyalty_points(customer.loyalty_points() + earned);
    }
}
