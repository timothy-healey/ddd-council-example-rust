CREATE TABLE orders (
    id INTEGER PRIMARY KEY,
    total_cents BIGINT NOT NULL,
    payment_state TEXT NOT NULL,
    shipment_status TEXT NOT NULL,
    customer_id BIGINT NOT NULL
);

CREATE TABLE line_items (
    id INTEGER PRIMARY KEY,
    order_id BIGINT NOT NULL,
    product TEXT NOT NULL,
    unit_price_cents BIGINT NOT NULL,
    quantity INTEGER NOT NULL
);
