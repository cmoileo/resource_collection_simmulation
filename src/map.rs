use noise::{NoiseFn, Perlin};
use rand::Rng;
use crate::types::{CellType, Position};

pub struct Map {
    pub width: usize,
    pub height: usize,
    pub cells: Vec<Vec<CellType>>,
    pub base_position: Position,
}

impl Map {
    pub fn new(width: usize, height: usize) -> Self {
        let mut map = Self {
            width,
            height,
            cells: vec![vec![CellType::Empty; width]; height],
            base_position: Position::new(width / 2, height / 2),
        };
        
        map.generate();
        map
    }

    fn generate(&mut self) {
        self.generate_obstacles();
        self.place_base();
        self.place_resources();
    }

    fn generate_obstacles(&mut self) {
        let perlin = Perlin::new(rand::random());
        let scale = 0.1;
        let threshold = 0.2;

        for y in 0..self.height {
            for x in 0..self.width {
                let noise_value = perlin.get([x as f64 * scale, y as f64 * scale]);
                if noise_value > threshold {
                    self.cells[y][x] = CellType::Obstacle;
                }
            }
        }
    }

    fn place_base(&mut self) {
        let center_x = self.width / 2;
        let center_y = self.height / 2;
        
        for dy in -1..=1 {
            for dx in -1..=1 {
                let x = (center_x as i32 + dx) as usize;
                let y = (center_y as i32 + dy) as usize;
                if x < self.width && y < self.height {
                    self.cells[y][x] = CellType::Empty;
                }
            }
        }
        
        self.cells[center_y][center_x] = CellType::Base;
        self.base_position = Position::new(center_x, center_y);
    }

    fn place_resources(&mut self) {
        let mut rng = rand::rng();
        let energy_count = 15;
        let crystal_count = 10;

        for _ in 0..energy_count {
            let mut attempts = 0;
            loop {
                let x = rng.random_range(0..self.width);
                let y = rng.random_range(0..self.height);
                
                if matches!(self.cells[y][x], CellType::Empty) {
                    let quantity = rng.random_range(50..=200);
                    self.cells[y][x] = CellType::Energy(quantity);
                    break;
                }
                
                attempts += 1;
                if attempts > 1000 { break; }
            }
        }

        for _ in 0..crystal_count {
            let mut attempts = 0;
            loop {
                let x = rng.random_range(0..self.width);
                let y = rng.random_range(0..self.height);
                
                if matches!(self.cells[y][x], CellType::Empty) {
                    let quantity = rng.random_range(50..=200);
                    self.cells[y][x] = CellType::Crystal(quantity);
                    break;
                }
                
                attempts += 1;
                if attempts > 1000 { break; }
            }
        }
    }

    pub fn get_cell(&self, position: &Position) -> Option<&CellType> {
        if position.x < self.width && position.y < self.height {
            Some(&self.cells[position.y][position.x])
        } else {
            None
        }
    }

    pub fn set_cell(&mut self, position: &Position, cell_type: CellType) {
        if position.x < self.width && position.y < self.height {
            self.cells[position.y][position.x] = cell_type;
        }
    }

    pub fn is_walkable(&self, position: &Position) -> bool {
        match self.get_cell(position) {
            Some(CellType::Empty) | Some(CellType::Base) | Some(CellType::Energy(_)) | Some(CellType::Crystal(_)) => true,
            _ => false,
        }
    }

    pub fn get_neighbors(&self, position: &Position) -> Vec<Position> {
        let mut neighbors = Vec::new();
        let directions = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)];

        for (dx, dy) in directions.iter() {
            let new_x = position.x as i32 + dx;
            let new_y = position.y as i32 + dy;

            if new_x >= 0 && new_y >= 0 {
                let new_pos = Position::new(new_x as usize, new_y as usize);
                if new_pos.x < self.width && new_pos.y < self.height && self.is_walkable(&new_pos) {
                    neighbors.push(new_pos);
                }
            }
        }

        neighbors
    }
}