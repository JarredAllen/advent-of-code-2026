mod aoc_lib;

fn main() {
    let session = aoc_lib::AocSession::from_env();

    let mut args = std::env::args_os().peekable();
    // Skip the name
    args.next();

    let submit = args.next_if_eq("--submit").is_some();

    let day = args
        .next()
        .expect("Missing day number")
        .to_string_lossy()
        .parse::<usize>()
        .expect("Failed to parse day number");
    let puzzle = args
        .next()
        .expect("Missing day number")
        .to_string_lossy()
        .parse::<aoc_lib::Puzzle>()
        .expect("Failed to parse which puzzle");

    let input = session.get_input(day);
    let answer = (DAYS[day.checked_sub(1).unwrap()][puzzle])(&input);
    println!("Day {day} {puzzle:?}: {answer}");

    if submit {
        let response = session.submit_solution(day, puzzle, &answer);
        println!("Server response: {response}");
    }
}

struct Day {
    easy: fn(&str) -> String,
    hard: fn(&str) -> String,
}
impl std::ops::Index<aoc_lib::Puzzle> for Day {
    type Output = fn(&str) -> String;

    fn index(&self, index: aoc_lib::Puzzle) -> &Self::Output {
        match index {
            aoc_lib::Puzzle::Easy => &self.easy,
            aoc_lib::Puzzle::Hard => &self.hard,
        }
    }
}

macro_rules! days {
    [$( $day:literal ),+] => {pastey::paste!(
        $( mod [< day $day >]; )+
        const DAYS: &[Day] = &[$(
            Day {
                easy: [< day $day >]::easy,
                hard: [< day $day >]::hard,
            },
        )+];
    );};
}
days![01, 02, 03, 04, 05, 06, 07, 08, 09, 10, 11];
