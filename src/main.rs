use crate::{book_side::BookSide, orders::{LimitOrder, Side}};

mod orders;
mod book_side;
mod order_book;
fn main() {
    let mut bids_book = BookSide::new(Side::Bid);
    let order1 = LimitOrder::new(1, 100, 10, Side::Bid);
    let order2 = LimitOrder::new(2, 103, 5, Side::Bid);
    bids_book.add_order(order1.order_price(), order1);
    bids_book.add_order(order2.order_price(), order2);
    let mut order3 = LimitOrder::new(3, 101, 10, Side::Ask);
    bids_book.fill_order(&mut order3);
    println!("{:?}", bids_book.book());
}
