fn min_barcode_icount(c: impl IntoIterator<Item = char>) -> usize {
    let colors = Vec::from_iter(c);
    'icount_loop: for ilen in 1.. {
        let mut bins = vec![None; ilen];
        for (idx, c) in colors.iter().enumerate() {
            if *c == '?' {
                continue;
            }
            let slot = &mut bins[idx % ilen];
            match slot {
                Some(slot_color) if *slot_color == c => {}
                Some(_) => continue 'icount_loop,
                None => *slot = Some(c),
            }
        }
        return ilen;
    }
    unreachable!("Should have found a length")
}

pub fn easy(input: &str) -> String {
    input
        .trim()
        .lines()
        .map(|line| min_barcode_icount(line.trim().chars()))
        .sum::<usize>()
        .to_string()
}

pub fn hard(input: &str) -> String {
    min_barcode_icount(input.chars().filter(|c| !c.is_ascii_whitespace())).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_easy() {
        assert_eq!("3", easy("rgbrgbrgbr\n"));
        assert_eq!("2", easy("?rv"));
        assert_eq!(
            "16",
            easy("rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???")
        );
    }

    #[test]
    fn test_example_hard() {
        assert_eq!(
            "16",
            hard("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r")
        );
        assert_eq!(
            "16",
            hard(
                "rro??\n?g\n?g???\n??r?????\n??g?\n??\nyy?v?o\n???v\nb?g??\n?y??v?or\n????r?o\n??\n?????\n?r??v?r\n"
            )
        );
    }
}
