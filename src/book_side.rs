use std::collections::{BTreeMap, VecDeque};
use crate::orders::{Side::{self, Bid, Ask}, LimitOrder, Price, OrderID};

#[derive(Debug)]
pub struct BookSide {
    side: Side,
    book: BTreeMap<Price, VecDeque<LimitOrder>>
}

impl BookSide {
    pub fn new(side: Side) -> BookSide {
        BookSide { side, book: BTreeMap::new() }
    }

    pub fn remove_order(&mut self, price: Price) -> Option<LimitOrder> {
        let mut price_level: Option<&mut VecDeque<LimitOrder>> = self.book.get_mut(&price);
        let removed_order = price_level.as_deref_mut().and_then(VecDeque::pop_front);
        if price_level.is_some_and(|x| x.is_empty()) {
            self.book.remove(&price);
        }
        removed_order
    }

    pub fn add_order(&mut self, order:LimitOrder) {
        let price = order.order_price();
        if let Some(price_level) = self.book.get_mut(&price) {
            price_level.push_back(order);
        } else {
            self.book.insert(price, VecDeque::from([order]));
        }
    }

    pub fn side(&self) -> Side {
        self.side
    }

    pub fn book(&self) -> BTreeMap<Price, VecDeque<LimitOrder>> {
        self.book.clone()
    }

    pub fn price_level(&mut self, price: Price) -> Option<&mut VecDeque<LimitOrder>> {
        self.book.get_mut(&price)
    }

    pub fn fill_order(&mut self, order: &mut LimitOrder) -> Vec<LimitOrder> {
        let mut removed_orders = vec![];
        while self.crosses_best_price(order) && order.order_quantity() != 0 {
            let best_price = self.best_price().unwrap();
            let first_order = self.book.get_mut(&best_price).unwrap().front_mut().unwrap();
            if order.order_quantity() >= first_order.order_quantity() {
                order.fill(first_order.order_quantity());
                removed_orders.push(self.remove_order(best_price).unwrap());
            } else {
                let temp_quantity = order.order_quantity();
                first_order.fill(temp_quantity);
                order.fill(temp_quantity);
            }
        }
        removed_orders
    }

    fn crosses_best_price(&self, order: &LimitOrder) -> bool {
        let best_price = self.best_price();
        if order.order_side() == Bid {
            best_price.is_some_and(|x| order.order_price() >= x)
        } else {
            best_price.is_some_and(|x| order.order_price() <= x)
        }
    }

    pub fn best_price(&self) -> Option<Price> {
        if self.side == Ask {
            self.book.first_key_value().map(|x| *x.0)
        } else {
            self.book.last_key_value().map(|x| *x.0)
        }
    }
}

#[cfg(test)]
mod tests;