use std::collections::{BTreeMap, HashMap, VecDeque};
use crate::orders::{Side::{self, Ask, Bid}, LimitOrder, Price, OrderID};
use crate::book_side::BookSide;

#[derive(Debug)]
struct OrderBook {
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
            if order.order_side() == Bid {
                self.orders.insert(order.order_id(), order.order_price());
                self.bids.add_order(order.order_price(), order);
            } else {
                self.orders.insert(order.order_id(), order.order_price());
                self.asks.add_order(order.order_price(), order);
            }
        }
    }

    /*pub fn match_order(&mut self, order: &mut LimitOrder) {
        if order.order_side() == Bid {
            if let Some(best_ask) = self.asks.best_price() {
                while order.order_price() >= best_ask {
                    if let Some(price_level) = self.asks.book.get(order.order_price()) {
                        first
                        if order.order_quantity() > price_level
                    }
                }   
            }
        }
    }*/
    fn match_order(&mut self, order: &mut LimitOrder) {todo!()}
}

/*if order.order_side() == Bid {
            if let Some(best_ask) = self.asks.best_price() {
                if order.order_price() >= best_ask {
                    self.match_order();
                } else {
                    self.orders.insert(order.order_id(), order.order_price());
                    self.bids.add_order(order.order_price(), order);
                }
            } else {
                self.orders.insert(order.order_id(), order.order_price());
                self.bids.add_order(order.order_price(), order);
            }
        } else {
            if let Some(best_bid) = self.bids.best_price() {
                if order.order_price() <= best_bid {
                    self.match_order();
                } else {
                    self.asks.add_order(order.order_price(), order);
                    self.orders.insert(order.order_id(), order.order_price());
                }
            } else {
                self.asks.add_order(order.order_price(), order);
                self.orders.insert(order.order_id(), order.order_price());
            }
        } */