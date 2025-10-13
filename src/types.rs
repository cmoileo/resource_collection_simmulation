use serde::{Deserialize, Serialize};
use uuid::Uuid;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}

impl Position {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    pub fn distance_to(&self, other: &Position) -> f64 {
        let dx = self.x as f64 - other.x as f64;
        let dy = self.y as f64 - other.y as f64;
        (dx * dx + dy * dy).sqrt()
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum CellType {
    Empty,
    Obstacle,
    Base,
    Energy(u32),
    Crystal(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub enum RobotType {
    Scout,
    Collector,
}

#[derive(Debug, Clone)]
pub struct Robot {
    pub id: Uuid,
    pub robot_type: RobotType,
    pub position: Position,
    pub target: Option<Position>,
    pub carrying_resource: Option<ResourceType>,
    pub state: RobotState,
    pub knowledge: RobotKnowledge,
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum RobotState {
    Exploring,
    MovingToResource,
    Collecting,
    ReturningToBase,
    Idle,
}

#[derive(Debug, Clone, PartialEq)]
pub enum ResourceType {
    Energy,
    Crystal,
}

#[derive(Debug, Clone)]
pub struct RobotKnowledge {
    pub known_obstacles: Vec<Position>,
    pub known_resources: HashMap<Position, (ResourceType, u32)>,
    pub visited_positions: Vec<Position>,
}

impl RobotKnowledge {
    pub fn new() -> Self {
        Self {
            known_obstacles: Vec::new(),
            known_resources: HashMap::new(),
            visited_positions: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Message {
    pub id: Uuid,
    pub sender: Uuid,
    pub message_type: MessageType,
}

#[derive(Debug, Clone)]
pub enum MessageType {
    ResourceDiscovered { position: Position, resource_type: ResourceType, quantity: u32 },
    ObstacleDiscovered { position: Position },
    ResourceCollected { position: Position, resource_type: ResourceType },
    ResourceDepleted { position: Position },
}

#[derive(Debug, Clone)]
pub struct BaseStats {
    pub total_energy: u32,
    pub total_crystals: u32,
    pub active_scouts: u32,
    pub active_collectors: u32,
}