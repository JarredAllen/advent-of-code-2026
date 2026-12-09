use itertools::Itertools;

pub fn easy(input: &str) -> String {
    let mut grid = input
        .trim()
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| TraceTile::from_char(c).unwrap())
                .collect_vec()
        })
        .collect_vec();

    if !flood_fill_local_constraints(&mut grid) {
        panic!(
            "Flood fill failed, left with grid:\n{}",
            display_grid(&grid),
        );
    }

    print_time_for_grid(&grid).to_string()
}

pub fn hard(input: &str) -> String {
    let mut grid = input
        .trim()
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| TraceTile::from_char(c).unwrap())
                .collect_vec()
        })
        .collect_vec();

    let og_grid = grid.clone();

    flood_fill_global_constraints(&mut grid);

    assert!(
        !grid_has_isolated_component(&grid),
        "Returned something with isolated components",
    );
    assert!(
        grid.iter().all(|row| !row.contains(&TraceTile::Unknown)),
        "Returned something not completed",
    );

    for (og_row, row) in og_grid.iter().zip(&grid) {
        for (&og_cell, &cell) in og_row.iter().zip(row) {
            assert!(
                og_cell == TraceTile::Unknown || og_cell == cell,
                "Rewrote existing input",
            );
        }
    }

    assert_grid_connection_consistency(&grid);

    print_time_for_grid(&grid).to_string()
}

#[track_caller]
fn assert_grid_connection_consistency(grid: &[Vec<TraceTile>]) {
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid[row_idx].len() {
            if row_idx < grid.len() - 1 {
                let down = grid[row_idx][col_idx].connects_down();
                let up = grid[row_idx + 1][col_idx].connects_up();
                assert!(
                    down == Connection::Unknown || up == Connection::Unknown || down == up,
                    "Failed downward consistency at {row_idx},{col_idx} of:\n{}",
                    display_grid(&grid),
                );
            }
            if col_idx < grid[row_idx].len() - 1 {
                let right = grid[row_idx][col_idx].connects_right();
                let left = grid[row_idx][col_idx + 1].connects_left();
                assert!(
                    right == Connection::Unknown || left == Connection::Unknown || right == left,
                    "Failed rightward consistency at {row_idx},{col_idx} of:\n{}",
                    display_grid(&grid),
                );
            }
        }
    }
}

fn grid_has_isolated_component(grid: &[Vec<TraceTile>]) -> bool {
    let Some((start_row_idx, start_col_idx, _)) = grid
        .iter()
        .enumerate()
        .flat_map(|(row_idx, row)| {
            row.iter()
                .enumerate()
                .map(move |(col_idx, cell)| (row_idx, col_idx, cell))
        })
        .find(|(_, _, cell)| **cell != TraceTile::Obstruction)
    else {
        panic!("Grid full of obstructions?");
    };

    let mut swept_cells = (0..grid.len())
        .map(|_| vec![false; grid[0].len()])
        .collect_vec();

    // Pre-mark obstructions as swept.
    for row_idx in 0..grid.len() {
        for col_idx in 0..grid[row_idx].len() {
            if grid[row_idx][col_idx] == TraceTile::Obstruction {
                swept_cells[row_idx][col_idx] = true;
            }
        }
    }
    let mut queue = vec![(start_row_idx, start_col_idx)];

    while let Some((next_row_idx, next_col_idx)) = queue.pop() {
        let cell = grid[next_row_idx][next_col_idx];
        if cell.connects_up() != Connection::Obstructed
            && next_row_idx > 0
            && !swept_cells[next_row_idx - 1][next_col_idx]
        {
            queue.push((next_row_idx - 1, next_col_idx));
            swept_cells[next_row_idx - 1][next_col_idx] = true;
        }
        if cell.connects_down() != Connection::Obstructed
            && next_row_idx < grid.len() - 1
            && !swept_cells[next_row_idx + 1][next_col_idx]
        {
            queue.push((next_row_idx + 1, next_col_idx));
            swept_cells[next_row_idx + 1][next_col_idx] = true;
        }
        if cell.connects_left() != Connection::Obstructed
            && next_col_idx > 0
            && !swept_cells[next_row_idx][next_col_idx - 1]
        {
            queue.push((next_row_idx, next_col_idx - 1));
            swept_cells[next_row_idx][next_col_idx - 1] = true;
        }
        if cell.connects_right() != Connection::Obstructed
            && next_col_idx < grid[next_row_idx].len() - 1
            && !swept_cells[next_row_idx][next_col_idx + 1]
        {
            queue.push((next_row_idx, next_col_idx + 1));
            swept_cells[next_row_idx][next_col_idx + 1] = true;
        }
    }

    swept_cells
        .iter()
        .any(|row_sweep| row_sweep.contains(&false))
}

fn flood_fill_global_constraints(grid: &mut Vec<Vec<TraceTile>>) -> bool {
    assert_grid_connection_consistency(grid);
    if !flood_fill_local_constraints(grid) {
        return false;
    }
    assert_grid_connection_consistency(grid);

    if grid_has_isolated_component(grid) {
        return false;
    }

    // By taking the first cell, we know above and left are filled in, so there are at most 2
    // options possible. Because the local flood fill stopped, we know there must be at least 2
    // options possible. This is the best branching factor we can rely on.
    //
    // Hopefully, the flood fill is effective enough and the decisions reach a loop soon enough that
    // the branching is sufficiently constrained.
    let Some((decide_row_idx, decide_col_idx, _)) = grid
        .iter()
        .enumerate()
        .flat_map(|(row_idx, row)| {
            row.iter()
                .enumerate()
                .map(move |(col_idx, cell)| (row_idx, col_idx, cell))
        })
        .find(|(_, _, cell)| **cell == TraceTile::Unknown)
    else {
        // If no cells are unknown, then we know the solution.
        return true;
    };

    // Now we iterate through the possible connections
    let connected_above = if decide_row_idx >= 1 {
        grid[decide_row_idx - 1][decide_col_idx].connects_down()
    } else {
        Connection::Obstructed
    };
    let connected_below = if decide_row_idx < grid.len() - 1 {
        grid[decide_row_idx + 1][decide_col_idx].connects_up()
    } else {
        Connection::Obstructed
    };
    let connected_left = if decide_col_idx >= 1 {
        grid[decide_row_idx][decide_col_idx - 1].connects_right()
    } else {
        Connection::Obstructed
    };
    let connected_right = if decide_col_idx < grid[decide_row_idx].len() - 1 {
        grid[decide_row_idx][decide_col_idx + 1].connects_left()
    } else {
        Connection::Obstructed
    };

    if connected_above != Connection::Obstructed
        && connected_below != Connection::Obstructed
        && connected_left != Connection::Connected
        && connected_right != Connection::Connected
    {
        let mut new_grid = grid.clone();
        new_grid[decide_row_idx][decide_col_idx] = TraceTile::Vertical;
        if flood_fill_global_constraints(&mut new_grid) {
            *grid = new_grid;
            return true;
        }
    }
    if connected_above != Connection::Connected
        && connected_below != Connection::Connected
        && connected_left != Connection::Obstructed
        && connected_right != Connection::Obstructed
    {
        let mut new_grid = grid.clone();
        new_grid[decide_row_idx][decide_col_idx] = TraceTile::Horizontal;
        if flood_fill_global_constraints(&mut new_grid) {
            *grid = new_grid;
            return true;
        }
    }
    if connected_above != Connection::Connected
        && connected_below != Connection::Obstructed
        && connected_left != Connection::Obstructed
        && connected_right != Connection::Connected
    {
        let mut new_grid = grid.clone();
        new_grid[decide_row_idx][decide_col_idx] = TraceTile::DownLeft;
        if flood_fill_global_constraints(&mut new_grid) {
            *grid = new_grid;
            return true;
        }
    }
    if connected_above != Connection::Connected
        && connected_below != Connection::Obstructed
        && connected_left != Connection::Connected
        && connected_right != Connection::Obstructed
    {
        let mut new_grid = grid.clone();
        new_grid[decide_row_idx][decide_col_idx] = TraceTile::DownRight;
        if flood_fill_global_constraints(&mut new_grid) {
            *grid = new_grid;
            return true;
        }
    }
    if connected_above != Connection::Obstructed
        && connected_below != Connection::Connected
        && connected_left != Connection::Obstructed
        && connected_right != Connection::Connected
    {
        let mut new_grid = grid.clone();
        new_grid[decide_row_idx][decide_col_idx] = TraceTile::UpLeft;
        if flood_fill_global_constraints(&mut new_grid) {
            *grid = new_grid;
            return true;
        }
    }
    if connected_above != Connection::Obstructed
        && connected_below != Connection::Connected
        && connected_left != Connection::Connected
        && connected_right != Connection::Obstructed
    {
        let mut new_grid = grid.clone();
        new_grid[decide_row_idx][decide_col_idx] = TraceTile::UpRight;
        if flood_fill_global_constraints(&mut new_grid) {
            *grid = new_grid;
            return true;
        }
    }
    return false;
}

fn flood_fill_local_constraints(grid: &mut [Vec<TraceTile>]) -> bool {
    let mut print_time = print_time_for_grid(&grid);

    loop {
        for row_idx in 0..grid.len() {
            for col_idx in 0..grid[row_idx].len() {
                if grid[row_idx][col_idx] != TraceTile::Unknown {
                    continue;
                }
                let connected_above = if row_idx >= 1 {
                    grid[row_idx - 1][col_idx].connects_down()
                } else {
                    Connection::Obstructed
                };
                let connected_below = if row_idx < grid.len() - 1 {
                    grid[row_idx + 1][col_idx].connects_up()
                } else {
                    Connection::Obstructed
                };
                let connected_left = if col_idx >= 1 {
                    grid[row_idx][col_idx - 1].connects_right()
                } else {
                    Connection::Obstructed
                };
                let connected_right = if col_idx < grid[row_idx].len() - 1 {
                    grid[row_idx][col_idx + 1].connects_left()
                } else {
                    Connection::Obstructed
                };

                grid[row_idx][col_idx] = match (
                    connected_above,
                    connected_below,
                    connected_left,
                    connected_right,
                ) {
                    // 3 or 4 obstructed or connected should never happen.
                    (_, Connection::Obstructed, Connection::Obstructed, Connection::Obstructed)
                    | (Connection::Obstructed, _, Connection::Obstructed, Connection::Obstructed)
                    | (Connection::Obstructed, Connection::Obstructed, _, Connection::Obstructed)
                    | (Connection::Obstructed, Connection::Obstructed, Connection::Obstructed, _)
                    | (_, Connection::Connected, Connection::Connected, Connection::Connected)
                    | (Connection::Connected, _, Connection::Connected, Connection::Connected)
                    | (Connection::Connected, Connection::Connected, _, Connection::Connected)
                    | (Connection::Connected, Connection::Connected, Connection::Connected, _) => {
                        return false;
                    }
                    // If a pair is connected, we connect those two.
                    // If a pair is obstructed, then we connect the other two.
                    (_, _, Connection::Obstructed, Connection::Obstructed)
                    | (Connection::Connected, Connection::Connected, _, _) => TraceTile::Vertical,
                    (Connection::Obstructed, Connection::Obstructed, _, _)
                    | (_, _, Connection::Connected, Connection::Connected) => TraceTile::Horizontal,
                    (_, Connection::Obstructed, _, Connection::Obstructed)
                    | (Connection::Connected, _, Connection::Connected, _) => TraceTile::UpLeft,
                    (_, Connection::Obstructed, Connection::Obstructed, _)
                    | (Connection::Connected, _, _, Connection::Connected) => TraceTile::UpRight,
                    (Connection::Obstructed, _, _, Connection::Obstructed)
                    | (_, Connection::Connected, Connection::Connected, _) => TraceTile::DownLeft,
                    (Connection::Obstructed, _, Connection::Obstructed, _)
                    | (_, Connection::Connected, _, Connection::Connected) => TraceTile::DownRight,
                    // Otherwise, we can't decide yet.
                    _ => TraceTile::Unknown,
                };
            }
        }

        let next_print_time = print_time_for_grid(&grid);
        if next_print_time == print_time {
            return true;
        }
        print_time = next_print_time;
    }
}

fn print_time_for_grid(grid: &[Vec<TraceTile>]) -> u64 {
    let mut sum = 0;
    for (row_idx, row) in grid.iter().enumerate() {
        for (col_idx, cell) in row.iter().enumerate() {
            sum += cell.base_print_time() * (1 + row_idx as u64 + 1000 * col_idx as u64)
        }
    }
    sum
}

fn display_grid(grid: &[Vec<TraceTile>]) -> impl core::fmt::Display {
    core::fmt::from_fn(move |f| {
        use core::fmt::Write;
        for row in grid {
            for cell in row {
                f.write_char(cell.display_char())?;
            }
            f.write_char('\n')?;
        }
        Ok(())
    })
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum TraceTile {
    Obstruction,
    Unknown,
    Horizontal,
    Vertical,
    DownRight,
    DownLeft,
    UpRight,
    UpLeft,
}
impl TraceTile {
    fn from_char(c: char) -> Option<Self> {
        Some(match c {
            '#' => Self::Obstruction,
            '.' => Self::Unknown,
            '|' => Self::Vertical,
            '-' => Self::Horizontal,
            'F' => Self::DownRight,
            '7' => Self::DownLeft,
            'L' => Self::UpRight,
            'J' => Self::UpLeft,
            _ => return None,
        })
    }
    fn display_char(self) -> char {
        match self {
            Self::Obstruction => '#',
            Self::Unknown => '.',
            Self::Vertical => '|',
            Self::Horizontal => '-',
            Self::DownRight => 'F',
            Self::DownLeft => '7',
            Self::UpRight => 'L',
            Self::UpLeft => 'J',
        }
    }

    fn base_print_time(self) -> u64 {
        match self {
            Self::Obstruction | Self::Unknown => 0,
            Self::Vertical => 2,
            Self::Horizontal => 3,
            Self::DownRight => 5,
            Self::DownLeft => 7,
            Self::UpRight => 11,
            Self::UpLeft => 13,
        }
    }

    fn connects_up(&self) -> Connection {
        match self {
            Self::Vertical | Self::UpLeft | Self::UpRight => Connection::Connected,
            Self::Unknown => Connection::Unknown,
            _ => Connection::Obstructed,
        }
    }
    fn connects_down(&self) -> Connection {
        match self {
            Self::Vertical | Self::DownLeft | Self::DownRight => Connection::Connected,
            Self::Unknown => Connection::Unknown,
            _ => Connection::Obstructed,
        }
    }
    fn connects_left(&self) -> Connection {
        match self {
            Self::Horizontal | Self::DownLeft | Self::UpLeft => Connection::Connected,
            Self::Unknown => Connection::Unknown,
            _ => Connection::Obstructed,
        }
    }
    fn connects_right(&self) -> Connection {
        match self {
            Self::Horizontal | Self::DownRight | Self::UpRight => Connection::Connected,
            Self::Unknown => Connection::Unknown,
            _ => Connection::Obstructed,
        }
    }
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Connection {
    Connected,
    Unknown,
    Obstructed,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_easy() {
        assert_eq!(easy("F-7\n|#|\nL-J"), "50104");
        assert_eq!(
            easy("...#..\n......\nF...F.\nL..7..\n......\n...#.."),
            "290521",
        );
        assert_eq!(
            easy(
                "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n.........."
            ),
            "1853455",
        );
    }

    #[test]
    fn test_example_hard() {
        assert_eq!(hard("F-7\n|#|\nL-J"), "50104");
        assert_eq!(
            hard("...#..\n......\nF...F.\nL..7..\n......\n...#.."),
            "662985",
        );
        assert_eq!(
            hard(
                "..........\n.|.F..|...\n..|....-..\n...L.F-..J\nL...#...-.\n.....-...|\n..7#L..|..\n|.........\n..||..-.-.\n.........."
            ),
            "2663193",
        );
    }
}
