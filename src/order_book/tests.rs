use crate::order_book;

use super::*;

fn create_order_book() -> OrderBook {
    let mut order_book = OrderBook::new();
    let order1 = LimitOrder::new(1, 100, 10, Ask);
    let order2 = LimitOrder::new(2, 103, 5, Ask);
    let order3 = LimitOrder::new(3, 100, 20, Ask);
    let order4 = LimitOrder::new(4, 101, 20, Ask);
    let orders1 = [order1, order2, order3, order4];
    for order in orders1 {
        order_book.add_order(order);
    }
    let order5 = LimitOrder::new(5, 99, 10, Bid);
    let order6 = LimitOrder::new(6, 96, 5, Bid);
    let order7 = LimitOrder::new(7, 99, 20, Bid);
    let order8 = LimitOrder::new(8, 98, 20, Bid);
    let orders2 = [order5, order6, order7, order8];
    for order in orders2 {
        order_book.add_order(order);
    }
    order_book
}

#[test]
fn check_add_order() {
    let mut order_book = create_order_book();
    let mut ids = order_book.orders.keys().copied().collect::<Vec<OrderID>>();
    ids.sort();
    assert_eq!(ids, vec![1,2,3,4,5,6,7,8]);
    let bid1 = LimitOrder::new(9,100,5,Bid);
    order_book.add_order(bid1);
    assert_eq!(order_book.asks.price_level(100).unwrap().front_mut().unwrap().order_quantity(), 5);
    let ask1 = LimitOrder::new(10, 99, 30, Ask);
    order_book.add_order(ask1);
    assert_eq!(order_book.bids.best_price().unwrap(), 98);
    let bid2 = LimitOrder::new(11, 102, 50, Bid);
    order_book.add_order(bid2);
    ids = order_book.orders.keys().copied().collect::<Vec<OrderID>>();
    ids.sort();
    println!("{:?}", ids);
    assert_eq!(ids, vec![2,6,8,11]);
}