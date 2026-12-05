use std::collections::HashSet;

use anyhow::Context;
use itertools::Itertools;

pub fn easy(input: &str) -> String {
    let buttons = input
        .trim()
        .split_whitespace()
        .map(|button| button.parse::<Button>().unwrap())
        .collect_vec();

    let mut reachable = HashSet::new();
    // 0 buttons - only includes 0
    reachable.insert(0);
    // 1 button press
    {
        let mut to_add = HashSet::new();
        for button in &buttons {
            to_add.extend(reachable.iter().map(|n| button.apply(*n)));
        }
        reachable.extend(to_add);
    }
    // 2 button presses
    {
        let mut to_add = HashSet::new();
        for button in &buttons {
            to_add.extend(reachable.iter().map(|n| button.apply(*n)));
        }
        reachable.extend(to_add);
    }
    // 3 button presses
    {
        let mut to_add = HashSet::new();
        for button in &buttons {
            to_add.extend(reachable.iter().map(|n| button.apply(*n)));
        }
        reachable.extend(to_add);
    }

    reachable.into_iter().sum::<u64>().to_string()
}

pub fn hard(input: &str) -> String {
    let buttons = input
        .trim()
        .split_whitespace()
        .map(|button| button.parse::<Button>().unwrap())
        .collect_vec();

    let mut reachable = HashSet::new();
    reachable.insert(0);

    loop {
        let mut to_add = HashSet::new();
        for button in &buttons {
            to_add.extend(
                reachable
                    .iter()
                    .map(|&n| button.apply(n))
                    // New for hard mode: only up to 4 digit numbers
                    .filter(|&n| n <= 9999),
            );
        }
        let old_reachable_count = reachable.len();
        reachable.extend(to_add);
        if old_reachable_count == reachable.len() {
            // We've hit a fixed point.
            break;
        }
    }

    reachable.into_iter().sum::<u64>().to_string()
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u8),
    Multiply(u64),
    Divide(u64),
    Replace(u8, u8),
    Octal,
    Backspace,
}
impl Button {
    fn apply(self, value: u64) -> u64 {
        match self {
            Self::Append(a) => value.strict_mul(10).strict_add(a.into()),
            Self::Multiply(a) => value.strict_mul(a),
            Self::Divide(a) => value.strict_div(a),
            Self::Replace(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
                .parse::<u64>()
                .unwrap(),
            Self::Octal => format!("{value:o}").parse::<u64>().unwrap(),
            Self::Backspace => value.strict_div(10),
        }
    }
}

impl core::str::FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Self> {
        let s = s
            .trim()
            .strip_prefix('[')
            .and_then(|s| s.strip_suffix(']'))
            .context("Missing brackets around button")?;
        Ok(if let Ok(a) = s.parse::<u8>() {
            Self::Append(a)
        } else if let Some(a) = s.strip_prefix('*').and_then(|s| s.parse::<u64>().ok()) {
            Self::Multiply(a)
        } else if let Some(a) = s.strip_prefix('/').and_then(|s| s.parse::<u64>().ok()) {
            Self::Divide(a)
        } else if let Some((a, b)) = s
            .split_once("->")
            .and_then(|(a, b)| Some((a.parse::<u8>().ok()?, b.parse::<u8>().ok()?)))
        {
            Self::Replace(a, b)
        } else if s == "oct" {
            Self::Octal
        } else if s == "bksp" {
            Self::Backspace
        } else {
            return Err(anyhow::anyhow!("Unrecognized format {s:?}"));
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_easy() {
        assert_eq!(easy("[9] [*9] [/2] [1->9] [oct] [bksp]"), "4268");
    }

    #[test]
    fn test_example_hard() {
        assert_eq!(hard("[9] [*9] [/2] [1->9] [oct] [bksp]"), "35332647");
    }
}
