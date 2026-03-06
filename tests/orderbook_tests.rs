// rust-order-book/tests/orderbook_tests.rs

use rust_order_book::order::{Order, Side};
use rust_order_book::orderbook::OrderBook;

fn bid(id: u64, price: u64, qty: u64) -> Order {
    Order {
        id,
        price,
        qty,
        side: Side::Bid,
    }
}

fn ask(id: u64, price: u64, qty: u64) -> Order {
    Order {
        id,
        price,
        qty,
        side: Side::Ask,
    }
}

#[test]
fn empty_book_has_no_prices() {
    let book = OrderBook::new();

    assert_eq!(book.best_bid(), None);
    assert_eq!(book.best_ask(), None);
}

#[test]
fn matching_generates_trade() {
    let mut book = OrderBook::new();

    book.add_order(bid(1, 100, 10));
    book.add_order(ask(2, 100, 10));

    let trades = book.match_orders();

    assert_eq!(trades.len(), 1);
    assert_eq!(book.best_bid(), None);
    assert_eq!(book.best_ask(), None);
}

#[test]
fn partial_fill_leaves_remaining_order() {
    let mut book = OrderBook::new();

    book.add_order(bid(1, 100, 20));
    book.add_order(ask(2, 100, 10));

    let trades = book.match_orders();

    assert_eq!(trades.len(), 1);
    assert_eq!(book.best_bid(), Some(100));
    assert_eq!(book.best_ask(), None);
}

#[test]
fn cancel_order_removes_it_from_book() {
    let mut book = OrderBook::new();

    book.add_order(bid(1, 100, 10));

    assert!(book.cancel_order(1));
    assert_eq!(book.best_bid(), None);
}
