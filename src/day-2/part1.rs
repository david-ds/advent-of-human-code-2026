fn dist(start: char, end: char) -> u32 {
    let pos = |c: char| -> u32 {
        match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unimplemented!("unsupported character"),
        }
    };
    let start_pos = pos(start);
    let end_pos = pos(end);
    if end_pos > start_pos {
        end_pos - start_pos
    } else {
        end_pos + 6 - start_pos
    }
}

pub fn solve(input: &str) -> String {
    // roygbv...

    let mut result: u32 = 0;
    let mut cur: char = 'r';
    for c in input.chars() {
        if c == '\n' {
            break;
        }
        result += dist(cur, c);
        cur = c
    }
    result.to_string()
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    #[ignore = "fill in the sample and implement solve first"]
    fn sample() {
        let input = "sample input";
        assert_eq!(solve(input), "expected answer");
    }
}
