use std::collections::HashMap;

#[derive(PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

impl Point {
    fn diff(&self, other: &Point) -> Point {
        Point {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
    fn plus(&self, other: &Point) -> Point {
        Point {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }
}

fn compute_adjacent_list(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut adjacent_list: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.lines() {
        let (raw_left, raw_right) = line.split_once('-').unwrap();
        let left: u32 = raw_left.parse().unwrap();
        let rights: Vec<u32> = raw_right
            .split(',')
            .map(|x| x.parse::<u32>().unwrap())
            .collect();
        for right in rights {
            adjacent_list.entry(left).or_insert(Vec::new()).push(right);
            adjacent_list.entry(right).or_insert(Vec::new()).push(left);
        }
    }
    adjacent_list
}
pub fn solve(input: &str) -> String {
    let mut adjacent_list = compute_adjacent_list(input);
    let target: u32 = 2026;

    // The light with ID 1 goes at coordinates 47,30.
    // The light with ID 2 goes at coordinates 29,59.
    // The light with ID 3 goes at coordinates 56,35.
    let l1 = Point { x: 47, y: 30 };
    let l2 = Point { x: 29, y: 59 };
    let l3 = Point { x: 56, y: 35 };

    let corners: Vec<u32> = adjacent_list
        .iter()
        .filter_map(|(&node, neighbors)| {
            if neighbors.len() == 2 {
                Some(node)
            } else {
                None
            }
        })
        .collect();
    if corners.len() != 4 {
        panic!("found {} corners", corners.len());
    }

    let dcorners: Vec<HashMap<u32, u32>> = corners
        .iter()
        .map(|&x| compute_dists(&mut adjacent_list, x))
        .collect();

    let width: i32 = *dcorners[0]
        .get(&corners[1])
        .unwrap()
        .min(dcorners[1].get(&corners[2]).unwrap())
        .min(dcorners[2].get(&corners[3]).unwrap()) as i32;

    for i1 in 0..4 {
        for i2 in 0..4 {
            let c2 = corners[i2];
            if *dcorners[i1].get(&c2).unwrap() != (width as u32) {
                continue;
            }
            // in the referential where c1=(0,0) and c2=(w,0)...
            // what's the position of each light even their distance to c1 and c2?

            let coords = |light_id: u32| -> Point {
                let d1 = *dcorners[i1].get(&light_id).unwrap() as i32;
                let d2 = *dcorners[i2].get(&light_id).unwrap() as i32;
                Point {
                    x: (d1 - d2 + width) / 2,
                    y: (d1 + d2 - width) / 2,
                }
            };

            let l1s = coords(1);
            let l2s = coords(2);
            let l3s = coords(3);

            if l1s.diff(&l2s) == l1.diff(&l2)
                && l1s.diff(&l3s) == l1.diff(&l3)
                && l2s.diff(&l3s) == l2.diff(&l3)
            {
                let translation = l1.diff(&l1s);
                let res = coords(target).plus(&translation);
                return format!("{},{}", res.x, res.y);
            }
        }
    }
    unreachable!();
}

fn compute_dists(adjacent_list: &mut HashMap<u32, Vec<u32>>, source: u32) -> HashMap<u32, u32> {
    let mut resp: HashMap<u32, u32> = HashMap::new();
    let mut to_visit: Vec<(u32, u32)> = Vec::new();
    to_visit.push((0, source));

    while let Some((dist, node)) = to_visit.pop() {
        resp.entry(node)
            .and_modify(|val| {
                if dist < *val {
                    *val = dist;
                }
            })
            .or_insert(dist);
        for neighbor in adjacent_list.entry(node).or_default() {
            if !resp.contains_key(&neighbor)
                || (resp.contains_key(&neighbor) && dist + 1 < *resp.get(&neighbor).unwrap())
            {
                to_visit.push((dist + 1, *neighbor));
            }
        }
    }
    resp
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_adjacent_list() {
        let input = "7-8\n6-9,8\n1-4,6\n5-7,6,2\n9-2,4\n3-1\n8-3\n";
        // 4--9--2
        // |  |  |
        // 1--6--5
        // |  |  |
        // 3--8--7

        let mut adjacent_list = compute_adjacent_list(input);
        assert_eq!(adjacent_list.get(&4).unwrap().len(), 2);
        assert_eq!(adjacent_list.get(&6).unwrap().len(), 4);

        let dists = compute_dists(&mut adjacent_list, 5);
        assert_eq!(*dists.get(&1).unwrap(), 2);
        assert_eq!(*dists.get(&6).unwrap(), 1);
        assert_eq!(*dists.get(&2).unwrap(), 1);
        assert_eq!(*dists.get(&5).unwrap(), 0);
    }
}
