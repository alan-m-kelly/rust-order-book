// rust-order-book/src/orderbook.rs

/// Simple price-time priority limit order book.
/// BTreeMap ensures price levels remain sorted
/// VecDeque provides O(1) FIFO operations for price-time priority
use std::collections::{BTreeMap, HashMap, VecDeque};

use crate::order::{Order, Price, Side, Trade};

pub struct OrderBook {
    bids: BTreeMap<Price, VecDeque<Order>>,
    asks: BTreeMap<Price, VecDeque<Order>>,
    order_index: HashMap<u64, (Side, Price)>, // id → price level
}

impl Default for OrderBook {
    fn default() -> Self {
        Self::new()
    }
}

impl OrderBook {
    pub fn new() -> Self {
        Self {
            bids: BTreeMap::new(),
            asks: BTreeMap::new(),
            order_index: HashMap::new(),
        }
    }

    pub fn add_order(&mut self, order: Order) {
        self.order_index.insert(order.id, (order.side, order.price));
        match order.side {
            Side::Bid => {
                self.bids.entry(order.price).or_default().push_back(order);
            }
            Side::Ask => {
                self.asks.entry(order.price).or_default().push_back(order);
            }
        }
    }

    pub fn match_orders(&mut self) -> Vec<Trade> {
        let mut trades = Vec::new();

        while let (Some(best_bid), Some(best_ask)) = (self.best_bid_price(), self.best_ask_price())
        {
            if best_bid < best_ask {
                break;
            }

            let bid_queue = self.bids.get_mut(&best_bid).unwrap();
            let ask_queue = self.asks.get_mut(&best_ask).unwrap();

            let mut bid = bid_queue.pop_front().unwrap();
            let mut ask = ask_queue.pop_front().unwrap();

            self.order_index.remove(&bid.id);
            self.order_index.remove(&ask.id);

            let traded = bid.qty.min(ask.qty);

            bid.qty -= traded;
            ask.qty -= traded;

            trades.push(Trade {
                price: best_ask,
                quantity: traded,
            });

            if bid.qty > 0 {
                self.order_index.insert(bid.id, (Side::Bid, bid.price));
                bid_queue.push_front(bid);
            }

            if ask.qty > 0 {
                self.order_index.insert(ask.id, (Side::Ask, ask.price));
                ask_queue.push_front(ask);
            }

            if bid_queue.is_empty() {
                self.bids.remove(&best_bid);
            }

            if ask_queue.is_empty() {
                self.asks.remove(&best_ask);
            }
        }

        trades
    }

    /// Cancels an existing order by ID.
    /// Uses an index for efficient lookup without scanning the entire book.
    pub fn cancel_order(&mut self, id: u64) -> bool {
        let (side, price) = match self.order_index.remove(&id) {
            Some(v) => v,
            None => return false,
        };

        let book = match side {
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        };

        if let Some(queue) = book.get_mut(&price) {
            queue.retain(|o| o.id != id);

            if queue.is_empty() {
                book.remove(&price);
            }

            return true;
        }

        false
    }

    pub fn depth(&self) -> (usize, usize) {
        (self.bids.len(), self.asks.len())
    }

    pub fn spread(&self) -> Option<Price> {
        match (self.best_bid(), self.best_ask()) {
            (Some(bid), Some(ask)) => Some(ask - bid),
            _ => None,
        }
    }

    pub fn best_bid(&self) -> Option<Price> {
        self.best_bid_price()
    }

    pub fn best_ask(&self) -> Option<Price> {
        self.best_ask_price()
    }

    #[inline]
    fn best_bid_price(&self) -> Option<Price> {
        self.bids.keys().next_back().copied()
    }

    #[inline]
    fn best_ask_price(&self) -> Option<Price> {
        self.asks.keys().next().copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::order::{Order, Side};

    #[test]
    fn best_prices_update_correctly() {
        let mut book = OrderBook::new();

        book.add_order(Order {
            id: 1,
            price: 100,
            qty: 10,
            side: Side::Bid,
        });
        book.add_order(Order {
            id: 2,
            price: 105,
            qty: 10,
            side: Side::Bid,
        });

        assert_eq!(book.best_bid(), Some(105));
    }
}
