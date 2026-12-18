//! Local Rust preview; no AnTT proof checking.
#[path = "../src/pool.rt"]
mod pool;
pub use pool::{Error, SCALE, Swap, burn, mint, swap};
mod invariant {
    pub fn growth(before: u128, after: u128) -> u128 {
        after - before
    }
}
