use std::collections::HashMap;

use anyhow::Context as _;
use itertools::Itertools;

pub fn easy(input: &str) -> String {
    let (x, y) = find(
        input.trim().lines().map(|line| {
            Location::try_from(line.trim()).expect(&format!("Failed to parse line {line:?}"))
        }),
        "SHOVEL",
    );
    format!("{x},{y}")
}

pub fn hard(input: &str) -> String {
    let (x, y) = find(
        input.trim().lines().map(|line| {
            Location::try_from(line.trim()).expect(&format!("Failed to parse line {line:?}"))
        }),
        "X",
    );
    format!("{x},{y}")
}

fn find<'a>(locations: impl IntoIterator<Item = Location<'a>>, needle: &str) -> (usize, usize) {
    let mut locations = Vec::from_iter(locations);
    let mut known_locations = HashMap::new();

    let location_count = locations.iter().map(|loc| loc.name).unique().count();

    for (idx, location) in locations.clone().into_iter().enumerate().rev() {
        let Location {
            name,
            position: Position::Coords(x, y),
        } = location
        else {
            continue;
        };
        known_locations.insert(name, (x, y));
        assert_eq!(locations.remove(idx), location, "Invariant broken");
    }

    loop {
        if let Some(coords) = known_locations.get(needle) {
            break *coords;
        }

        let mut found_any = false;
        for &location in &locations {
            match location.position {
                Position::Coords(x, y) => {
                    // Given absolute coordinates, it's easy.
                    found_any |= known_locations.insert(location.name, (x, y)).is_none();
                }
                Position::Offset(relative, x, y) => {
                    // Given a relative offset and either one, we can find the other.
                    if let Some((relative_x, relative_y)) = known_locations.get(relative) {
                        found_any |= known_locations
                            .insert(
                                location.name,
                                (
                                    relative_x.strict_add_signed(x),
                                    relative_y.strict_add_signed(y),
                                ),
                            )
                            .is_none();
                    }
                    if let Some((our_x, our_y)) = known_locations.get(location.name) {
                        found_any |= known_locations
                            .insert(
                                relative,
                                (our_x.strict_add_signed(-x), our_y.strict_add_signed(-y)),
                            )
                            .is_none();
                    }
                }
                Position::Midpoint(first, second) => {
                    // Given the two endpoints, we can find the midpoint.
                    if let Some((first_x, first_y)) = known_locations.get(first)
                        && let Some((second_x, second_y)) = known_locations.get(second)
                    {
                        found_any |= known_locations
                            .insert(
                                location.name,
                                (first_x.midpoint(*second_x), first_y.midpoint(*second_y)),
                            )
                            .is_none();
                    }
                    // Given the midpoint and one endpoint, we can find the other.
                    if let Some(&(our_x, our_y)) = known_locations.get(location.name) {
                        if let Some((first_x, first_y)) = known_locations.get(first) {
                            let second_x =
                                our_x.strict_add_signed(our_x.wrapping_sub(*first_x).cast_signed());
                            let second_y =
                                our_y.strict_add_signed(our_y.wrapping_sub(*first_y).cast_signed());
                            found_any |= known_locations
                                .insert(second, (second_x, second_y))
                                .is_none();
                        }
                        if let Some((second_x, second_y)) = known_locations.get(second) {
                            let first_x = our_x
                                .strict_add_signed(our_x.wrapping_sub(*second_x).cast_signed());
                            let first_y = our_y
                                .strict_add_signed(our_y.wrapping_sub(*second_y).cast_signed());
                            found_any |=
                                known_locations.insert(first, (first_x, first_y)).is_none();
                        }
                    }
                }
            };
        }

        if !found_any {
            panic!(
                "Unable to explore more, found {}/{}",
                known_locations.len(),
                location_count,
            );
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Location<'a> {
    name: &'a str,
    position: Position<'a>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Position<'a> {
    Coords(usize, usize),
    Offset(&'a str, isize, isize),
    Midpoint(&'a str, &'a str),
}
impl<'a> TryFrom<&'a str> for Location<'a> {
    type Error = anyhow::Error;

    fn try_from(value: &'a str) -> anyhow::Result<Self> {
        let mut words = value.split_whitespace();
        let name = words.next().context("Expected name at start of line")?;
        words.next(); // skip "is"
        let position = match words.next().context("Unexpected end of line")? {
            "at" => {
                let (x, y) = words
                    .next()
                    .context("Expected coordinates")?
                    .split_once(',')
                    .context("Missing comma in coordinates")?;
                let x = x.parse().context("Failed to parse x-coordinate")?;
                let y = y.parse().context("Failed to parse x-coordinate")?;
                Position::Coords(x, y)
            }
            "between" => {
                let first = words
                    .next()
                    .context("Expected name of first item between")?;
                words.next(); // skip "and"
                let second = words
                    .next()
                    .context("Expected name of second item between")?;
                Position::Midpoint(first, second)
            }
            coords => {
                let (x, y) = coords
                    .split_once(',')
                    .context("Missing comma in coordinates")?;
                let x = x.parse().context("Failed to parse x-coordinate")?;
                let y = y.parse().context("Failed to parse x-coordinate")?;
                words.next(); // skip "from"
                let relative = words
                    .next()
                    .context("Expected name for offset relative to")?;
                Position::Offset(relative, x, y)
            }
        };
        Ok(Self { name, position })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_easy() {
        assert_eq!(
            easy(
                "A is at 10606,13707\nB is +17,-161 from A\nC is -91,+60 from D\nE is at 10379,13888\nG is +0,-0 from H\nSHOVEL is between F and C\nF is at 9960,13817\nD is between E and B"
            ),
            "10185,13797"
        );
    }

    #[test]
    fn test_example_hard() {
        // assert_eq!(hard("[9] [*9] [/2] [1->9] [oct] [bksp]"), "35332647");
    }
}
