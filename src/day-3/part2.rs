use aoc::helpers::Grid;

pub fn solve(input: &str) -> String {
    let grid = Grid::new(input);

    let tree_positions: Vec<(isize, isize)> = grid
        .iter()
        .filter_map(|((x, y), val)| {
            if val == b'.' {
                return None;
            }
            Some((x as isize, y as isize))
        })
        .collect();

    let is_tree = |i: isize, j: isize| -> bool {
        if i < 0 || j < 0 {
            return false;
        }
        match grid.get(i as usize, j as usize) {
            Ok(b'#') => true,
            _ => false,
        }
    };

    let mut count = 0;
    for pos1 in 0..tree_positions.len() {
        for pos2 in (pos1 + 1)..tree_positions.len() {
            let (i1, j1) = tree_positions[pos1];
            let (i2, j2) = tree_positions[pos2];

            // let's construct the square from these two first points
            let di = i2 - i1;
            let dj = j2 - j1;
            let (i3, j3) = (i2 + dj, j2 - di);
            let (i4, j4) = (i3 - di, j3 - dj);
            if (i3, j3) < (i1, j1) || (i4, j4) < (i1, j1) {
                // Let's dedupe the squares
                // we only counts the ones where (i1,j1) correspond to the lexicographically smallest (row, column) point
                continue;
            }

            if !is_tree(i3, j3) || !is_tree(i4, j4) {
                // and now let's make sure it's a complete squares and the 4 points belong to the grid
                continue;
            }
            count += 1;
        }
    }
    count.to_string()
}

#[cfg(test)]
mod tests {
    use super::solve;

    #[test]
    fn sample() {
        let input = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#
";
        assert_eq!(solve(input), "6");
    }
}
