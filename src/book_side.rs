use crate::orders::{
    IncomingOrder, LimitOrder, OrderID, Price,
    Side::{self, Ask},
};
use std::collections::{BTreeMap, VecDeque};

// Struct to represent a single side of the order book
#[derive(Debug)]
pub struct BookSide {
    side: Side,
    book: BTreeMap<Price, VecDeque<LimitOrder>>,
}

impl BookSide {
    pub fn new(side: Side) -> BookSide {
        BookSide {
            side,
            book: BTreeMap::new(),
        }
    }

    pub fn remove_order(&mut self, price: Price) -> Option<LimitOrder> {
        let mut price_level = self.book.get_mut(&price);
        let removed_order = price_level.as_deref_mut().and_then(VecDeque::pop_front);
        if price_level.is_some_and(|x| x.is_empty()) {
            self.book.remove(&price);
        }
        removed_order
    }

    pub fn remove_by_id(&mut self, id: OrderID, price: Price) {
        let price_level = self.book.get_mut(&price).unwrap();
        let mut i = 0;
        while i < price_level.len() {
            if price_level.get(i).unwrap().order_id() == id {
                price_level.remove(i);
                break;
            } else {
                i += 1;
            }
        }
    }

    pub fn add_order(&mut self, order: LimitOrder) {
        let price = order.order_price();
        if let Some(price_level) = self.book.get_mut(&price) {
            price_level.push_back(order);
        } else {
            self.book.insert(price, VecDeque::from([order]));
        }
    }

    pub fn price_level(&mut self, price: Price) -> Option<&mut VecDeque<LimitOrder>> {
        self.book.get_mut(&price)
    }

    pub fn fill_order(&mut self, order: &mut IncomingOrder) -> Vec<LimitOrder> {
        let mut removed_orders = vec![];
        while self.crosses_best_price(order) && order.order_quantity().unwrap() != 0 {
            let best_price = self.best_price().unwrap();
            let first_order = self.book.get_mut(&best_price).unwrap().front_mut().unwrap();
            if order.order_quantity().unwrap() >= first_order.order_quantity() {
                order.fill(first_order.order_quantity());
                removed_orders.push(self.remove_order(best_price).unwrap());
            } else {
                let temp_quantity = order.order_quantity().unwrap();
                first_order.fill(temp_quantity);
                order.fill(temp_quantity);
            }
        }
        removed_orders
    }

    fn crosses_best_price(&self, incoming_order: &IncomingOrder) -> bool {
        self.best_price()
            .is_some_and(|price| incoming_order.crosses(price).unwrap())
    }

    pub fn best_price(&self) -> Option<Price> {
        if self.side == Ask {
            self.book.first_key_value().map(|x| *x.0)
        } else {
            self.book.last_key_value().map(|x| *x.0)
        }
    }

    /// Each price level on this side, from lowest to highest price,
    /// as (price, total quantity, number of orders).
    pub fn levels(&self) -> Vec<(Price, u32, usize)> {
        self.book
            .iter()
            .map(|(price, queue)| {
                let total_quantity = queue.iter().map(|order| order.order_quantity()).sum();
                (*price, total_quantity, queue.len())
            })
            .collect()
    }
}

#[cfg(test)]
mod tests;
