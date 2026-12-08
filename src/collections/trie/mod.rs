//! Branded Radix Trie implementation.
//!
//! A high-performance radix trie (prefix tree) optimized for branded usage.
//! It uses `BrandedVec` as a node arena to ensure cache locality and
//! supports safe interior mutability via `GhostToken`.

pub mod active;
pub mod iter;
pub mod map;
pub mod node;
pub mod set;

pub use active::{ActiveRadixTrieMap, ActivateRadixTrieMap, ActiveRadixTrieSet, ActivateRadixTrieSet};
pub use map::BrandedRadixTrieMap;
pub use set::BrandedRadixTrieSet;
