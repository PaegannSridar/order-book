use super::*;
use crate::orders::{LimitOrder, MarketOrder};

fn create_order_book() -> OrderBook {
    let mut order_book = OrderBook::new();
    let order1 = IncomingOrder::Limit(LimitOrder::new(1, 100, 10, Ask));
    let order2 = IncomingOrder::Limit(LimitOrder::new(2, 103, 5, Ask));
    let order3 = IncomingOrder::Limit(LimitOrder::new(3, 100, 20, Ask));
    let order4 = IncomingOrder::Limit(LimitOrder::new(4, 101, 20, Ask));
    let orders1 = [order1, order2, order3, order4];
    for order in orders1 {
        order_book.add_order(order);
    }
    let order5 = IncomingOrder::Limit(LimitOrder::new(5, 99, 10, Bid));
    let order6 = IncomingOrder::Limit(LimitOrder::new(6, 96, 5, Bid));
    let order7 = IncomingOrder::Limit(LimitOrder::new(7, 99, 20, Bid));
    let order8 = IncomingOrder::Limit(LimitOrder::new(8, 98, 20, Bid));
    let orders2 = [order5, order6, order7, order8];
    for order in orders2 {
        order_book.add_order(order);
    }
    order_book
}

#[test]
fn check_add_order1() {
    let mut order_book = create_order_book();
    let mut ids = order_book.orders.keys().copied().collect::<Vec<OrderID>>();
    ids.sort();
    assert_eq!(ids, vec![1,2,3,4,5,6,7,8]);
    let bid1 = IncomingOrder::Limit(LimitOrder::new(9,100,5,Bid));
    order_book.add_order(bid1);
    assert_eq!(order_book.asks.price_level(100).unwrap().front_mut().unwrap().order_quantity(), 5);
    let ask1 = IncomingOrder::Limit(LimitOrder::new(10, 99, 30, Ask));
    order_book.add_order(ask1);
    assert_eq!(order_book.bids.best_price().unwrap(), 98);
    let bid2 = IncomingOrder::Limit(LimitOrder::new(11, 102, 50, Bid));
    order_book.add_order(bid2);
    ids = order_book.orders.keys().copied().collect::<Vec<OrderID>>();
    ids.sort();
    assert_eq!(ids, vec![2,6,8,11]);
}

#[test]
fn check_add_order2() {
    let mut order_book = create_order_book();
    let bid1 = IncomingOrder::Market(MarketOrder::new(9, 20, Bid));
    order_book.add_order(bid1);
    let mut ids = order_book.orders.keys().copied().collect::<Vec<OrderID>>();
    ids.sort();
    assert_eq!(ids, vec![2,3,4,5,6,7,8]);
    assert_eq!(order_book.asks.price_level(100).unwrap().front_mut().unwrap().order_quantity(), 10);
    let ask1 = IncomingOrder::Market(MarketOrder::new(10, 30, Ask));
    order_book.add_order(ask1);
    assert_eq!(order_book.bids.best_price().unwrap(), 98);
    let ask2 = IncomingOrder::Market(MarketOrder::new(11, 30, Ask));
    order_book.add_order(ask2);
    ids = order_book.orders.keys().copied().collect::<Vec<OrderID>>();
    ids.sort();
    assert_eq!(order_book.bids.best_price(), None);
    assert_eq!(ids, vec![2,3,4]);
}