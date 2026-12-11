use std::range::RangeInclusive;

use itertools::Itertools;

pub fn easy(input: &str) -> String {
    input
        .trim()
        .lines()
        .map(|line| Instruction::from_str(line))
        .fold(2026, |acc, instr| instr.update_accumulator(acc))
        .to_string()
}

pub fn hard(input: &str) -> String {
    let program = input
        .trim()
        .lines()
        .map(|line| Instruction::from_str(line))
        .collect_vec();
    // Merge into ranges because considering each element individually leads to exponential grown
    // and is intractible to compute.
    let found_ranges = program
        .into_iter()
        .rev()
        .fold(vec![(2026..=2026).into()], |accs, instr| {
            merge_ranges(instr.unmap_accumulator(accs))
        });
    found_ranges
        .into_iter()
        .filter(|range| !range.is_empty())
        .map(|range| range.last - range.start + 1)
        .sum::<i64>()
        .to_string()
}

#[derive(Debug)]
struct Instruction {
    subtraction: bool,
    immediate: i64,
    // Not both these last two are ever `Some`
    accumulator_lt: Option<i64>,
    accumulator_gt: Option<i64>,
}
impl Instruction {
    fn from_str(s: &str) -> Self {
        let mut words = s.trim().split_whitespace();
        assert_eq!(words.next().unwrap(), "acc");
        assert_eq!(words.next().unwrap(), "=");
        let arg1 = words.next().unwrap();
        let (subtraction, immediate) = if arg1 == "acc" {
            assert_eq!(words.next().unwrap(), "+");
            let immediate = words.next().unwrap();
            (false, immediate.parse().unwrap())
        } else {
            assert_eq!(words.next().unwrap(), "-");
            assert_eq!(words.next().unwrap(), "acc");
            (true, arg1.parse().unwrap())
        };
        let (accumulator_lt, accumulator_gt) = if words.next().is_some() {
            assert_eq!(words.next().unwrap(), "acc");
            let op = words.next().unwrap();
            let cmp_val = words.next().unwrap().parse().unwrap();
            match op {
                ">" => (None, Some(cmp_val)),
                "<" => (Some(cmp_val), None),
                _ => panic!("Unexpected condition operator: {op:?}"),
            }
        } else {
            (None, None)
        };
        Self {
            subtraction,
            immediate,
            accumulator_lt,
            accumulator_gt,
        }
    }

    fn update_accumulator(self, acc: i64) -> i64 {
        if self
            .applies_subrange(RangeInclusive {
                start: acc,
                last: acc,
            })
            .is_empty()
        {
            acc
        } else {
            acc * if self.subtraction { -1 } else { 1 } + self.immediate
        }
    }

    fn applies_subrange(&self, acc: RangeInclusive<i64>) -> RangeInclusive<i64> {
        if let Some(acc_lt) = self.accumulator_lt {
            RangeInclusive {
                start: acc.start,
                last: acc.last.min(acc_lt.strict_sub(1)),
            }
        } else if let Some(acc_gt) = self.accumulator_gt {
            RangeInclusive {
                start: acc.start.max(acc_gt.strict_add(1)),
                last: acc.last,
            }
        } else {
            acc
        }
    }

    fn not_applies_subrange(&self, acc: RangeInclusive<i64>) -> RangeInclusive<i64> {
        if let Some(acc_lt) = self.accumulator_lt {
            RangeInclusive {
                start: acc.start.max(acc_lt),
                last: acc.last,
            }
        } else if let Some(acc_gt) = self.accumulator_gt {
            RangeInclusive {
                start: acc.start,
                last: acc.last.min(acc_gt),
            }
        } else {
            /// Make an empty range
            const EMPTY: RangeInclusive<i64> = RangeInclusive {
                start: i64::MAX,
                last: i64::MIN,
            };
            assert!(EMPTY.is_empty());
            EMPTY
        }
    }

    fn unmap_accumulator(self, accs: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
        accs.into_iter()
            .flat_map(|acc| {
                let min_preimage = acc
                    .start
                    .strict_sub(self.immediate)
                    .strict_mul(if self.subtraction { -1 } else { 1 });
                let max_preimage = acc
                    .last
                    .strict_sub(self.immediate)
                    .strict_mul(if self.subtraction { -1 } else { 1 });
                let preimage_range = RangeInclusive {
                    start: min_preimage.min(max_preimage),
                    last: min_preimage.max(max_preimage),
                };
                [
                    self.not_applies_subrange(acc),
                    self.applies_subrange(preimage_range),
                ]
            })
            .collect()
    }
}

fn merge_ranges(mut ranges: Vec<RangeInclusive<i64>>) -> Vec<RangeInclusive<i64>> {
    fn overlap(a: &RangeInclusive<i64>, b: &RangeInclusive<i64>) -> bool {
        a.contains(&b.start)
            || b.contains(&a.start)
            || b.start == a.last + 1
            || a.start == b.last + 1
    }
    // Remove any empty ranges.
    ranges.extract_if(.., |r| r.is_empty()).for_each(|_| ());
    let pre_merge_count: i64 = ranges
        .iter()
        .map(|range| (range.last - range.start + 1).max(0))
        .sum();
    ranges.sort_unstable_by_key(|range| (range.start, range.last));
    let mut start_idx = 0;
    while start_idx < ranges.len() - 1 {
        // Combine any overlapping ranges
        while let Some((next_idx, _)) = ranges
            .iter()
            .enumerate()
            .skip(start_idx + 1)
            .find(|(_, r)| overlap(&ranges[start_idx], *r))
        {
            let next_range = ranges.swap_remove(next_idx);
            ranges[start_idx] = (ranges[start_idx].start.min(next_range.start)
                ..=ranges[start_idx].last.max(next_range.last))
                .into();
        }
        start_idx += 1;
    }
    let post_merge_count: i64 = ranges
        .iter()
        .map(|range| (range.last - range.start + 1).max(0))
        .sum();
    assert!(
        pre_merge_count >= post_merge_count,
        "Ranges got larger while merging into {ranges:?}",
    );
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_easy() {
        assert_eq!(
            easy(
                "acc = acc + 48 if acc < 460\nacc = 1538 - acc\nacc = 2109 - acc if acc > 1055\nacc = acc + 513\nacc = acc + -8 if acc > 1554\nacc = 3937 - acc\nacc = 4773 - acc if acc > 2385\nacc = acc + 1 if acc > 2380\nacc = 4765 - acc if acc < 2382\nacc = acc + -1 if acc < 2384\nacc = 4769 - acc if acc < 2385\nacc = acc + -359"
            ),
            "3545",
        );
    }

    #[test]
    fn test_example_hard() {
        assert_eq!(
            hard(
                "acc = acc + 48 if acc < 460\nacc = 1538 - acc\nacc = 2109 - acc if acc > 1055\nacc = acc + 513\nacc = acc + -8 if acc > 1554\nacc = 3937 - acc\nacc = 4773 - acc if acc > 2385\nacc = acc + 1 if acc > 2380\nacc = 4765 - acc if acc < 2382\nacc = acc + -1 if acc < 2384\nacc = 4769 - acc if acc < 2385\nacc = acc + -359"
            ),
            "40",
        );
    }
}
