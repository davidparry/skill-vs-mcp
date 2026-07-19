//! Activity Recommender MCP library.
//!
//! The crate is split into small, single-responsibility modules. Business logic
//! lives behind traits (`Clock`, `ActivityRepository`, `DiscountPolicy`,
//! `Recommender`) so that high-level code depends on abstractions rather than
//! concrete implementations (Dependency Inversion). This keeps every unit
//! independently testable and lets the binary wire real implementations while
//! tests inject deterministic doubles.

pub mod age;
pub mod catalog;
pub mod clock;
pub mod discounts;
pub mod eligibility;
pub mod generation;
pub mod model;
pub mod recommend;
pub mod server;
