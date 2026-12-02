/// A helper for navigating the Advent of Code site.
pub struct AocSession {
    session_cookie: Box<str>,
    year: u32,
}
impl AocSession {
    /// Construct from an `AOC_SESSION` environment variable holding the user's session cookie.
    pub fn from_env() -> Self {
        let session_cookie = std::env::var_os("AOC_SESSION")
            .expect("Please provide `AOC_SESSION` env var with AoC session cookie")
            .to_string_lossy()
            .into_owned()
            .into_boxed_str();
        Self {
            session_cookie,
            year: 2026,
        }
    }

    /// Fetch the given problem's input.
    pub fn get_input(&self, day: usize) -> String {
        ureq::get(format!(
            "https://adventofcode.com/{}/day/{day}/input",
            self.year
        ))
        .header("Cookie", format!("session={}", self.session_cookie))
        .call()
        .expect("Failed to get input")
        .body_mut()
        .read_to_string()
        .expect("Failed to read full input")
    }

    /// Submit the given solution, and return the server's response.
    pub fn submit_solution(&self, day: usize, puzzle: Puzzle, answer: &str) -> String {
        let response = ureq::post(format!(
            "https://adventofcode.com/{}/day/{day}/answer",
            self.year
        ))
        .header("Cookie", format!("session={}", self.session_cookie))
        .content_type("application/x-www-form-urlencoded")
        .send(format!(
            "level={}&answer={answer}",
            match puzzle {
                Puzzle::Easy => "1",
                Puzzle::Hard => "2",
            },
        ))
        .expect("Failed to submit solution")
        .body_mut()
        .read_to_string()
        .expect("Failed to read submission response");
        let response_dom = tl::parse(&response, tl::ParserOptions::default())
            .expect("Failed to parse returned HTML");
        let response_parser = response_dom.parser();
        let response_node = response_dom
            .children()
            .iter()
            .filter_map(|child| match child.get(response_parser) {
                Some(tl::Node::Tag(tag)) => Some(tag),
                _ => None,
            })
            .next()
            .unwrap()
            .children()
            .all(response_parser)
            .iter()
            .find_map(|child| {
                let tag = match child {
                    tl::Node::Tag(tag) => tag,
                    _ => return None,
                };
                (tag.name().as_bytes() == b"main").then_some(tag)
            })
            .expect("Missing expected `<main>` in response");
        let response_prose = response_node
            .children()
            .all(response_parser)
            .iter()
            .find_map(|child| {
                let tag = match child {
                    tl::Node::Tag(tag) => tag,
                    _ => return None,
                };
                (tag.name().as_bytes() == b"article").then_some(tag)
            })
            .expect("Missing expected `<article>` in response")
            .inner_text(response_parser);
        let response_prose = if let Some(rbrace_idx) = response_prose.rfind(" [Return") {
            response_prose[..rbrace_idx].to_owned()
        } else {
            response_prose.into_owned()
        };
        let response_prose = if let Some(rbrace_idx) = response_prose.rfind(" [Share") {
            response_prose[..rbrace_idx].to_owned()
        } else {
            response_prose
        };
        let response_prose = if let Some(rbrace_idx) = response_prose.rfind(" [Continue") {
            response_prose[..rbrace_idx].to_owned()
        } else {
            response_prose
        };
        response_prose.replace("\n", " ").replace("  ", " ")
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Puzzle {
    Easy,
    Hard,
}
impl std::str::FromStr for Puzzle {
    type Err = PuzzleFromStrError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "easy" => Ok(Self::Easy),
            "hard" => Ok(Self::Hard),
            _ => Err(PuzzleFromStrError),
        }
    }
}
#[derive(Debug)]
pub struct PuzzleFromStrError;
