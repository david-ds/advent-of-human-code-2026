pub fn solve(input: &str) -> String {
    let rows = input.bytes().filter(|&x| x == b'\n').count();
    let cols = input.bytes().position(|x| x == b'\n').unwrap();

    let mut grid = vec![vec![false; cols]; rows];
    let mut i = 0;
    let mut j = 0;
    for b in input.bytes() {
        match b {
            b'.' => {
                grid[i][j] = false;
                j += 1;
            }
            b'#' => {
                grid[i][j] = true;
                j += 1;
            }
            b'\n' => {
                i += 1;
                j = 0;
            }
            _ => unreachable!(),
        }
    }

    let mut count = 0;
    for i1 in 0..rows {
        for j1 in 0..cols {
            if !grid[i1][j1] {
                continue;
            }
            for j2 in (j1 + 1)..cols {
                // let's check if the square exists
                let i2 = i1 + j2 - j1;
                if grid[i1][j2] && i2 < rows && grid[i2][j1] && grid[i2][j2] {
                    count += 1
                }
            }
        }
    }
    count.to_string()
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn sample() {
        let input = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
";
        assert_eq!(solve(input), "2");
    }
}
