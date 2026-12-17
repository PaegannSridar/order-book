use super::*;

fn create_test_book(side: Side) -> BookSide {
    let mut book_side = BookSide::new(side);
    let order1 = LimitOrder::new(1, 100, 10, side);
    let order2 = LimitOrder::new(2, 103, 5, side);
    let order3 = LimitOrder::new(3, 100, 20, side);
    let order4 = LimitOrder::new(4, 101, 20, side);
    let orders = [order1, order2, order3, order4];
    for order in orders {
        book_side.add_order(order);
    }
    book_side
}



#[test]
fn check_add_order() {
    let bids_book = create_test_book(Side::Bid);
    assert_eq!(bids_book.book.keys().copied().collect::<Vec<Price>>(), vec![100, 101, 103]);
    assert_eq!(bids_book.book.get(&100).unwrap().iter().map(|x| x.order_id()).collect::<Vec<OrderID>>(), vec![1,3]);
}
#[test]
fn check_best_bid() {
    let bids_book = create_test_book(Side::Bid);
    assert_eq!(bids_book.best_price(), Some(103));
}

#[test]
fn check_best_ask() {
    let asks_book = create_test_book(Side::Ask);
    assert_eq!(asks_book.best_price(), Some(100));
}

#[test]
fn check_remove_order() {
    let mut asks_book = create_test_book(Side::Ask);
    assert_eq!(asks_book.remove_order(100).unwrap().order_id(), 1);
    assert_eq!(asks_book.book.get(&100).unwrap().iter().map(|x| x.order_id()).collect::<Vec<OrderID>>(), vec![3]);
    assert_eq!(asks_book.remove_order(101).unwrap().order_id(), 4);
    assert_eq!(asks_book.remove_order(100).unwrap().order_id(), 3);
    assert!(asks_book.book.get(&100).is_none());
}

#[test]
fn check_crosses_price() {
    let asks_book = create_test_book(Side::Ask);
    let bid1 = LimitOrder::new(5, 101, 10, Side::Bid);
    let bid2 = LimitOrder::new(6, 99, 10, Side::Bid);
    assert!(asks_book.crosses_best_price(&bid1));
    assert!(!asks_book.crosses_best_price(&bid2));
}

#[test]
fn check_fill_order() {
    let mut asks_book = create_test_book(Side::Ask);
    let mut bid1 = LimitOrder::new(5, 102, 15, Side::Bid);
    let mut bid2 = LimitOrder::new(6, 102, 50, Side::Bid);
    asks_book.fill_order(&mut bid1);
    assert_eq!(asks_book.book.get(&100).unwrap().iter().map(|x| x.order_id()).collect::<Vec<OrderID>>(), vec![3]);
    assert_eq!(asks_book.book.get(&100).unwrap().get(0).unwrap().order_quantity(), 15);
    asks_book.fill_order(&mut bid2);
    assert_eq!(asks_book.best_price().unwrap(), 103);
    assert_eq!(bid2.order_quantity(), 15);
}
