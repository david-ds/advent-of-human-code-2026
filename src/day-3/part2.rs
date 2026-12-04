use std::collections::HashSet;

pub fn solve(input: &str) -> String {
    // we keep both a (sorted) list of points to have a way to iterate on a sorted list
    // and a set of points for O(1) lookups
    let mut points_list: Vec<(isize, isize)> = Vec::new();
    let mut points_set: HashSet<(isize, isize)> = HashSet::new();
    let mut i = 0;
    let mut j = 0;
    for b in input.bytes() {
        match b {
            b'.' => {
                j += 1;
            }
            b'#' => {
                points_list.push((i, j));
                points_set.insert((i, j));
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
    for pos1 in 0..points_list.len() {
        for pos2 in (pos1 + 1)..points_list.len() {
            let (i1, j1) = points_list[pos1];
            let (i2, j2) = points_list[pos2];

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

            if !points_set.contains(&(i3, j3)) || !points_set.contains(&(i4, j4)) {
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
