use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, HashSet};

pub type Cell = (i32, i32);

#[derive(Debug, Default, Clone)]
pub struct Grid {
    heights: HashMap<Cell, i32>,
    blocked: HashSet<Cell>,
    pub max_climb: i32,
}

impl Grid {
    pub fn new(max_climb: i32) -> Self {
        Self {
            max_climb,
            ..Default::default()
        }
    }

    pub fn set(&mut self, cell: Cell, height: i32) {
        self.heights.insert(cell, height);
    }

    pub fn block(&mut self, cell: Cell) {
        self.blocked.insert(cell);
    }

    pub fn height(&self, cell: Cell) -> Option<i32> {
        self.heights.get(&cell).copied()
    }

    pub fn walkable(&self, cell: Cell) -> bool {
        self.heights.contains_key(&cell) && !self.blocked.contains(&cell)
    }

    fn can_step(&self, from: Cell, to: Cell) -> bool {
        match (self.height(from), self.height(to)) {
            (Some(a), Some(b)) => self.walkable(to) && (b - a).abs() <= self.max_climb,
            _ => false,
        }
    }
}

#[derive(PartialEq)]
struct Open {
    cost: f32,
    cell: Cell,
}

impl Eq for Open {}

impl Ord for Open {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
            .then_with(|| self.cell.cmp(&other.cell))
    }
}

impl PartialOrd for Open {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

fn distance(a: Cell, b: Cell) -> f32 {
    let dx = (a.0 - b.0).abs() as f32;
    let dz = (a.1 - b.1).abs() as f32;
    dx.max(dz) + (std::f32::consts::SQRT_2 - 1.0) * dx.min(dz)
}

pub fn find_path(grid: &Grid, start: Cell, goal: Cell) -> Option<Vec<Cell>> {
    if !grid.walkable(goal) || grid.height(start).is_none() {
        return None;
    }
    let limit = 20_000;
    let mut open = BinaryHeap::new();
    let mut came_from: HashMap<Cell, Cell> = HashMap::new();
    let mut best: HashMap<Cell, f32> = HashMap::from([(start, 0.0)]);
    open.push(Open {
        cost: distance(start, goal),
        cell: start,
    });
    let mut visited = 0;
    while let Some(Open { cell, .. }) = open.pop() {
        if cell == goal {
            let mut path = vec![cell];
            let mut current = cell;
            while let Some(previous) = came_from.get(&current) {
                current = *previous;
                path.push(current);
            }
            path.reverse();
            return Some(path);
        }
        visited += 1;
        if visited > limit {
            return None;
        }
        let here = best[&cell];
        for dx in -1..=1 {
            for dz in -1..=1 {
                if dx == 0 && dz == 0 {
                    continue;
                }
                let next = (cell.0 + dx, cell.1 + dz);
                if !grid.can_step(cell, next) {
                    continue;
                }
                if dx != 0
                    && dz != 0
                    && !(grid.can_step(cell, (cell.0 + dx, cell.1))
                        && grid.can_step(cell, (cell.0, cell.1 + dz)))
                {
                    continue;
                }
                let cost = here
                    + if dx != 0 && dz != 0 {
                        std::f32::consts::SQRT_2
                    } else {
                        1.0
                    };
                if best.get(&next).is_none_or(|b| cost < *b) {
                    best.insert(next, cost);
                    came_from.insert(next, cell);
                    open.push(Open {
                        cost: cost + distance(next, goal),
                        cell: next,
                    });
                }
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(size: i32) -> Grid {
        let mut grid = Grid::new(1);
        for x in 0..size {
            for z in 0..size {
                grid.set((x, z), 0);
            }
        }
        grid
    }

    #[test]
    fn finds_a_straight_path() {
        let path = find_path(&flat(5), (0, 0), (4, 0)).unwrap();
        assert_eq!(path.first(), Some(&(0, 0)));
        assert_eq!(path.last(), Some(&(4, 0)));
        assert_eq!(path.len(), 5);
    }

    #[test]
    fn goes_around_blocked_cells() {
        let mut grid = flat(5);
        for z in 0..4 {
            grid.block((2, z));
        }
        let path = find_path(&grid, (0, 0), (4, 0)).unwrap();
        assert!(path.contains(&(2, 4)));
    }

    #[test]
    fn refuses_cliffs_higher_than_the_climb() {
        let mut grid = flat(3);
        for z in 0..3 {
            grid.set((1, z), 3);
        }
        assert!(find_path(&grid, (0, 0), (2, 0)).is_none());
    }

    #[test]
    fn climbs_stairs() {
        let mut grid = flat(4);
        for z in 0..4 {
            grid.set((1, z), 1);
            grid.set((2, z), 2);
            grid.set((3, z), 3);
        }
        assert!(find_path(&grid, (0, 0), (3, 3)).is_some());
    }

    #[test]
    fn no_path_to_missing_tiles() {
        assert!(find_path(&flat(3), (0, 0), (9, 9)).is_none());
    }
}
