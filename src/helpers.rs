//! Reusable functions for puzzle solutions.

pub struct Grid<'a> {
    bytes: &'a [u8],
    rows: usize,
    cols: usize,
}

impl<'a> Grid<'a> {
    pub fn new(s: &'a str) -> Self {
        let cols = s.bytes().position(|x| x == b'\n').unwrap();
        let rows = s.len().div_euclid(cols + 1);
        Grid {
            bytes: s.as_bytes(),
            rows: rows,
            cols: cols,
        }
    }

    pub fn get(&self, i: usize, j: usize) -> Result<u8, String> {
        // 1 2 3 \n
        // 4 5 6 \n
        if (i >= self.rows) || (j >= self.cols) {
            Err(String::from("out of bounds"))
        } else {
            let x = self.bytes[(i * (self.cols + 1) + j) as usize];
            Ok(x)
        }
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn iter(&self) -> impl Iterator<Item = ((usize, usize), u8)> {
        let (mut i, mut j): (usize, usize) = (0, 0);
        self.bytes.iter().filter_map(move |&x| {
            if x == b'\n' {
                return None;
            }
            let res = ((i, j), x);
            j += 1;
            if j == self.cols() {
                i += 1;
                j = 0;
            }
            Some(res)
        })
    }
}

// read_u64s assumes an input with one number per line
pub fn read_u64s(input: &str) -> impl Iterator<Item = u64> + '_ {
    let mut bytes = input.bytes();
    std::iter::from_fn(move || {
        let mut num: u64 = 0;
        for b in &mut bytes {
            match b {
                b'0'..=b'9' => {
                    num = 10 * num + (b - b'0') as u64;
                }
                b'\n' => return Some(num),
                _ => panic!("unsupported character"),
            }
        }
        None
    })
}

#[cfg(test)]
mod tests {
    use super::Grid;
    use super::read_u64s;

    #[test]
    fn test_read_u64() {
        assert_eq!(read_u64s("123\n").collect::<Vec<u64>>(), [123]);
        assert_eq!(read_u64s("123\n456\n").collect::<Vec<u64>>(), [123, 456]);
        assert_eq!(read_u64s("123\n123\n").collect::<Vec<u64>>(), [123, 123]);
    }

    #[test]
    fn test_grid() {
        let input = "123\n456\n";
        let grid = Grid::new(input);

        assert_eq!(grid.get(0, 0).unwrap(), b'1');
        assert_eq!(grid.get(0, 1).unwrap(), b'2');
        assert_eq!(grid.get(0, 2).unwrap(), b'3');
        assert_eq!(grid.get(1, 0).unwrap(), b'4');
        assert_eq!(grid.get(1, 1).unwrap(), b'5');
        assert_eq!(grid.get(1, 2).unwrap(), b'6');
    }

    #[test]
    fn test_grid_iter() {
        let input = "123\n456\n";
        let grid = Grid::new(input);

        let expected: Vec<((usize, usize), u8)> = vec![
            ((0, 0), b'1'),
            ((0, 1), b'2'),
            ((0, 2), b'3'),
            ((1, 0), b'4'),
            ((1, 1), b'5'),
            ((1, 2), b'6'),
        ];
        let result: Vec<((usize, usize), u8)> = grid.iter().collect();
        assert_eq!(expected, result);
    }
}
