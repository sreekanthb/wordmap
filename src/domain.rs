use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchResult {
    pub word: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SearchResponse {
    pub query: String,
    pub results: Vec<SearchResult>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SenseSummary {
    pub id: String,
    pub part_of_speech: Option<String>,
    pub gloss: String,
    pub category_path: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct WordResponse {
    pub word: String,
    pub senses: Vec<SenseSummary>,
    pub default_sense_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SenseIdentity {
    pub id: String,
    pub word: String,
    pub part_of_speech: Option<String>,
    pub gloss: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CategoryItem {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CategoryWord {
    pub word: String,
    pub sense_id: String,
    pub part_of_speech: Option<String>,
    pub gloss: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct CategoryResponse {
    pub category: CategoryItem,
    pub category_path: Vec<CategoryItem>,
    pub words: Vec<CategoryWord>,
    pub total: usize,
    pub limit: usize,
    pub page: usize,
    pub truncated: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Neighbor {
    pub sense_id: String,
    pub word: String,
    pub gloss: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct DirectionNavigation {
    pub id: String,
    pub name: String,
    pub low_label: Option<String>,
    pub high_label: Option<String>,
    /// Ordered nearest-first, moving away from the focal sense.
    pub lower: Vec<Neighbor>,
    pub focus: Neighbor,
    /// Ordered nearest-first, moving away from the focal sense.
    pub higher: Vec<Neighbor>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SemanticRelation {
    pub relation_type: String,
    pub target: Neighbor,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct SenseResponse {
    pub sense: SenseIdentity,
    pub category_path: Vec<CategoryItem>,
    pub directions: Vec<DirectionNavigation>,
    pub relations: Vec<SemanticRelation>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectionBinding {
    pub category_id: i64,
    pub direction_id: i64,
    pub slug: String,
    pub name: String,
    pub low_label: Option<String>,
    pub high_label: Option<String>,
    pub inherit_to_children: bool,
    pub priority: i64,
}

/// Resolves directions for a category ancestry ordered current-category first.
/// A binding on the current category always applies; ancestor bindings apply
/// only when explicitly inheritable. The closest definition wins on duplicates.
pub fn applicable_directions(
    ancestry_current_first: &[i64],
    bindings: Vec<DirectionBinding>,
) -> Vec<DirectionBinding> {
    let depth_by_category: HashMap<i64, usize> = ancestry_current_first
        .iter()
        .copied()
        .enumerate()
        .map(|(depth, id)| (id, depth))
        .collect();

    let mut eligible: Vec<(usize, DirectionBinding)> = bindings
        .into_iter()
        .filter_map(|binding| {
            let depth = *depth_by_category.get(&binding.category_id)?;
            (depth == 0 || binding.inherit_to_children).then_some((depth, binding))
        })
        .collect();
    eligible.sort_by_key(|(depth, _)| *depth);

    let mut seen = HashSet::new();
    let mut resolved: Vec<_> = eligible
        .into_iter()
        .filter_map(|(_, binding)| seen.insert(binding.direction_id).then_some(binding))
        .collect();
    resolved.sort_by(|left, right| {
        right
            .priority
            .cmp(&left.priority)
            .then_with(|| left.name.cmp(&right.name))
    });
    resolved
}

#[cfg(test)]
mod tests {
    use super::*;

    fn binding(category_id: i64, direction_id: i64, inherit: bool) -> DirectionBinding {
        DirectionBinding {
            category_id,
            direction_id,
            slug: format!("direction-{direction_id}"),
            name: format!("Direction {direction_id}"),
            low_label: None,
            high_label: None,
            inherit_to_children: inherit,
            priority: direction_id,
        }
    }

    #[test]
    fn child_category_inherits_applicable_ancestor_directions() {
        // seating furniture -> furniture -> artifact -> physical object
        let ancestry = [14, 13, 12, 11];
        let result = applicable_directions(
            &ancestry,
            vec![
                binding(11, 6, true),
                binding(12, 7, false),
                binding(14, 8, false),
            ],
        );
        let ids: Vec<_> = result.iter().map(|item| item.direction_id).collect();

        assert!(ids.contains(&6), "inheritable portability should apply");
        assert!(ids.contains(&8), "a local direction always applies");
        assert!(
            !ids.contains(&7),
            "non-inheritable ancestor direction must not apply"
        );
    }
}
