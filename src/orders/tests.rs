#[test]
fn check_limit_order_getters() {
    use super::*;
    let order = LimitOrder::new(1,10000, 10, Side::Ask);
    assert_eq!(order.order_id(), 1);
    assert_eq!(order.order_price(), 10000);
    assert_eq!(order.order_quantity(), 10);
    assert_eq!(order.order_side(), Side::Ask);
}

#[test]
fn check_market_order_getters() {
    use super::*;
    let order = MarketOrder::new(1, 50, Side::Bid);
    assert_eq!(order.order_id(), 1);
    assert_eq!(order.order_quantity(), 50);
    assert_eq!(order.order_side(), Side::Bid);
}

#[test]
fn check_incoming_order_crosses() {
    use super::*;
    let order1 = IncomingOrder::Market(MarketOrder::new(1, 50, Side::Bid));
    let order2 = IncomingOrder::Market(MarketOrder::new(2, 10, Side::Ask));
    let order3 = IncomingOrder::Limit(LimitOrder::new(3, 1000, 10, Side::Ask));
    let order4 = IncomingOrder::Limit(LimitOrder::new(4, 1000, 10, Side::Bid));
    assert_eq!(order1.crosses(2000), true);
    assert_eq!(order2.crosses(1500), true);
    assert_eq!(order3.crosses(1000), true);
    assert_eq!(order3.crosses(999), false);
    assert_eq!(order4.crosses(1000), true);
}

#[test]
fn check_incoming_order_fill() {
    use super::*;
    let mut order1 = IncomingOrder::Market(MarketOrder::new(1, 50, Side::Bid));
    let mut order2 = IncomingOrder::Limit(LimitOrder::new(2, 1000, 10, Side::Ask));
    order1.fill(50);
    order2.fill(5);
    assert_eq!(order1.order_quantity(), 0);
    assert_eq!(order2.order_quantity(), 5);
}