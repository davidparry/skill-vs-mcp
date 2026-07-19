//! Discount rules.
//!
//! Exposed behind the [`DiscountPolicy`] trait so alternative pricing strategies
//! can be substituted without changing the engine (Open/Closed, Dependency
//! Inversion). The method receives both age and generation so richer policies can
//! be added later; the bundled [`StandardDiscountPolicy`] uses age only.

use crate::model::Generation;

/// Computes the discount rate to apply to an activity's base price.
pub trait DiscountPolicy: Send + Sync {
    /// Discount rate in `[0.0, 1.0]` (e.g. `0.15` == 15% off).
    fn discount_rate(&self, age: u32, generation: Generation) -> f64;
}

/// Age-based discount tiers: youth and seniors get the largest breaks.
#[derive(Debug, Clone, Copy, Default)]
pub struct StandardDiscountPolicy;

impl DiscountPolicy for StandardDiscountPolicy {
    fn discount_rate(&self, age: u32, _generation: Generation) -> f64 {
        match age {
            0..=17 => 0.15,  // youth
            18..=25 => 0.10, // student / young adult
            65.. => 0.20,    // senior
            _ => 0.0,        // standard adult rate
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn youth_seniors_and_students_get_expected_rates() {
        let p = StandardDiscountPolicy;
        assert_eq!(p.discount_rate(10, Generation::GenerationAlpha), 0.15);
        assert_eq!(p.discount_rate(17, Generation::GenerationZ), 0.15);
        assert_eq!(p.discount_rate(18, Generation::GenerationZ), 0.10);
        assert_eq!(p.discount_rate(25, Generation::Millennial), 0.10);
        assert_eq!(p.discount_rate(26, Generation::Millennial), 0.0);
        assert_eq!(p.discount_rate(64, Generation::BabyBoomer), 0.0);
        assert_eq!(p.discount_rate(65, Generation::BabyBoomer), 0.20);
        assert_eq!(p.discount_rate(90, Generation::SilentGeneration), 0.20);
    }

    #[test]
    fn rates_are_within_unit_interval() {
        let p = StandardDiscountPolicy;
        for age in 0..=120 {
            let rate = p.discount_rate(age, Generation::Millennial);
            assert!((0.0..=1.0).contains(&rate));
        }
    }
}
