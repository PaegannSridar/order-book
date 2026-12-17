use std::collections::{BTreeMap, HashMap, VecDeque};
use crate::orders::{Side::{self, Ask, Bid}, LimitOrder, Price, OrderID};
use crate::book_side::BookSide;

#[derive(Debug)]
pub struct OrderBook {
    orders: HashMap<OrderID, Price>,
    bids: BookSide,
    asks: BookSide
}

impl OrderBook {
    pub fn new() -> OrderBook {
        OrderBook { orders: HashMap::new(), bids: BookSide::new(Bid), asks: BookSide::new(Ask) }
    }

    pub fn add_order(&mut self, mut order: LimitOrder) {
        self.match_order(&mut order);
        if order.order_quantity() != 0 {
            self.orders.insert(order.order_id(), order.order_price());
            if order.order_side() == Bid {
                self.bids.add_order(order);
            } else {
                self.asks.add_order(order);
            }
        }
    }

    fn match_order(&mut self, order: &mut LimitOrder) {
        let removed_orders = 
        if order.order_side() == Bid {
            self.asks.fill_order(order)
        } else {
                self.bids.fill_order(order)
            };
        for removed_order in removed_orders {
                self.orders.remove(&removed_order.order_id());
            }
    }
}

#[cfg(test)]
mod tests;