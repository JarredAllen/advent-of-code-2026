use std::collections::{HashMap, HashSet};

use itertools::Itertools;

pub fn easy(input: &str) -> String {
    let grid = map_grid(input.trim().lines().map(|line| {
        let (src, dests) = line.trim().split_once('-').unwrap();
        (
            src.parse::<u32>().unwrap(),
            dests.split(',').map(|dest| dest.parse::<u32>().unwrap()),
        )
    }));

    let center = grid[grid.len() / 2][grid[0].len() / 2];
    center.to_string()
}

pub fn hard(input: &str) -> String {
    let grid = map_grid(input.trim().lines().map(|line| {
        let (src, dests) = line.trim().split_once('-').unwrap();
        (
            src.parse::<u32>().unwrap(),
            dests.split(',').map(|dest| dest.parse::<u32>().unwrap()),
        )
    }));

    #[derive(Debug, Clone, Copy)]
    enum Orientation {
        Identity,
        Rotate1,
        Rotate2,
        Rotate3,
        Flip,
        FlipRotate1,
        FlipRotate2,
        FlipRotate3,
    }
    impl Orientation {
        fn map_offset(self, (offset_x, offset_y): (isize, isize)) -> (isize, isize) {
            match self {
                Self::Identity => (offset_x, offset_y),
                Self::Rotate1 => (offset_y, -offset_x),
                Self::Rotate2 => (-offset_x, -offset_y),
                Self::Rotate3 => (-offset_y, offset_x),
                Self::Flip => (offset_x, -offset_y),
                Self::FlipRotate1 => (-offset_y, -offset_x),
                Self::FlipRotate2 => (-offset_x, offset_y),
                Self::FlipRotate3 => (offset_y, offset_x),
            }
        }
    }

    fn coordinate_offset(a: (usize, usize), b: (usize, usize)) -> (isize, isize) {
        (
            a.0.wrapping_sub(b.0).cast_signed(),
            a.1.wrapping_sub(b.1).cast_signed(),
        )
    }

    let id1_coords = find_in_grid(&grid, 1);
    let id2_coords = find_in_grid(&grid, 2);
    let id3_coords = find_in_grid(&grid, 3);

    let orientation = [
        Orientation::Identity,
        Orientation::Rotate1,
        Orientation::Rotate2,
        Orientation::Rotate3,
        Orientation::Flip,
        Orientation::FlipRotate1,
        Orientation::FlipRotate2,
        Orientation::FlipRotate3,
    ]
    .into_iter()
    .find(|orientation| {
        orientation.map_offset(coordinate_offset(id1_coords, id2_coords)) == (-18, 29)
            && orientation.map_offset(coordinate_offset(id1_coords, id3_coords)) == (9, 5)
    })
    .unwrap();

    let target_coords = find_in_grid(&grid, 2026);
    let delta = orientation.map_offset(coordinate_offset(id1_coords, target_coords));

    format!("{},{}", 47 + delta.0, 30 + delta.1)
}

fn find_in_grid(grid: &[Vec<u32>], needle: u32) -> (usize, usize) {
    grid.iter()
        .enumerate()
        .find_map(|(row_idx, row)| {
            row.iter()
                .enumerate()
                .find(|&(_, &val)| val == needle)
                .map(move |(col_idx, _)| (row_idx, col_idx))
        })
        .unwrap()
}

fn map_grid(
    connection_iter: impl IntoIterator<Item = (u32, impl Iterator<Item = u32>)>,
) -> Vec<Vec<u32>> {
    let mut connections: HashMap<u32, Vec<u32>> = HashMap::new();
    for (src, dests) in connection_iter {
        for dest in dests {
            connections.entry(src).or_default().push(dest);
            connections.entry(dest).or_default().push(src);
        }
    }

    let grid_len = connections.len().isqrt();
    assert_eq!(
        grid_len.pow(2),
        connections.len(),
        "Found non-perfect-square length"
    );

    let mut grid = Vec::from_iter(core::iter::repeat_with(|| vec![0; grid_len]).take(grid_len));

    // Step 1:
    // Find the corners, which are the only elements with 2 connections. We arbitrarily pick one
    // corner to be `(0,0)`.
    let mut corners = connections
        .iter()
        .filter(|(_, neighbors)| neighbors.len() == 2)
        .map(|(key, _)| *key)
        .collect_vec();
    assert_eq!(corners.len(), 4);
    let first_corner = corners.pop().unwrap();
    grid[0][0] = first_corner;

    // Step 2:
    // Use Dijkstra's algorithm to place the corners correctly:
    // Two other corners will have a path of length `grid_len`, and can be placed arbitrarily at the
    // adjacent corners. The other one will have a path of length `2*grid_len`, and is placed at the
    // far corner.
    //
    // Finding those paths gives us the first row and column for free, we'll take them.

    for other_corner in corners {
        let path = connection_map_dijkstra(first_corner, other_corner, &connections);
        if path.len() == grid_len {
            if grid[0][grid_len - 1] == 0 {
                grid[0] = path;
            } else {
                assert_eq!(grid[grid_len - 1][0], 0);
                for (grid_row, elem) in grid.iter_mut().zip(path) {
                    grid_row[0] = elem;
                }
            }
        } else {
            assert_eq!(grid[grid_len - 1][grid_len - 1], 0);
            grid[grid_len - 1][grid_len - 1] = other_corner;
        }
    }

    // Step 3:
    // Use Dijkstra's again to find the last row.
    grid[grid_len - 1] = connection_map_dijkstra(
        grid[grid_len - 1][0],
        grid[grid_len - 1][grid_len - 1],
        &connections,
    );

    // Step 4:
    // Now that we have the first and last rows, we can fill in the remaining columns.

    for column_idx in 1..grid_len {
        let column_elems = connection_map_dijkstra(
            grid[0][column_idx],
            grid[grid_len - 1][column_idx],
            &connections,
        );
        for (grid_row, elem) in grid.iter_mut().zip(column_elems) {
            grid_row[column_idx] = elem;
        }
    }

    return grid;
}

fn connection_map_dijkstra(src: u32, dest: u32, connections: &HashMap<u32, Vec<u32>>) -> Vec<u32> {
    let mut seen = HashSet::new();
    let mut frontier = HashMap::new();
    seen.insert(src);
    frontier.insert(src, vec![src]);
    loop {
        let mut next_frontier = HashMap::new();

        for (node, path) in &frontier {
            for next_node in connections.get(node).iter().copied().flatten() {
                if seen.contains(next_node) {
                    continue;
                }
                next_frontier.insert(
                    *next_node,
                    path.iter().copied().chain([*next_node]).collect_vec(),
                );
            }
        }

        if let Some(path) = next_frontier.remove(&dest) {
            return path;
        }
        frontier = next_frontier;
        seen.extend(frontier.keys().copied());
        if frontier.len() == 0 {
            println!("Finding path from {src} to {dest}");
            unreachable!("Empty frontier - is the graph connected?");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_easy() {
        assert_eq!("6", easy("7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3"));
    }

    #[test]
    #[ignore = "They didn't give sample data that works without adding new parameters I don't need"]
    fn test_example_hard() {}
}
