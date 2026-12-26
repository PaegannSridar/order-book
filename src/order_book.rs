use std::collections::HashMap;
use crate::orders::{IncomingOrder::{self, Limit, Market}, OrderID, Price, Side::{Ask, Bid}};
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

    pub fn add_order(&mut self, mut incoming_order: IncomingOrder) {
        self.match_order(&mut incoming_order);
        match incoming_order {
            Limit (order) => {
                if order.order_quantity() != 0 {
                    self.orders.insert(order.order_id(), order.order_price());
                    if order.order_side() == Bid {
                        self.bids.add_order(order.clone());
                    } else {
                        self.asks.add_order(order.clone());
                    }
                }
            }
            Market (_) => ()
        }
    }

    fn match_order(&mut self, mut order: &mut IncomingOrder) {
        let removed_orders = 
        if order.order_side() == Bid {
            self.asks.fill_order(&mut order)
        } else {
            self.bids.fill_order(&mut order)
        };
        for removed_order in removed_orders {
            self.orders.remove(&removed_order.order_id());
        }
    }
}

#[cfg(test)]
mod tests;