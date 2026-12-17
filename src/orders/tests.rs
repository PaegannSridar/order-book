#[test]
fn check_getters() {
    use super::*;
    let order = LimitOrder::new(1,10000, 10, Side::Ask);
    assert_eq!(order.order_id(), 1);
    assert_eq!(order.order_price(), 10000);
    assert_eq!(order.order_quantity(), 10);
    assert_eq!(order.order_side(), Side::Ask);
}
#[test]
fn check_fill() {
    use super::*;
    let mut order = LimitOrder::new(1,10001, 34, Side::Ask);
    order.fill(12);
    assert_eq!(order.order_quantity(), 22);
}
