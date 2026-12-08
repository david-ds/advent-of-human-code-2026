use std::collections::HashMap;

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

    let corners: Vec<u32> = adjacent_list
        .iter()
        .filter_map(|(&k, v)| if v.len() == 2 { Some(k) } else { None })
        .collect();

    if corners.len() != 4 {
        panic!("unexpected number of corners");
    }

    // the light at the center is the one that is at equal distance to each corner..
    let dist_maps: Vec<HashMap<u32, u32>> = corners
        .iter()
        .map(|&x| compute_dists(&mut adjacent_list, x))
        .collect();

    for &node in adjacent_list.keys() {
        let vals: Vec<u32> = dist_maps.iter().map(|d| *d.get(&node).unwrap()).collect();
        if vals.len() != 4 {
            panic!("unexpected number of vals");
        }
        if vals.iter().all(|&x| x == vals[0]) {
            return node.to_string();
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
