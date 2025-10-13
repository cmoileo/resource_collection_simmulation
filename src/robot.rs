use uuid::Uuid;
use rand::Rng;
use std::collections::VecDeque;
use crate::types::{Robot, RobotType, Position, RobotState, RobotKnowledge, ResourceType, Message, MessageType};
use crate::communication::CommunicationHub;
use crate::map::Map;

impl Robot {
    pub fn new(robot_type: RobotType, position: Position) -> Self {
        Self {
            id: Uuid::new_v4(),
            robot_type,
            position,
            target: None,
            carrying_resource: None,
            state: RobotState::Exploring,
            knowledge: RobotKnowledge::new(),
        }
    }

    pub async fn update(&mut self, map: &mut Map, communication_hub: &CommunicationHub) {
        match self.robot_type {
            RobotType::Scout => self.update_scout(map, communication_hub).await,
            RobotType::Collector => self.update_collector(map, communication_hub).await,
        }
    }

    async fn update_scout(&mut self, map: &Map, communication_hub: &CommunicationHub) {
        self.explore_surroundings(map, communication_hub).await;
        
        match self.state {
            RobotState::Exploring => {
                if let Some(next_pos) = self.find_exploration_target(map) {
                    self.move_towards(next_pos, map);
                } else {
                    self.random_move(map);
                }
            }
            _ => {}
        }
    }

    async fn update_collector(&mut self, map: &mut Map, communication_hub: &CommunicationHub) {
        self.explore_surroundings(map, communication_hub).await;

        match self.state {
            RobotState::Exploring => {
                if let Some((target_pos, resource_type, _)) = communication_hub.get_nearest_resource(&self.position, None) {
                    self.target = Some(target_pos);
                    self.state = RobotState::MovingToResource;
                } else {
                    self.random_move(map);
                }
            }
            RobotState::MovingToResource => {
                if let Some(target) = self.target {
                    if self.position == target {
                        if let Some(cell) = map.get_cell(&target) {
                            match cell {
                                crate::types::CellType::Energy(quantity) if *quantity > 0 => {
                                    self.state = RobotState::Collecting;
                                }
                                crate::types::CellType::Crystal(quantity) if *quantity > 0 => {
                                    self.state = RobotState::Collecting;
                                }
                                _ => {
                                    self.state = RobotState::Exploring;
                                    self.target = None;
                                }
                            }
                        }
                    } else {
                        self.move_towards(target, map);
                    }
                } else {
                    self.state = RobotState::Exploring;
                }
            }
            RobotState::Collecting => {
                if let Some(target) = self.target {
                    if let Some(cell) = map.get_cell(&target).cloned() {
                        match cell {
                            crate::types::CellType::Energy(quantity) if quantity > 0 => {
                                self.carrying_resource = Some(ResourceType::Energy);
                                map.set_cell(&target, crate::types::CellType::Energy(quantity - 1));
                                
                                let message = Message {
                                    id: Uuid::new_v4(),
                                    sender: self.id,
                                    message_type: MessageType::ResourceCollected {
                                        position: target,
                                        resource_type: ResourceType::Energy,
                                    },
                                };
                                communication_hub.send_message(message).await;
                                
                                if quantity == 1 {
                                    let depletion_message = Message {
                                        id: Uuid::new_v4(),
                                        sender: self.id,
                                        message_type: MessageType::ResourceDepleted { position: target },
                                    };
                                    communication_hub.send_message(depletion_message).await;
                                    map.set_cell(&target, crate::types::CellType::Empty);
                                }
                                
                                self.state = RobotState::ReturningToBase;
                                self.target = Some(map.base_position);
                            }
                            crate::types::CellType::Crystal(quantity) if quantity > 0 => {
                                self.carrying_resource = Some(ResourceType::Crystal);
                                map.set_cell(&target, crate::types::CellType::Crystal(quantity - 1));
                                
                                let message = Message {
                                    id: Uuid::new_v4(),
                                    sender: self.id,
                                    message_type: MessageType::ResourceCollected {
                                        position: target,
                                        resource_type: ResourceType::Crystal,
                                    },
                                };
                                communication_hub.send_message(message).await;
                                
                                if quantity == 1 {
                                    let depletion_message = Message {
                                        id: Uuid::new_v4(),
                                        sender: self.id,
                                        message_type: MessageType::ResourceDepleted { position: target },
                                    };
                                    communication_hub.send_message(depletion_message).await;
                                    map.set_cell(&target, crate::types::CellType::Empty);
                                }
                                
                                self.state = RobotState::ReturningToBase;
                                self.target = Some(map.base_position);
                            }
                            _ => {
                                self.state = RobotState::Exploring;
                                self.target = None;
                            }
                        }
                    }
                }
            }
            RobotState::ReturningToBase => {
                if self.position == map.base_position {
                    self.carrying_resource = None;
                    self.state = RobotState::Exploring;
                    self.target = None;
                } else {
                    self.move_towards(map.base_position, map);
                }
            }
            RobotState::Idle => {}
        }
    }

    async fn explore_surroundings(&mut self, map: &Map, communication_hub: &CommunicationHub) {
        let directions = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)];

        for (dx, dy) in directions.iter() {
            let new_x = self.position.x as i32 + dx;
            let new_y = self.position.y as i32 + dy;

            if new_x >= 0 && new_y >= 0 {
                let explore_pos = Position::new(new_x as usize, new_y as usize);
                
                if let Some(cell) = map.get_cell(&explore_pos) {
                    match cell {
                        crate::types::CellType::Obstacle => {
                            if !self.knowledge.known_obstacles.contains(&explore_pos) {
                                self.knowledge.known_obstacles.push(explore_pos);
                                
                                let message = Message {
                                    id: Uuid::new_v4(),
                                    sender: self.id,
                                    message_type: MessageType::ObstacleDiscovered { position: explore_pos },
                                };
                                communication_hub.send_message(message).await;
                            }
                        }
                        crate::types::CellType::Energy(quantity) => {
                            if !self.knowledge.known_resources.contains_key(&explore_pos) {
                                self.knowledge.known_resources.insert(explore_pos, (ResourceType::Energy, *quantity));
                                
                                let message = Message {
                                    id: Uuid::new_v4(),
                                    sender: self.id,
                                    message_type: MessageType::ResourceDiscovered {
                                        position: explore_pos,
                                        resource_type: ResourceType::Energy,
                                        quantity: *quantity,
                                    },
                                };
                                communication_hub.send_message(message).await;
                            }
                        }
                        crate::types::CellType::Crystal(quantity) => {
                            if !self.knowledge.known_resources.contains_key(&explore_pos) {
                                self.knowledge.known_resources.insert(explore_pos, (ResourceType::Crystal, *quantity));
                                
                                let message = Message {
                                    id: Uuid::new_v4(),
                                    sender: self.id,
                                    message_type: MessageType::ResourceDiscovered {
                                        position: explore_pos,
                                        resource_type: ResourceType::Crystal,
                                        quantity: *quantity,
                                    },
                                };
                                communication_hub.send_message(message).await;
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        if !self.knowledge.visited_positions.contains(&self.position) {
            self.knowledge.visited_positions.push(self.position);
        }
    }

    fn find_exploration_target(&self, map: &Map) -> Option<Position> {
        let neighbors = map.get_neighbors(&self.position);
        
        for neighbor in neighbors {
            if !self.knowledge.visited_positions.contains(&neighbor) {
                return Some(neighbor);
            }
        }
        
        None
    }

    fn random_move(&mut self, map: &Map) {
        let neighbors = map.get_neighbors(&self.position);
        if !neighbors.is_empty() {
            let mut rng = rand::rng();
            let random_neighbor = neighbors[rng.random_range(0..neighbors.len())];
            self.position = random_neighbor;
        }
    }

    fn move_towards(&mut self, target: Position, map: &Map) {
        if let Some(path) = self.pathfind_to(target, map) {
            if path.len() > 1 {
                self.position = path[1];
            }
        }
    }

    fn pathfind_to(&self, target: Position, map: &Map) -> Option<Vec<Position>> {
        let mut queue = VecDeque::new();
        let mut came_from = std::collections::HashMap::new();
        let mut visited = std::collections::HashSet::new();

        queue.push_back(self.position);
        visited.insert(self.position);

        while let Some(current) = queue.pop_front() {
            if current == target {
                let mut path = vec![current];
                let mut current_pos = current;
                
                while let Some(&prev) = came_from.get(&current_pos) {
                    path.push(prev);
                    current_pos = prev;
                }
                
                path.reverse();
                return Some(path);
            }

            for neighbor in map.get_neighbors(&current) {
                if !visited.contains(&neighbor) && !self.knowledge.known_obstacles.contains(&neighbor) {
                    visited.insert(neighbor);
                    came_from.insert(neighbor, current);
                    queue.push_back(neighbor);
                }
            }
        }

        None
    }
}