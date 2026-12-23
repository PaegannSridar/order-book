#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Side {
    Bid,
    Ask
}

pub enum IncomingOrder {
    Limit (LimitOrder),
    Market (MarketOrder)
}

impl IncomingOrder {
    pub fn order_id(&self) -> OrderID {
        match self {
            Self::Limit(order) => order.order_id(),
            Self::Market(order) => order.order_id()
        }
    }

    pub fn order_quantity(&self) -> u32 {
        match self {
            Self::Limit(order) => order.order_quantity(),
            Self::Market(order) => order.order_quantity()
        }
    }

    pub fn order_side(&self) -> Side {
        match self {
            Self::Limit(order) => order.order_side(),
            Self::Market(order) => order.order_side()
        }
    }

    pub fn crosses(&self, price: Price) -> bool {
        match self {
            Self::Limit(order) => if order.order_side() == Side::Bid {
                order.order_price() >= price
            } else {
                order.order_price() <= price
            }
            Self::Market(_) => true
        }
    }

    pub fn fill(&mut self, amount: u32) {
        match self {
            Self::Limit(order) => order.fill(amount),
            Self::Market(order) => order.fill(amount),
        }
    }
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
        LimitOrder { order_id, order_price, order_quantity, order_side }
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

#[derive(Clone, Debug)]
pub struct MarketOrder {
    order_id: OrderID,
    order_quantity: u32,
    order_side: Side,
}

impl MarketOrder {
    pub fn new(id: OrderID, quantity: u32, side: Side) -> MarketOrder {
        MarketOrder { order_id: id, order_quantity: quantity, order_side: side }
    }

    pub fn fill(&mut self, amount: u32) {
        self.order_quantity -= amount; 
    }

    pub fn order_id(&self) -> OrderID {
        self.order_id
    }

    pub fn order_quantity(&self) -> u32 {
        self.order_quantity
    }

    pub fn order_side(&self) -> Side {
        self.order_side
    }

}
#[cfg(test)]
mod tests;