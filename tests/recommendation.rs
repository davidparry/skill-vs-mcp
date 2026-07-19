//! Integration tests: drive the crate through its public API only, exercising
//! the full engine wiring end to end. Module-private helpers are covered by the
//! inline `#[cfg(test)]` unit tests instead.

use activity_recommender_mcp::catalog::StaticCatalog;
use activity_recommender_mcp::clock::FixedClock;
use activity_recommender_mcp::discounts::StandardDiscountPolicy;
use activity_recommender_mcp::model::{AgeBand, Generation, RecommendationRequest};
use activity_recommender_mcp::recommend::{RecommendationEngine, Recommender};
use chrono::NaiveDate;

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

/// The canonical benchmark scenario, wired exactly as the binary wires it but
/// with a fixed clock so the expected output is stable.
fn engine(today: NaiveDate) -> RecommendationEngine<FixedClock, StaticCatalog, StandardDiscountPolicy> {
    RecommendationEngine::new(FixedClock(today), StaticCatalog::seeded(), StandardDiscountPolicy)
}

fn scenario_request() -> RecommendationRequest {
    RecommendationRequest {
        birth_date: date(1990, 5, 15),
        zip_code: "90210".to_string(),
        interests: vec!["hiking".to_string(), "music".to_string()],
        max_budget: 100.0,
    }
}

#[test]
fn full_flow_produces_the_expected_authoritative_result() {
    let response = engine(date(2026, 7, 18)).recommend(&scenario_request());

    assert_eq!(response.current_date, date(2026, 7, 18));
    assert_eq!(response.age, 36);
    assert_eq!(response.age_band, AgeBand::Adult);
    assert_eq!(response.generation, Generation::Millennial);

    let names: Vec<&str> = response
        .recommendations
        .iter()
        .map(|r| r.activity.as_str())
        .collect();

    // Two hiking + one music activity are eligible under budget; the $120 Live
    // Music Festival is excluded, and hiking (first interest) ranks highest.
    assert_eq!(
        names,
        vec!["Guided Nature Walk", "Mountain Hiking Tour", "Jazz Club Evening"]
    );
    assert!(!names.contains(&"Live Music Festival"));

    // Adult => no discount applied.
    for rec in &response.recommendations {
        assert_eq!(rec.discount_rate, 0.0);
        assert_eq!(rec.final_price, rec.base_price);
    }
}

#[test]
fn full_flow_is_deterministic_for_a_fixed_clock() {
    let first = engine(date(2026, 7, 18)).recommend(&scenario_request());
    let second = engine(date(2026, 7, 18)).recommend(&scenario_request());
    assert_eq!(first, second);
}
