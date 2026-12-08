pub fn easy(input: &str) -> String {
    let mut lines = input.trim().lines();
    let seed = lines
        .next()
        .and_then(|line| line.trim().strip_prefix("Seed: "))
        .unwrap();
    let start = lines
        .next()
        .and_then(|line| line.trim().strip_prefix("Password start: "))
        .unwrap()
        .parse::<usize>()
        .unwrap();
    let length = lines
        .next()
        .and_then(|line| line.trim().strip_prefix("Password length: "))
        .unwrap()
        .parse::<usize>()
        .unwrap();

    // Note:
    // `og_seed_index` would solve it faster, but I'm keeping my original solution here.

    let mut buffer = seed.to_owned();

    for i in 0..usize::MAX {
        let extent = buffer[i..2 * i + 1].chars().rev().collect::<String>();
        buffer.extend(extent.chars());
        if buffer.len() >= start + length {
            break;
        }
    }

    buffer.drain(..start - 1);
    buffer.drain(length..);
    buffer
}

pub fn hard(input: &str) -> String {
    let mut lines = input.trim().lines();
    let seed = lines
        .next()
        .and_then(|line| line.trim().strip_prefix("Seed: "))
        .unwrap();
    let start = lines
        .next()
        .and_then(|line| line.trim().strip_prefix("Password start: "))
        .unwrap()
        .parse::<usize>()
        .unwrap()
        .strict_add(100000000000000);
    let length = lines
        .next()
        .and_then(|line| line.trim().strip_prefix("Password length: "))
        .unwrap()
        .parse::<usize>()
        .unwrap();

    (0..length)
        .map(|idx| {
            let password_idx = start + idx - 1;
            let seed_idx = og_seed_index(seed.len(), password_idx);
            seed.as_bytes()[seed_idx] as char
        })
        .collect()
}

fn og_seed_index(seed_len: usize, password_idx: usize) -> usize {
    if password_idx < seed_len {
        return password_idx;
    } else {
        let iter_count = ((2. * (password_idx - seed_len) as f64 + 0.25).sqrt() - 0.5) as usize;
        let offset_in_iter = password_idx - seed_len - iter_count * (iter_count + 1) / 2;
        let prior_password_idx = 2 * iter_count - offset_in_iter;
        og_seed_index(seed_len, prior_password_idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_easy() {
        assert_eq!(
            easy("Seed: abcde\nPassword start: 60\nPassword length: 8"),
            "dceacbed",
        );
    }

    #[test]
    fn test_example_hard() {
        // Test my algorithm against the easy case, to ensure it doesn't trip up.
        assert_eq!(og_seed_index(5, 59), 3);
        assert_eq!(og_seed_index(5, 60), 2);
        assert_eq!(og_seed_index(5, 61), 4);
        assert_eq!(og_seed_index(5, 62), 0);
        assert_eq!(og_seed_index(5, 63), 2);
        assert_eq!(og_seed_index(5, 64), 1);
        assert_eq!(og_seed_index(5, 65), 4);
        assert_eq!(og_seed_index(5, 66), 3);
        // Then the given example.
        assert_eq!(
            hard("Seed: abcde\nPassword start: 60\nPassword length: 8"),
            "edebcaac",
        );
    }
}
