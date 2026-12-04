use aoc::helpers::Grid;

pub fn solve(input: &str) -> String {
    let grid = Grid::new(input);

    let mut count = 0;

    let is_tree = |i, j| -> bool {
        match grid.get(i, j) {
            Ok(b'#') => true,
            _ => false,
        }
    };

    for i1 in 0..grid.rows() {
        for j1 in 0..grid.cols() {
            if !is_tree(i1, j1) {
                continue;
            }
            for j2 in (j1 + 1)..grid.cols() {
                if !is_tree(i1, j2) {
                    continue;
                }

                let i2 = i1 + j2 - j1;
                if is_tree(i2, j1) && is_tree(i2, j2) {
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
