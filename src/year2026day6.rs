use std::collections::{HashMap, HashSet};

fn parse_data(data: &str) -> HashMap<usize, HashSet<usize>> {
    let mut result = HashMap::new();
    for row in data.split("\n").filter(|row| !row.is_empty()) {
        let elements = row.split("-").collect::<Vec<_>>();
        let node1 = elements[0].parse::<usize>().unwrap();
        for node2 in elements[1]
            .trim()
            .split(",")
            .map(|e| e.parse::<usize>().unwrap())
        {
            result
                .entry(node1)
                .and_modify(|nodes: &mut HashSet<usize>| {
                    nodes.insert(node2);
                })
                .or_insert(HashSet::from([node2]));
            result
                .entry(node2)
                .and_modify(|nodes: &mut HashSet<usize>| {
                    nodes.insert(node1);
                })
                .or_insert(HashSet::from([node1]));
        }
    }
    result
}

#[derive(PartialEq, Eq, Debug)]
struct Grid {
    size: usize,
    nodes: Vec<usize>,
}

fn index(x: usize, y: usize, size: usize) -> usize {
    y * size + x
}

impl Grid {
    fn get(&self, x: usize, y: usize) -> usize {
        self.nodes[index(x, y, self.size)]
    }

    fn find(&self, node: usize) -> (usize, usize) {
        for y in 1..self.size {
            for x in 0..self.size {
                if self.get(x, y) == node {
                    return (x, y);
                }
            }
        }
        panic!("Did not find node: {node}");
    }

    fn build(graph: &HashMap<usize, HashSet<usize>>) -> Self {
        let size = graph.len().isqrt();
        let mut nodes = vec![0; size * size];
        let corners = graph
            .iter()
            .filter(|(_, to)| to.len() == 2)
            .map(|(from, _)| from)
            .copied()
            .collect::<Vec<_>>();

        nodes[index(0, 0, size)] = corners[0];
        nodes[index(1, 0, size)] = *graph[&corners[0]].iter().next().unwrap();
        for x in 2..(size - 1) {
            nodes[index(x, 0, size)] = *graph[&nodes[index(x - 1, 0, size)]]
                .iter()
                .filter(|&n| graph[n].len() == 3 && *n != nodes[index(x - 2, 0, size)])
                .next()
                .unwrap();
        }
        nodes[index(size - 1, 0, size)] = *corners
            .iter()
            .skip(1)
            .filter(|&n| graph[&nodes[index(size - 2, 0, size)]].contains(n))
            .next()
            .unwrap();
        let mut visited = (0..size)
            .map(|x| nodes[index(x, 0, size)])
            .collect::<HashSet<_>>();

        for y in 1..size {
            for x in 0..size {
                let node = *graph[&nodes[index(x, y - 1, size)]]
                    .iter()
                    .filter(|n| !visited.contains(n))
                    .next()
                    .unwrap();
                visited.insert(node);
                nodes[index(x, y, size)] = node;
            }
        }

        Self { size, nodes }
    }

    fn rotate(&self) -> Self {
        let mut nodes = self.nodes.clone();
        for x in 0..self.size {
            for y in 0..self.size {
                nodes[index(y, self.size - x - 1, self.size)] = self.nodes[index(x, y, self.size)];
            }
        }
        Self {
            size: self.size,
            nodes,
        }
    }

    fn flip(&self) -> Self {
        let mut nodes = self.nodes.clone();
        for x in 0..self.size {
            for y in 0..self.size {
                nodes[index(self.size - x - 1, y, self.size)] = self.nodes[index(x, y, self.size)];
            }
        }
        Self {
            size: self.size,
            nodes,
        }
    }
}

pub fn part1(data: &str) -> String {
    let graph = parse_data(data);
    let grid = Grid::build(&graph);
    format!("{}", grid.get(grid.size / 2, grid.size / 2))
}

pub fn part2(data: &str) -> String {
    let graph = parse_data(data);
    let grid = Grid::build(&graph);
    let mut orientations = vec![grid];
    for _ in 0..3 {
        orientations.push(orientations.last().unwrap().rotate());
    }
    orientations.push(orientations.last().unwrap().flip());
    for _ in 0..3 {
        orientations.push(orientations.last().unwrap().rotate());
    }
    let (correct_orientation, (dx, dy)) = orientations
        .into_iter()
        .filter_map(|grid| {
            let node1 = grid.find(1);
            let dx = 47 as i64 - node1.0 as i64;
            let dy = 30 as i64 - node1.1 as i64;
            if 29 - dx >= 0
                && 29 - dx < grid.size as i64
                && 59 - dy >= 0
                && 59 - dy < grid.size as i64
                && grid.get((29 - dx) as usize, (59 - dy) as usize) == 2
                && 56 - dx >= 0
                && 56 - dx < grid.size as i64
                && 35 - dy >= 0
                && 35 - dy < grid.size as i64
                && grid.get((56 - dx) as usize, (35 - dy) as usize) == 3
            {
                Some((grid, (dx, dy)))
            } else {
                None
            }
        })
        .next()
        .unwrap();
    let (x, y) = correct_orientation.find(2026);
    format!("{},{}", x as i64 + dx, y as i64 + dy)
}

#[cfg(test)]
mod test {
    use super::*;
    const TEST_DATA: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    #[test]
    fn test_parse() {
        let nodes = parse_data("1-2");
        assert_eq!(nodes[&1], HashSet::from([2]));
        assert_eq!(nodes[&2], HashSet::from([1]));
    }
    #[test]
    fn example_part1() {
        assert_eq!("6", part1(TEST_DATA));
    }

    #[test]
    fn test_rotate() {
        assert_eq!(
            Grid {
                size: 3,
                nodes: vec![1, 2, 3, 4, 5, 6, 7, 8, 9]
            }
            .rotate()
            .rotate()
            .rotate(),
            Grid {
                size: 3,
                nodes: vec![7, 4, 1, 8, 5, 2, 9, 6, 3]
            }
        );
        assert_eq!(
            Grid {
                size: 3,
                nodes: vec![1, 2, 3, 4, 5, 6, 7, 8, 9]
            }
            .rotate()
            .rotate()
            .rotate()
            .rotate(),
            Grid {
                size: 3,
                nodes: vec![1, 2, 3, 4, 5, 6, 7, 8, 9]
            }
        );
    }
    #[test]
    fn test_flip() {
        assert_eq!(
            Grid {
                size: 3,
                nodes: vec![1, 2, 3, 4, 5, 6, 7, 8, 9]
            }
            .flip(),
            Grid {
                size: 3,
                nodes: vec![3, 2, 1, 6, 5, 4, 9, 8, 7]
            }
        );
    }
}
