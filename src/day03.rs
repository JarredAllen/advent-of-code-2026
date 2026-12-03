use std::collections::HashSet;

use itertools::Itertools;

pub fn easy(input: &str) -> String {
    let grid = input
        .trim()
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => panic!("Unexpected character in line: {c:?} in {line:?}"),
                })
                .collect_vec()
        })
        .collect_vec();
    let mut count = 0;
    for y0 in 0..grid.len() - 1 {
        for y1 in y0 + 1..grid.len() {
            'x0_loop: for x0 in 0..grid[0].len() - 1 {
                let x1 = x0 + (y1 - y0);
                if x1 >= grid[0].len() {
                    break 'x0_loop;
                }
                if grid[y0][x0] && grid[y0][x1] && grid[y1][x0] && grid[y1][x1] {
                    count += 1;
                }
            }
        }
    }
    count.to_string()
}

pub fn hard(input: &str) -> String {
    let grid = input
        .trim()
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| match c {
                    '#' => true,
                    '.' => false,
                    _ => panic!("Unexpected character in line: {c:?} in {line:?}"),
                })
                .collect_vec()
        })
        .collect_vec();
    let mut seen = HashSet::new();
    for y0 in 0..grid.len() - 1 {
        for x0 in 0..grid[0].len() - 1 {
            for y1 in y0..grid.len() {
                for x1 in x0..grid[0].len() {
                    let dy = y1 - y0;
                    let dx = x1 - x0;
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let y2 = y0 + dx;
                    let Some(x2) = x0.checked_sub(dy) else {
                        continue;
                    };
                    let y3 = y1 + dx;
                    let Some(x3) = x1.checked_sub(dy) else {
                        continue;
                    };
                    if y2 >= grid.len()
                        || y3 >= grid.len()
                        || x2 >= grid[0].len()
                        || x3 >= grid[0].len()
                    {
                        continue;
                    }
                    if grid[x0][y0] && grid[x1][y1] && grid[x2][y2] && grid[x3][y3] {
                        let mut tiles = [(x0, y0), (x1, y1), (x2, y2), (x3, y3)];
                        tiles.sort();
                        seen.insert(tiles);
                    }
                }
            }
        }
    }
    seen.len().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_easy() {
        assert_eq!("1", easy("#.###\n.##.#\n##.##\n.#.#.\n.##.#"));
        assert_eq!("5", easy("#.#.#\n.....\n#.#.#\n.....\n#.#.#"));
        assert_eq!("30", easy("#####\n#####\n#####\n#####\n#####"));
    }

    #[test]
    fn test_example_hard() {
        assert_eq!("1", hard("#...#\n.....\n.....\n.....\n#...#"));
        assert_eq!("1", hard(".#...\n....#\n.....\n#....\n...#."));
        assert_eq!(
            "1",
            hard("....#..\n.......\n#......\n.......\n......#\n.......\n..#....")
        );
        assert_eq!("5", hard("#.###\n.##.#\n##.##\n.#.#.\n.##.#"));
        assert_eq!(
            "6",
            hard("..#....\n....#..\n.#....#\n...#...\n#....#.\n..#....\n....#..")
        );
        assert_eq!(
            "196",
            hard("#######\n#######\n#######\n#######\n#######\n#######\n#######")
        );
    }
}
