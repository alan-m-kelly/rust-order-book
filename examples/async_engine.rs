// rust-order-book/examples/async_engine.rs

use rust_order_book::engine::MatchingEngine;
use rust_order_book::order::{Order, Side};
use tokio::sync::mpsc;

pub async fn send_orders(tx: mpsc::Sender<Order>) {
    let orders = vec![
        Order {
            id: 1,
            price: 100,
            qty: 10,
            side: Side::Bid,
        },
        Order {
            id: 2,
            price: 100,
            qty: 10,
            side: Side::Ask,
        },
    ];

    for order in orders {
        tx.send(order).await.unwrap();
    }
}

#[tokio::main]
async fn main() {
    let (tx, rx) = mpsc::channel(1024);

    let engine = MatchingEngine::new();

    let engine_task = tokio::spawn(async move {
        engine.run(rx).await;
    });

    send_orders(tx.clone()).await;

    drop(tx); // close channel

    engine_task.await.unwrap();
}
