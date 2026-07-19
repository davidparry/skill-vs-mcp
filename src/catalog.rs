//! Activity catalog.
//!
//! The catalog is exposed behind the [`ActivityRepository`] trait so the engine
//! depends on the abstraction, not a hard-coded data source. The bundled
//! [`StaticCatalog`] is one implementation; a database- or API-backed repository
//! could be substituted without touching the engine (Open/Closed).

/// A bookable activity and its eligibility constraints.
#[derive(Debug, Clone, PartialEq)]
pub struct Activity {
    pub name: &'static str,
    /// Category tag, matched case-insensitively against a customer's interests.
    pub category: &'static str,
    pub base_price: f64,
    pub min_age: u32,
    pub max_age: u32,
}

/// Source of the activities the engine may recommend.
pub trait ActivityRepository: Send + Sync {
    fn activities(&self) -> &[Activity];
}

/// In-memory catalog seeded with a fixed set of activities.
#[derive(Debug, Clone)]
pub struct StaticCatalog {
    items: Vec<Activity>,
}

impl StaticCatalog {
    /// Build the catalog from an explicit list of activities.
    pub fn new(items: Vec<Activity>) -> Self {
        Self { items }
    }

    /// Build the catalog with the default seeded activity set.
    pub fn seeded() -> Self {
        Self::new(vec![
            Activity { name: "Guided Nature Walk", category: "hiking", base_price: 20.0, min_age: 5, max_age: 90 },
            Activity { name: "Mountain Hiking Tour", category: "hiking", base_price: 45.0, min_age: 12, max_age: 75 },
            Activity { name: "Jazz Club Evening", category: "music", base_price: 60.0, min_age: 21, max_age: 99 },
            Activity { name: "Live Music Festival", category: "music", base_price: 120.0, min_age: 16, max_age: 99 },
            Activity { name: "Pottery Workshop", category: "crafts", base_price: 55.0, min_age: 10, max_age: 90 },
            Activity { name: "Italian Cooking Class", category: "cooking", base_price: 80.0, min_age: 14, max_age: 90 },
            Activity { name: "City Museum Pass", category: "museums", base_price: 25.0, min_age: 0, max_age: 120 },
            Activity { name: "Road Cycling Group Ride", category: "cycling", base_price: 35.0, min_age: 14, max_age: 70 },
            Activity { name: "Beginner Yoga Retreat", category: "yoga", base_price: 90.0, min_age: 16, max_age: 90 },
            Activity { name: "Esports Gaming Arena", category: "gaming", base_price: 30.0, min_age: 10, max_age: 45 },
            Activity { name: "Kayaking Adventure", category: "kayaking", base_price: 70.0, min_age: 12, max_age: 65 },
            Activity { name: "Wine Tasting Tour", category: "wine", base_price: 95.0, min_age: 21, max_age: 99 },
        ])
    }
}

impl ActivityRepository for StaticCatalog {
    fn activities(&self) -> &[Activity] {
        &self.items
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeded_catalog_is_non_empty() {
        assert!(!StaticCatalog::seeded().activities().is_empty());
    }

    #[test]
    fn seeded_activities_have_valid_age_ranges_and_prices() {
        for a in StaticCatalog::seeded().activities() {
            assert!(a.min_age <= a.max_age, "{} has inverted age range", a.name);
            assert!(a.base_price > 0.0, "{} has non-positive price", a.name);
            assert!(!a.category.is_empty(), "{} has empty category", a.name);
        }
    }

    #[test]
    fn new_uses_the_provided_items() {
        let items = vec![Activity {
            name: "Test Activity",
            category: "test",
            base_price: 10.0,
            min_age: 0,
            max_age: 100,
        }];
        let catalog = StaticCatalog::new(items.clone());
        assert_eq!(catalog.activities(), items.as_slice());
    }
}
