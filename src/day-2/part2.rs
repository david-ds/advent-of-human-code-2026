fn pos(c: char) -> usize {
    match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => unreachable!("unsupported character"),
    }
}

pub fn solve(input: &str) -> String {
    // pattern is: roygbv...
    let mut counters = [0u32; 6];

    for c in input.chars() {
        if c == '\n' {
            break;
        }
        counters[pos(c)] += 1
    }

    let mut result: u32 = 0;
    let mut i = 0;
    for j in 0..6 {
        if counters[j] > 0 {
            result += 6 - (j - i) as u32;
            result += 6 * (counters[j] - 1);
            i = j;
        }
    }

    result.to_string()
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn sample() {
        assert_eq!(solve("vrvbvg"), "33"); // re-arranged as rvvvbg: 6 + 5 + 6 + 6 + 5 + 5 = 33
    }
}
