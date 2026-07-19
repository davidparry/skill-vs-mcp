//! Eligibility rules. Pure function deciding whether an activity is offered to a
//! given customer.

use crate::catalog::Activity;

/// An activity is eligible when the customer's age is within its range **and**
/// the activity's category matches at least one of the customer's interests
/// (case-insensitive). A customer with no interests matches nothing.
pub fn is_eligible(activity: &Activity, age: u32, interests: &[String]) -> bool {
    let age_ok = age >= activity.min_age && age <= activity.max_age;
    let interest_ok = interests
        .iter()
        .any(|i| i.eq_ignore_ascii_case(activity.category));
    age_ok && interest_ok
}

#[cfg(test)]
mod tests {
    use super::*;

    fn activity() -> Activity {
        Activity {
            name: "Mountain Hiking Tour",
            category: "hiking",
            base_price: 45.0,
            min_age: 12,
            max_age: 75,
        }
    }

    fn interests(tags: &[&str]) -> Vec<String> {
        tags.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn eligible_when_age_and_interest_match() {
        assert!(is_eligible(&activity(), 30, &interests(&["hiking"])));
    }

    #[test]
    fn interest_match_is_case_insensitive() {
        assert!(is_eligible(&activity(), 30, &interests(&["HiKiNg"])));
    }

    #[test]
    fn ineligible_below_min_age() {
        assert!(!is_eligible(&activity(), 11, &interests(&["hiking"])));
    }

    #[test]
    fn ineligible_above_max_age() {
        assert!(!is_eligible(&activity(), 76, &interests(&["hiking"])));
    }

    #[test]
    fn ineligible_when_interest_absent() {
        assert!(!is_eligible(&activity(), 30, &interests(&["music"])));
    }

    #[test]
    fn ineligible_with_no_interests() {
        assert!(!is_eligible(&activity(), 30, &[]));
    }
}
