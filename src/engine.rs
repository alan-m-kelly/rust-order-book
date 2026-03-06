// rust-order-book/src/engine.rs

use crate::order::Order;
use crate::orderbook::OrderBook;
use tokio::sync::mpsc;

pub struct MatchingEngine {
    book: OrderBook,
}

impl Default for MatchingEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl MatchingEngine {
    pub fn new() -> Self {
        Self {
            book: OrderBook::new(),
        }
    }

    pub async fn run(mut self, mut rx: mpsc::Receiver<Order>) {
        while let Some(order) = rx.recv().await {
            self.book.add_order(order);
            let trades = self.book.match_orders();

            for trade in trades {
                println!("Trade executed: {trade:?}");
            }
        }

        println!("Engine stopped");
    }
}
