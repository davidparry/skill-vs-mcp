//! Recommendation engine — orchestrates the domain rules.
//!
//! The engine is generic over its collaborators (`Clock`, `ActivityRepository`,
//! `DiscountPolicy`), so it depends only on abstractions and can be exercised
//! with deterministic test doubles. Consumers that only need the result depend on
//! the object-safe [`Recommender`] trait rather than the concrete engine.

use chrono::Datelike;

use crate::age::{age_band, age_on};
use crate::catalog::ActivityRepository;
use crate::clock::Clock;
use crate::discounts::DiscountPolicy;
use crate::eligibility::is_eligible;
use crate::generation::generation_of;
use crate::model::{Recommendation, RecommendationRequest, RecommendationResponse};

/// Produces recommendations for a customer request. Object-safe so the transport
/// layer can hold `Arc<dyn Recommender>` without knowing the concrete engine.
pub trait Recommender: Send + Sync {
    fn recommend(&self, request: &RecommendationRequest) -> RecommendationResponse;
}

/// Default number of recommendations returned.
const DEFAULT_MAX_RESULTS: usize = 5;

/// The concrete recommendation engine.
pub struct RecommendationEngine<C, R, D> {
    clock: C,
    catalog: R,
    discounts: D,
    max_results: usize,
}

impl<C, R, D> RecommendationEngine<C, R, D> {
    pub fn new(clock: C, catalog: R, discounts: D) -> Self {
        Self {
            clock,
            catalog,
            discounts,
            max_results: DEFAULT_MAX_RESULTS,
        }
    }

    /// Override how many recommendations are returned.
    pub fn with_max_results(mut self, max_results: usize) -> Self {
        self.max_results = max_results;
        self
    }
}

impl<C, R, D> Recommender for RecommendationEngine<C, R, D>
where
    C: Clock,
    R: ActivityRepository,
    D: DiscountPolicy,
{
    fn recommend(&self, request: &RecommendationRequest) -> RecommendationResponse {
        let today = self.clock.today();
        let age = age_on(request.birth_date, today);
        let band = age_band(age);
        let generation = generation_of(request.birth_date.year());
        let rate = self.discounts.discount_rate(age, generation);

        let mut recommendations: Vec<Recommendation> = self
            .catalog
            .activities()
            .iter()
            .filter(|activity| is_eligible(activity, age, &request.interests))
            .map(|activity| {
                let final_price = round_cents(activity.base_price * (1.0 - rate));
                let score = score_of(
                    activity.category,
                    &request.interests,
                    final_price,
                    request.max_budget,
                );
                Recommendation {
                    activity: activity.name.to_string(),
                    category: activity.category.to_string(),
                    base_price: activity.base_price,
                    discount_rate: rate,
                    final_price,
                    score,
                }
            })
            .filter(|rec| rec.final_price <= request.max_budget)
            .collect();

        // Highest score first; tie-break by cheaper price, then name for stability.
        recommendations.sort_by(|a, b| {
            b.score
                .cmp(&a.score)
                .then(a.final_price.total_cmp(&b.final_price))
                .then(a.activity.cmp(&b.activity))
        });
        recommendations.truncate(self.max_results);

        RecommendationResponse {
            current_date: today,
            age,
            age_band: band,
            generation,
            recommendations,
        }
    }
}

/// Round a monetary value to whole cents.
fn round_cents(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}

/// Rank an eligible activity. Interests listed earlier weigh more heavily; a
/// cheaper price relative to budget adds a small tie-breaking bonus.
fn score_of(category: &str, interests: &[String], final_price: f64, max_budget: f64) -> u32 {
    let priority = interests
        .iter()
        .position(|i| i.eq_ignore_ascii_case(category))
        .map(|idx| (interests.len() - idx) as u32)
        .unwrap_or(0);

    let affordability = if max_budget > 0.0 {
        ((1.0 - final_price / max_budget).max(0.0) * 5.0).round() as u32
    } else {
        0
    };

    priority * 10 + affordability
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::{Activity, StaticCatalog};
    use crate::clock::FixedClock;
    use crate::discounts::StandardDiscountPolicy;
    use crate::model::{AgeBand, Generation};
    use chrono::NaiveDate;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).unwrap()
    }

    fn interests(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|s| s.to_string()).collect()
    }

    fn test_catalog() -> StaticCatalog {
        StaticCatalog::new(vec![
            Activity { name: "Cheap Hike", category: "hiking", base_price: 20.0, min_age: 0, max_age: 120 },
            Activity { name: "Pricey Hike", category: "hiking", base_price: 90.0, min_age: 0, max_age: 120 },
            Activity { name: "Concert", category: "music", base_price: 60.0, min_age: 0, max_age: 120 },
            Activity { name: "Adults Only Wine", category: "wine", base_price: 50.0, min_age: 21, max_age: 120 },
        ])
    }

    /// Engine wired entirely from deterministic doubles.
    fn engine(today: NaiveDate) -> RecommendationEngine<FixedClock, StaticCatalog, StandardDiscountPolicy> {
        RecommendationEngine::new(FixedClock(today), test_catalog(), StandardDiscountPolicy)
    }

    fn request(birth: NaiveDate, interests_tags: &[&str], max_budget: f64) -> RecommendationRequest {
        RecommendationRequest {
            birth_date: birth,
            zip_code: "90210".to_string(),
            interests: interests(interests_tags),
            max_budget,
        }
    }

    #[test]
    fn resolves_demographics_from_injected_clock() {
        let resp = engine(date(2020, 6, 1)).recommend(&request(date(1990, 1, 1), &["hiking"], 1000.0));
        assert_eq!(resp.current_date, date(2020, 6, 1));
        assert_eq!(resp.age, 30);
        assert_eq!(resp.age_band, AgeBand::Adult);
        assert_eq!(resp.generation, Generation::Millennial);
    }

    #[test]
    fn filters_by_interest_and_age() {
        // A 15-year-old interested in wine: age excludes the only wine activity.
        let resp = engine(date(2020, 1, 1)).recommend(&request(date(2005, 1, 1), &["wine"], 1000.0));
        assert!(resp.recommendations.is_empty());
    }

    #[test]
    fn applies_youth_discount_to_final_price() {
        // Age 15 -> 15% youth discount. Cheap Hike 20.0 -> 17.0.
        let resp = engine(date(2020, 1, 1)).recommend(&request(date(2005, 1, 1), &["hiking"], 1000.0));
        let cheap = resp
            .recommendations
            .iter()
            .find(|r| r.activity == "Cheap Hike")
            .expect("cheap hike should be recommended");
        assert_eq!(cheap.discount_rate, 0.15);
        assert_eq!(cheap.final_price, 17.0);
    }

    #[test]
    fn excludes_activities_over_budget() {
        // Adult (no discount): Pricey Hike is 90.0, budget 50 excludes it.
        let resp = engine(date(2020, 1, 1)).recommend(&request(date(1990, 1, 1), &["hiking"], 50.0));
        let names: Vec<_> = resp.recommendations.iter().map(|r| r.activity.as_str()).collect();
        assert!(names.contains(&"Cheap Hike"));
        assert!(!names.contains(&"Pricey Hike"));
    }

    #[test]
    fn ranks_earlier_interests_higher() {
        // Interests order: music first, then hiking -> music should outrank hiking.
        let resp = engine(date(2020, 1, 1)).recommend(&request(date(1990, 1, 1), &["music", "hiking"], 1000.0));
        assert_eq!(resp.recommendations.first().unwrap().category, "music");
    }

    #[test]
    fn respects_max_results_cap() {
        let resp = RecommendationEngine::new(FixedClock(date(2020, 1, 1)), test_catalog(), StandardDiscountPolicy)
            .with_max_results(1)
            .recommend(&request(date(1990, 1, 1), &["hiking", "music"], 1000.0));
        assert_eq!(resp.recommendations.len(), 1);
    }

    #[test]
    fn is_deterministic_for_a_fixed_clock() {
        let a = engine(date(2020, 1, 1)).recommend(&request(date(1990, 1, 1), &["hiking", "music"], 1000.0));
        let b = engine(date(2020, 1, 1)).recommend(&request(date(1990, 1, 1), &["hiking", "music"], 1000.0));
        assert_eq!(a, b);
    }
}
