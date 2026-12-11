#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Side {
    Bid,
    Ask
}

pub type Price = u32;
pub type OrderID = u32;

#[derive(Clone, Debug)]
pub struct LimitOrder {
    order_id: OrderID,
    order_price: Price,
    order_quantity: u32,
    order_side: Side
}

impl LimitOrder {
    pub fn new(order_id: OrderID, order_price: Price, order_quantity: u32, order_side: Side) -> LimitOrder {
        LimitOrder { order_id, order_price, order_quantity, order_side}
    }

    pub fn fill(&mut self, amount: u32) {
        self.order_quantity -= amount; 
    }

    pub fn order_id(&self) -> OrderID {
        self.order_id
    }

    pub fn order_price(&self) -> Price {
        self.order_price
    }

    pub fn order_quantity(&self) -> u32 {
        self.order_quantity
    }

    pub fn order_side(&self) -> Side {
        self.order_side
    }

}

#[cfg(test)]
mod tests {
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
}