use crate::book_side::BookSide;
use crate::orders::IncomingOrder::Cancel;
use crate::orders::{
    IncomingOrder::{self, Limit, Market},
    OrderID, Price,
    Side::{self, Ask, Bid},
};
use std::collections::HashMap;
use std::fmt::{self, Display, Formatter};

#[derive(Debug)]
pub struct OrderBook {
    orders: HashMap<OrderID, (Price, Side)>,
    bids: BookSide,
    asks: BookSide,
}

impl OrderBook {
    pub fn new() -> OrderBook {
        OrderBook {
            orders: HashMap::new(),
            bids: BookSide::new(Bid),
            asks: BookSide::new(Ask),
        }
    }

    pub fn add_order(&mut self, mut incoming_order: IncomingOrder) {
        self.match_order(&mut incoming_order);
        match incoming_order {
            Limit(order) => {
                if order.order_quantity() != 0 {
                    self.orders
                        .insert(order.order_id(), (order.order_price(), order.order_side()));
                    if order.order_side() == Bid {
                        self.bids.add_order(order);
                    } else {
                        self.asks.add_order(order);
                    }
                }
            }
            Market(_) => (),
            Cancel(_) => {
                if let Some((price, side)) = self.orders.get(&incoming_order.order_id()) {
                    if *side == Bid {
                        self.bids.remove_by_id(incoming_order.order_id(), *price);
                    } else {
                        self.asks.remove_by_id(incoming_order.order_id(), *price);
                    }
                }
            }
        }
    }

    fn match_order(&mut self, order: &mut IncomingOrder) {
        match order {
            Cancel(_) => (),
            _ => {
                let removed_orders = if order.order_side().unwrap() == Bid {
                    self.asks.fill_order(order)
                } else {
                    self.bids.fill_order(order)
                };
                for removed_order in removed_orders {
                    self.orders.remove(&removed_order.order_id());
                }
            }
        }
    }
}

/// Allow the order book to be displayed clearly
impl Display for OrderBook {
    fn fmt(&self, f: &mut Formatter) -> fmt::Result {
        writeln!(
            f,
            "{:>6} | {:>8} | {:>8} | {:>6}",
            "SIDE", "PRICE", "QUANTITY", "ORDERS"
        )?;
        writeln!(f, "{}", "-".repeat(38))?;

        // Asks from highest to lowest, so the best ask sits just above the spread
        for (price, quantity, count) in self.asks.levels().iter().rev() {
            writeln!(
                f,
                "{:>6} | {:>8} | {:>8} | {:>6}",
                "ASK", price, quantity, count
            )?;
        }

        match (self.bids.best_price(), self.asks.best_price()) {
            (Some(bid), Some(ask)) => writeln!(f, "{:-^38}", format!(" spread {} ", ask - bid))?,
            _ => writeln!(f, "{}", "-".repeat(38))?,
        }
        // Bids from highest to lowest, so the best bid sits just below the spread
        for (price, quantity, count) in self.asks.levels().iter().rev() {
            writeln!(
                f,
                "{:>6} | {:>8} | {:>8} | {:>6}",
                "BID", price, quantity, count
            )?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests;
