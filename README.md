# Order Book

A limit order book and matching engine written in Rust, with price-time priority.

Incoming limit orders are matched against resting orders on the opposite side of the book. Whatever quantity can't be matched rests on the book until another order trades with it.

## Features

- **Limit orders** on both sides of the book (bids and asks)
- **Price-time priority:** the best price trades first, and among orders at the same price the earliest order trades first
- **Partial fills** of both incoming and resting orders
- **Sweeping across price levels:** an aggressive order keeps matching level by level until it is filled or no longer crosses
- **Resting the remainder:** any unfilled quantity is added to the book at the order's limit price
- **Order index:** a lookup from order ID to its price, kept in sync as orders rest and fill
- **Automatic cleanup:** empty price levels are removed, so the best price always points at real liquidity

## Getting started

You need a Rust toolchain installed (see [rustup.rs](https://rustup.rs)).

```sh
git clone https://github.com/PaegannSridar/order-book.git
cd order-book
cargo run
```

Run the tests:

```sh
cargo test
```

## Project structure

| File | Purpose |
|---|---|
| `src/orders.rs` | Order types: `Side`, `LimitOrder`, and the `Price` and `OrderID` type aliases |
| `src/book_side.rs` | `BookSide`: one side of the book. Stores price levels and matches incoming orders against them |
| `src/order_book.rs` | `OrderBook`: holds both sides and the order index, and is the entry point for new orders |
| `src/main.rs` | A small program that drives the order book |

## How matching works

When a new order arrives, `OrderBook` handles it in two phases:

1. **Match.** The order is passed to the opposite side of the book (a bid goes to the asks, an ask goes to the bids). While the order still has quantity left and its price crosses the best opposite price, it fills against the order at the front of the best price level. Resting orders that are completely filled are removed from the book and returned, so `OrderBook` can remove them from the index.
2. **Rest.** If any quantity is left over, the order is added to its own side at its limit price and recorded in the index.

An incoming bid crosses when its price is at or above the best ask. An incoming ask crosses when its price is at or below the best bid.

## Design decisions

**One `BTreeMap` per side.** Each side maps a price to the queue of orders at that price. A `BTreeMap` keeps its keys sorted, so the best price is always at one end: the lowest key for asks and the highest key for bids. Finding it, inserting a level and removing a level are all O(log n) in the number of price levels. A `HashMap` would not work here, because it has no ordering, so finding the next best price after a level empties would mean scanning every level.

**A `VecDeque` per price level.** Orders at the same price form a first-in, first-out queue: new orders join at the back and matching takes from the front. `VecDeque` does both in O(1), whereas removing from the front of a `Vec` shifts every remaining element.

**One `BookSide` type for both sides.** Bids and asks behave identically apart from which end of the map counts as "best" and which way the crossing comparison goes. A single type that knows its own side avoids duplicating the matching logic.

**Integer prices.** Prices are stored as integers (for example, in ticks or the smallest currency unit) instead of floating-point numbers. Floats suffer from rounding errors, which would split what should be one price level into several, and they don't implement the total ordering a `BTreeMap` key needs.

**The index lives in `OrderBook`.** A cancel or modify request arrives with only an order ID, so the index has to answer "where is this order?" without knowing the side in advance. Keeping it in `OrderBook`, next to both sides, means one struct is responsible for keeping the book and the index consistent.

**Private fields on `LimitOrder`.** An order's ID and price must never change while it rests on the book, and its quantity should only go down through fills. Keeping the fields private and exposing a constructor, getters and a `fill` method lets the compiler enforce those rules.