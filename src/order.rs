// rust-order-book/src/order.rs

pub type Price = u64;
pub type Quantity = u64;
pub type OrderId = u64;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Side {
    Bid,
    Ask,
}

#[derive(Debug, Clone)]
pub struct Order {
    pub id: OrderId,
    pub price: Price,
    pub qty: Quantity,
    pub side: Side,
}

/// Trade event emitted by the matching engine when two orders match.
#[derive(Debug)]
pub struct Trade {
    pub price: Price,
    pub quantity: Quantity,
}
