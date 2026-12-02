use std::collections::HashMap;

pub fn easy(input: &str) -> String {
    let mut distance = 0;
    for step in input.trim().chars() {
        let desired_modulus = match step {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => panic!("Unexpected program input: {step:?}"),
        };
        let mut step_size = desired_modulus - (distance % 6);
        if step_size <= 0 {
            step_size += 6;
        }
        distance += step_size;
    }
    distance.to_string()
}

pub fn hard(input: &str) -> String {
    let mut counts: HashMap<char, usize> =
        HashMap::from_iter([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);
    for step in input.trim().chars() {
        *counts.get_mut(&step).unwrap() += 1;
    }
    (counts[&'r'] * 6
        + counts[&'o'] * 6
        + counts[&'y'] * 6
        + counts[&'g'] * 6
        + counts[&'b'] * 6
        + counts[&'v'] * 6
        - "rvbgyo"
            .chars()
            .enumerate()
            .filter(|(_, c)| counts[c] > 0)
            .last()
            .unwrap()
            .0)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_easy() {
        assert_eq!(easy("roygbv"), "11");
        assert_eq!(easy("rybryb"), "16");
        assert_eq!(easy("vbgyor"), "30");
        assert_eq!(easy("vvvvvv"), "35");
    }

    #[test]
    fn test_example_hard() {
        assert_eq!(hard("rybryb"), "32");
        assert_eq!(hard("vrvbvg"), "33");
        assert_eq!(hard("groovyyoyo"), "55");
        assert_eq!(hard("roygbvroygbvroygbv"), "103");
    }
}
