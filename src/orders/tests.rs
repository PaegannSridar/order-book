use super::*;
#[test]
fn check_limit_order_getters() {
    let order = LimitOrder::new(1, 10000, 10, Side::Ask);
    assert_eq!(order.order_id(), 1);
    assert_eq!(order.order_price(), 10000);
    assert_eq!(order.order_quantity(), 10);
    assert_eq!(order.order_side(), Side::Ask);
}

#[test]
fn check_market_order_getters() {
    let order = MarketOrder::new(1, 50, Side::Bid);
    assert_eq!(order.order_id(), 1);
    assert_eq!(order.order_quantity(), 50);
    assert_eq!(order.order_side(), Side::Bid);
}

fn check_cancel_order_getter() {
    let order = CancelOrder::new(1);
    assert_eq!(order.order_id(), 1);
}

#[test]
fn check_incoming_order_crosses() {
    let order1 = IncomingOrder::Market(MarketOrder::new(1, 50, Side::Bid));
    let order2 = IncomingOrder::Market(MarketOrder::new(2, 10, Side::Ask));
    let order3 = IncomingOrder::Limit(LimitOrder::new(3, 1000, 10, Side::Ask));
    let order4 = IncomingOrder::Limit(LimitOrder::new(4, 1000, 10, Side::Bid));
    let order5 = IncomingOrder::Cancel(CancelOrder::new(3));
    assert!(order1.crosses(2000).unwrap());
    assert!(order2.crosses(1500).unwrap());
    assert!(order3.crosses(1000).unwrap());
    assert!(!order3.crosses(999).unwrap());
    assert!(order4.crosses(1000).unwrap());
    assert_eq!(order5.crosses(1000), None);
}

#[test]
fn check_incoming_order_fill() {
    let mut order1 = IncomingOrder::Market(MarketOrder::new(1, 50, Side::Bid));
    let mut order2 = IncomingOrder::Limit(LimitOrder::new(2, 1000, 10, Side::Ask));
    order1.fill(50);
    order2.fill(5);
    assert_eq!(order1.order_quantity().unwrap(), 0);
    assert_eq!(order2.order_quantity().unwrap(), 5);
}
