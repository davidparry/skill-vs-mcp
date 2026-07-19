//! Data transfer types for the recommendation tool.
//!
//! The request intentionally does **not** carry the current date: the server is
//! the authority on "today" and resolves it from its own [`crate::clock::Clock`].

use chrono::NaiveDate;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Customer profile supplied by the caller.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct RecommendationRequest {
    /// Customer birth date in ISO 8601 format (`YYYY-MM-DD`).
    pub birth_date: NaiveDate,
    /// Customer ZIP / postal code.
    pub zip_code: String,
    /// Interest tags, e.g. `["hiking", "music"]`. Matched against activity categories.
    pub interests: Vec<String>,
    /// Maximum budget in USD. Activities whose final (post-discount) price exceeds
    /// this value are excluded.
    pub max_budget: f64,
}

/// Life-stage bucket derived from the customer's age.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum AgeBand {
    Child,
    Teen,
    YoungAdult,
    Adult,
    MiddleAge,
    Senior,
}

/// Generational cohort derived from the customer's birth year.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Generation {
    GenerationAlpha,
    GenerationZ,
    Millennial,
    GenerationX,
    BabyBoomer,
    SilentGeneration,
}

/// A single ranked activity recommendation with pricing applied.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct Recommendation {
    pub activity: String,
    pub category: String,
    pub base_price: f64,
    /// Discount rate applied, in `[0.0, 1.0]`.
    pub discount_rate: f64,
    pub final_price: f64,
    /// Ranking score; higher is a stronger match.
    pub score: u32,
}

/// Full, deterministic-given-a-date response returned by the tool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct RecommendationResponse {
    /// The date the server used as "today" when computing this response.
    pub current_date: NaiveDate,
    pub age: u32,
    pub age_band: AgeBand,
    pub generation: Generation,
    pub recommendations: Vec<Recommendation>,
}
