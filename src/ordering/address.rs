//! PLANTED #4 (entity/value-object misclassification): `Address` is modeled as an
//! entity — it carries an `id` — but the id is never used for lookup or equality.
//! Addresses are compared field-by-field; the type is defined wholly by its
//! attributes and should be a value object.
#[derive(Clone)]
pub struct Address {
    pub id: u64, // never used for lookup or equality (the misclassification)
    pub street: String,
    pub city: String,
    pub postcode: String,
    pub country: String,
}

impl PartialEq for Address {
    fn eq(&self, other: &Self) -> bool {
        // equality by value over all fields — not by id
        self.street == other.street
            && self.city == other.city
            && self.postcode == other.postcode
            && self.country == other.country
    }
}
