#[derive(Copy, Clone, PartialEq, Eq, Debug)]

/// Enum which represents either side of the order book
pub enum Side {
    Bid,
    Ask,
}

pub type Price = u32;
pub type OrderID = u32;

/// Enum which represents any kind of order
pub enum IncomingOrder {
    Limit(LimitOrder),
    Market(MarketOrder),
    Cancel(CancelOrder),
}

// Methods on IncomingOrder
impl IncomingOrder {
    /// Returns the id of the order for all orders
    pub fn order_id(&self) -> OrderID {
        match self {
            Self::Limit(order) => order.order_id(),
            Self::Market(order) => order.order_id(),
            Self::Cancel(order) => order.order_id(),
        }
    }

    /// Returns the quantity for limit orders and market orders
    pub fn order_quantity(&self) -> Option<u32> {
        match self {
            Self::Limit(order) => Some(order.order_quantity()),
            Self::Market(order) => Some(order.order_quantity()),
            Self::Cancel(_) => None,
        }
    }

    /// Returns the order side (bid or ask) for limit orders and market orders
    pub fn order_side(&self) -> Option<Side> {
        match self {
            Self::Limit(order) => Some(order.order_side()),
            Self::Market(order) => Some(order.order_side()),
            Self::Cancel(_) => None,
        }
    }

    /// Returns whether the order crosses the specified price depending on whether it is a bid or ask
    /// A market order always crosses the specified price
    pub fn crosses(&self, price: Price) -> Option<bool> {
        match self {
            Self::Limit(order) => {
                if order.order_side() == Side::Bid {
                    Some(order.order_price() >= price)
                } else {
                    Some(order.order_price() <= price)
                }
            }
            Self::Market(_) => Some(true),
            Self::Cancel(_) => None,
        }
    }

    /// Reduces the order quantity by a specified amount (i.e. the order is filled)
    pub fn fill(&mut self, amount: u32) {
        match self {
            Self::Limit(order) => order.fill(amount),
            Self::Market(order) => order.fill(amount),
            Self::Cancel(_) => (),
        }
    }
}

/// Struct for a limit order which will buy at the price or below (for a bid)
/// and sell at the price or higher for an ask, otherwise it should rest in the order book
#[derive(Clone, Debug)]
pub struct LimitOrder {
    order_id: OrderID,
    order_price: Price,
    order_quantity: u32,
    order_side: Side,
}

impl LimitOrder {
    /// Constructor for LimitOrder
    pub fn new(
        order_id: OrderID,
        order_price: Price,
        order_quantity: u32,
        order_side: Side,
    ) -> LimitOrder {
        LimitOrder {
            order_id,
            order_price,
            order_quantity,
            order_side,
        }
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

/// Struct for a market order which will always buy or sell, regardless of price
/// if orders to execute against exist in the order book
#[derive(Clone, Debug)]
pub struct MarketOrder {
    order_id: OrderID,
    order_quantity: u32,
    order_side: Side,
}

impl MarketOrder {
    /// Constructor for MarketOrder
    pub fn new(id: OrderID, quantity: u32, side: Side) -> MarketOrder {
        MarketOrder {
            order_id: id,
            order_quantity: quantity,
            order_side: side,
        }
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

/// Struct used to send order cancel requests to the order book
pub struct CancelOrder {
    order_id: OrderID,
}

impl CancelOrder {
    /// Constructor for CancelOrder
    pub fn new(id: OrderID) -> CancelOrder {
        CancelOrder { order_id: id }
    }
    pub fn order_id(&self) -> OrderID {
        self.order_id
    }
}
#[cfg(test)]
mod tests;
