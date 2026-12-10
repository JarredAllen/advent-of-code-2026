use std::collections::{BinaryHeap, HashSet, VecDeque};

use itertools::Itertools;

pub fn easy(input: &str) -> String {
    input
        .trim()
        .split("\n\n")
        .map(Region::from_str)
        .map(|region| region.num_moves())
        .product::<u64>()
        .to_string()
}

pub fn hard(input: &str) -> String {
    input
        .trim()
        .split("\n\n")
        .map(Region::from_str)
        .map(|region| region.num_moves_broadcast())
        .product::<u64>()
        .to_string()
}

struct Region {
    passable: Vec<Vec<bool>>,
    robot_starts: Vec<(usize, usize)>,
    shelters: HashSet<(usize, usize)>,
}
impl Region {
    fn from_str(s: &str) -> Self {
        let mut robot_starts = Vec::new();
        let mut shelters = HashSet::new();
        let passable = s
            .trim()
            .lines()
            .enumerate()
            .map(|(row_idx, line)| {
                line.trim()
                    .chars()
                    .enumerate()
                    .map(|(col_idx, c)| match c {
                        '#' => false,
                        '.' => true,
                        'S' => {
                            shelters.insert((row_idx, col_idx));
                            true
                        }
                        '@' => {
                            robot_starts.push((row_idx, col_idx));
                            true
                        }
                        _ => panic!("Unexpected character in line: {c:?}"),
                    })
                    .collect_vec()
            })
            .collect_vec();
        Self {
            passable,
            robot_starts,
            shelters,
        }
    }

    fn num_moves(&self) -> u64 {
        let mut total_moves = 0;
        for &(robot_x, robot_y) in &self.robot_starts {
            let mut queue = VecDeque::new();
            queue.push_back(((robot_x, robot_y), 0));
            let mut seen = HashSet::new();
            seen.insert((robot_x, robot_y));
            let distance = 'dijkstra_loop: loop {
                let Some(((next_x, next_y), distance)) = queue.pop_front() else {
                    unreachable!("Emptied the queue")
                };
                if self.shelters.contains(&(next_x, next_y)) {
                    break 'dijkstra_loop distance;
                }
                if next_x > 0
                    && !seen.contains(&(next_x - 1, next_y))
                    && self.passable[next_x - 1][next_y]
                {
                    queue.push_back(((next_x - 1, next_y), distance + 1));
                    seen.insert((next_x - 1, next_y));
                }
                if next_x < self.passable.len() - 1
                    && !seen.contains(&(next_x + 1, next_y))
                    && self.passable[next_x + 1][next_y]
                {
                    queue.push_back(((next_x + 1, next_y), distance + 1));
                    seen.insert((next_x + 1, next_y));
                }
                if next_y > 0
                    && !seen.contains(&(next_x, next_y - 1))
                    && self.passable[next_x][next_y - 1]
                {
                    queue.push_back(((next_x, next_y - 1), distance + 1));
                    seen.insert((next_x, next_y - 1));
                }
                if next_y < self.passable[next_x].len() - 1
                    && !seen.contains(&(next_x, next_y + 1))
                    && self.passable[next_x][next_y + 1]
                {
                    queue.push_back(((next_x, next_y + 1), distance + 1));
                    seen.insert((next_x, next_y + 1));
                }
            };
            total_moves += distance;
        }
        total_moves
    }

    /// Heuristic for use in A* algorithm in [`Self::num_moves_broadcast`].
    fn broadcast_heuristic(&self, robot_positions: &[(usize, usize)]) -> u64 {
        robot_positions
            .iter()
            .map(|&(pos_x, pos_y)| {
                self.shelters
                    .iter()
                    .map(|&(shelter_x, shelter_y)| {
                        pos_x.abs_diff(shelter_x) + pos_y.abs_diff(shelter_y)
                    })
                    .min()
                    .unwrap() as u64
            })
            .max()
            .unwrap()
    }

    fn num_moves_broadcast(&self) -> u64 {
        let mut queue = BinaryHeap::new();
        queue.push((
            // It's a max-heap, so invert the values.
            -self.broadcast_heuristic(&self.robot_starts).cast_signed(),
            0_i64,
            self.robot_starts.clone(),
        ));
        let mut seen = HashSet::new();
        seen.insert(self.robot_starts.clone());
        while let Some((_heuristic, neg_distance, robot_positions)) = queue.pop() {
            if robot_positions
                .iter()
                .all(|pos| self.shelters.contains(pos))
            {
                return (-neg_distance).cast_unsigned();
            }

            let mut try_move = |x_map: fn(usize) -> usize, y_map: fn(usize) -> usize| {
                let mut moved = robot_positions.clone();
                for (x, y) in &mut moved {
                    // Let's use that the regions are all surrounded by barriers.
                    if self.passable[x_map(*x)][y_map(*y)] {
                        *x = x_map(*x);
                        *y = y_map(*y);
                    }
                }
                if !seen.contains(&moved) {
                    queue.push((
                        // It's a max-heap, so invert the values.
                        -self.broadcast_heuristic(&moved).cast_signed() + neg_distance - 1,
                        neg_distance - 1,
                        moved.clone(),
                    ));
                    seen.insert(moved);
                }
            };
            try_move(|x| x - 1, |y| y);
            try_move(|x| x + 1, |y| y);
            try_move(|x| x, |y| y - 1);
            try_move(|x| x, |y| y + 1);
        }
        unreachable!("Out of move sequences, tried:\n{seen:?}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_easy() {
        assert_eq!(
            easy(
                "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n##################\n\n#########################\n#@..#.#@....#@..#.#@....#\n#.###.#.#####.#.#.#####.#\n#.....#.#...#.#.#.#.#...#\n#####.#.#.###.###.#.#.###\n#....S#....S#....S#....S#\n########################\n\n#########################\n#@..#...#@....#.#@......#\n#.#.#.#.#.#####.#.#.#####\n#.#...#.#.#.....#.#.....#\n#.#######.#.###.#.#####.#\n#...#...#.#...#.#.#...#.#\n#.#.#.###.###.#.#.###.#.#\n#.#....S#.....#S#...#..S#\n#########################"
            ),
            "48384",
        );
    }

    #[test]
    fn test_example_hard() {
        assert_eq!(
            hard(
                "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n###################"
            ),
            "21",
        );
        assert_eq!(
            hard(
                "###################\n#@#...#@....#@....#\n#.#.#.#.###.#.#####\n#...#.#.#.#.#.#...#\n#.#####.#.#.#.#.#.#\n#....S#...#S#...#S#\n##################\n\n#########################\n#@..#.#@....#@..#.#@....#\n#.###.#.#####.#.#.#####.#\n#.....#.#...#.#.#.#.#...#\n#####.#.#.###.###.#.#.###\n#....S#....S#....S#....S#\n########################\n\n#########################\n#@..#...#@....#.#@......#\n#.#.#.#.#.#####.#.#.#####\n#.#...#.#.#.....#.#.....#\n#.#######.#.###.#.#####.#\n#...#...#.#...#.#.#...#.#\n#.#.#.###.###.#.#.###.#.#\n#.#....S#.....#S#...#..S#\n#########################"
            ),
            (21 * 16 * 34).to_string(),
        );
    }
}
