use itertools::Itertools;
use std::collections::HashMap;

pub fn easy(input: &str) -> String {
    let mut counts: HashMap<i32, u32> = HashMap::new();
    for line in input.lines() {
        let id = line
            .trim()
            .parse::<i32>()
            .expect("Malformed input: expected integer");
        *counts.entry(id).or_default() += 1;
    }
    let product: i32 = counts
        .into_iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|(id, _)| id)
        .product();
    product.to_string()
}

pub fn hard(input: &str) -> String {
    let mut counts: HashMap<i32, u32> = HashMap::new();
    for line in input.lines() {
        let id = line
            .trim()
            .parse::<i32>()
            .expect("Malformed input: expected integer");
        *counts.entry(id).or_default() += 1;
    }
    let product: i32 = counts
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(id, _)| id)
        .product();
    product.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE_INPUT: &str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn test_example_easy() {
        assert_eq!(easy(EXAMPLE_INPUT), "186276");
    }

    #[test]
    fn test_example_hard() {
        assert_eq!(hard(EXAMPLE_INPUT), "193050");
    }
}
