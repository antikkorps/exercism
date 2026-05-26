use std::collections::HashSet;

fn sorted(s: &str) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    chars.sort();
    chars.into_iter().collect()
}

pub fn anagrams_for<'a>(target: &str, candidates: &[&'a str]) -> HashSet<&'a str> {
    let target_sorted = sorted(&target.to_lowercase());
    
    candidates
        .iter()
        .filter(|c| {
            let c_lower = c.to_lowercase();
            c_lower != target.to_lowercase() && sorted(&c_lower) == target_sorted
        })
        .copied()
        .collect()
}