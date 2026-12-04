pub fn solve(input: &str) -> String {
    let new_input: String = input.chars().filter(|&x| x != '\n').collect();
    solve_line(new_input.as_str()).to_string()
}

// returns the unique number of colors in the line
fn count_unique_colors(line: &str) -> usize {
    let mut registers = [false; 6];
    let from_color = |b| -> usize {
        match b {
            b'r' => 0,
            b'o' => 1,
            b'y' => 2,
            b'g' => 3,
            b'b' => 4,
            b'v' => 5,
            _ => unreachable!(),
        }
    };
    for &b in line.as_bytes() {
        if b == b'?' {
            continue;
        }
        let x = from_color(b);
        registers[x] = true;
    }
    registers.iter().filter(|&x| *x).count()
}

fn solve_line(line: &str) -> usize {
    // red (r), orange (o), yellow (y), green (g), blue (b), and violet (v)

    let unique_colors = count_unique_colors(line);
    // simple cases: if there is at most one color in the constraints
    // the instruction could be just that color
    if unique_colors <= 1 {
        return 1;
    }

    // the pattern length must be at least the number of unique colors
    // from there, let's see if the smallest pattern has conflicting constraints
    // if it has, increase the pattern length
    let mut constraints = vec![b'0'; line.len()]; // '0' means no constraint
    for pattern_len in unique_colors..line.len() {
        let mut has_conflict = false;
        constraints[0..pattern_len].fill(b'0');
        for (idx, b) in line.bytes().enumerate() {
            if b == b'?' {
                continue;
            }
            if constraints[idx % pattern_len] != b && constraints[idx % pattern_len] != b'0' {
                // we found an incompatible constraint for the pattern, we can stop here
                // and try a larger pattern next
                has_conflict = true;
                break;
            }
            constraints[idx % pattern_len] = b;
        }
        if !has_conflict {
            return pattern_len;
        }
    }
    // worst case, the instrutions with the full input will work
    line.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve_line() {
        assert_eq!(solve_line("????"), 1);
        assert_eq!(solve_line("?b??"), 1);
        assert_eq!(solve_line("?b?b"), 1);
        assert_eq!(solve_line("ob?b"), 2);

        assert_eq!(solve_line("rgbrgbrgbr"), 3);
        assert_eq!(solve_line("?rv"), 2);
    }
}
