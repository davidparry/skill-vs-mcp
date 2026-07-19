//! Generational cohort classification from birth year. Pure function.

use crate::model::Generation;

/// Classify a birth year into a generational cohort.
///
/// Boundaries follow the commonly cited Pew-style ranges.
pub fn generation_of(birth_year: i32) -> Generation {
    match birth_year {
        ..=1945 => Generation::SilentGeneration,
        1946..=1964 => Generation::BabyBoomer,
        1965..=1980 => Generation::GenerationX,
        1981..=1996 => Generation::Millennial,
        1997..=2012 => Generation::GenerationZ,
        _ => Generation::GenerationAlpha,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_each_cohort_and_its_boundaries() {
        assert_eq!(generation_of(1900), Generation::SilentGeneration);
        assert_eq!(generation_of(1945), Generation::SilentGeneration);
        assert_eq!(generation_of(1946), Generation::BabyBoomer);
        assert_eq!(generation_of(1964), Generation::BabyBoomer);
        assert_eq!(generation_of(1965), Generation::GenerationX);
        assert_eq!(generation_of(1980), Generation::GenerationX);
        assert_eq!(generation_of(1981), Generation::Millennial);
        assert_eq!(generation_of(1996), Generation::Millennial);
        assert_eq!(generation_of(1997), Generation::GenerationZ);
        assert_eq!(generation_of(2012), Generation::GenerationZ);
        assert_eq!(generation_of(2013), Generation::GenerationAlpha);
        assert_eq!(generation_of(2025), Generation::GenerationAlpha);
    }
}
