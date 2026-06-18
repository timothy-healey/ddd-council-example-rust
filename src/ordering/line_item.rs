#[derive(Clone)]
pub struct LineItem {
    pub id: u64,
    pub product: String,
    pub unit_price_cents: i64,
    pub quantity: u32,
}

impl LineItem {
    pub fn subtotal_cents(&self) -> i64 {
        self.unit_price_cents * self.quantity as i64
    }
}
