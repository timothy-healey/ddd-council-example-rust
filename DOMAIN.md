# DOMAIN.md

## Product
A small order-fulfilment backend: customers place orders for products; orders are
paid and then fulfilled as shipments. A worked example for Domain-Driven Design.

## Stack
Rust (edition 2021) + diesel (sqlite). Library crate; no running service.

## Bounded contexts
- **Ordering** — placing and pricing orders. A customer assembles line items into an
  order; the order carries its total and payment state. Language: *order, line item,
  customer, address, money, order total, payment.*
- **Fulfilment** — turning a paid order into a delivered shipment. Language: *shipment,
  dispatch, delivery, shipment status.*

## Domain experts
- **Order desk lead** — speaks for *Ordering*. Pricing rules, what an order total must
  equal, when an order may be placed and paid.
- **Fulfilment coordinator** — speaks for *Fulfilment*. How a paid order becomes a
  shipment, the shipment lifecycle, what "shipped" and "delivered" mean.

## Lens
default: tactical · critique · workshop

## Ubiquitous language
order, line item, order total, payment, customer, address, money, shipment, dispatch,
delivery, shipment status.
