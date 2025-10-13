use tokio::sync::mpsc::{self, Receiver, Sender};
use crate::types::{Message, MessageType, Position, ResourceType, BaseStats};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

#[derive(Clone)]
pub struct CommunicationHub {
    pub sender: Sender<Message>,
    shared_knowledge: Arc<RwLock<SharedKnowledge>>,
    base_stats: Arc<RwLock<BaseStats>>,
}

#[derive(Debug, Clone)]
pub struct SharedKnowledge {
    pub known_resources: HashMap<Position, (ResourceType, u32)>,
    pub known_obstacles: Vec<Position>,
    pub depleted_resources: Vec<Position>,
}

impl SharedKnowledge {
    pub fn new() -> Self {
        Self {
            known_resources: HashMap::new(),
            known_obstacles: Vec::new(),
            depleted_resources: Vec::new(),
        }
    }
}

impl CommunicationHub {
    pub fn new() -> (Self, Receiver<Message>) {
        let (sender, receiver) = mpsc::channel(1000);
        
        let shared_knowledge = Arc::new(RwLock::new(SharedKnowledge::new()));
        let base_stats = Arc::new(RwLock::new(BaseStats {
            total_energy: 0,
            total_crystals: 0,
            active_scouts: 0,
            active_collectors: 0,
        }));

        let hub = Self {
            sender,
            shared_knowledge,
            base_stats,
        };

        (hub, receiver)
    }

    pub async fn send_message(&self, message: Message) {
        let _ = self.sender.send(message).await;
    }

    pub fn process_message(&self, message: &Message) {
        match &message.message_type {
            MessageType::ResourceDiscovered { position, resource_type, quantity } => {
                let mut knowledge = self.shared_knowledge.write();
                knowledge.known_resources.insert(*position, (resource_type.clone(), *quantity));
            }
            MessageType::ObstacleDiscovered { position } => {
                let mut knowledge = self.shared_knowledge.write();
                if !knowledge.known_obstacles.contains(position) {
                    knowledge.known_obstacles.push(*position);
                }
            }
            MessageType::ResourceCollected { position, resource_type } => {
                let mut stats = self.base_stats.write();
                match resource_type {
                    ResourceType::Energy => stats.total_energy += 1,
                    ResourceType::Crystal => stats.total_crystals += 1,
                }

                let mut knowledge = self.shared_knowledge.write();
                if let Some((_, quantity)) = knowledge.known_resources.get_mut(position) {
                    if *quantity > 0 {
                        *quantity -= 1;
                    }
                }
            }
            MessageType::ResourceDepleted { position } => {
                let mut knowledge = self.shared_knowledge.write();
                knowledge.known_resources.remove(position);
                knowledge.depleted_resources.push(*position);
            }
        }
    }

    pub fn get_shared_knowledge(&self) -> SharedKnowledge {
        self.shared_knowledge.read().clone()
    }

    pub fn get_base_stats(&self) -> BaseStats {
        self.base_stats.read().clone()
    }

    pub fn update_robot_count(&self, scouts: u32, collectors: u32) {
        let mut stats = self.base_stats.write();
        stats.active_scouts = scouts;
        stats.active_collectors = collectors;
    }

    pub fn get_nearest_resource(&self, position: &Position, resource_type: Option<ResourceType>) -> Option<(Position, ResourceType, u32)> {
        let knowledge = self.shared_knowledge.read();
        let mut nearest: Option<(Position, ResourceType, u32, f64)> = None;

        for (pos, (res_type, quantity)) in &knowledge.known_resources {
            if *quantity == 0 { continue; }
            
            if let Some(desired_type) = &resource_type {
                if res_type != desired_type { continue; }
            }

            let distance = position.distance_to(pos);
            
            match &nearest {
                None => nearest = Some((*pos, res_type.clone(), *quantity, distance)),
                Some((_, _, _, current_distance)) => {
                    if distance < *current_distance {
                        nearest = Some((*pos, res_type.clone(), *quantity, distance));
                    }
                }
            }
        }

        nearest.map(|(pos, res_type, quantity, _)| (pos, res_type, quantity))
    }
}