mod types;
mod map;
mod robot;
mod communication;
mod ui;

use tokio::time::{Duration, interval};
use crossterm::{
    event::{self, Event},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    backend::CrosstermBackend,
    Terminal,
};
use std::io;
use color_eyre::Result;

use types::{Robot, RobotType};
use map::Map;
use communication::CommunicationHub;
use ui::UI;

#[tokio::main]
async fn main() -> Result<()> {
    color_eyre::install()?;
    
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut map = Map::new(60, 30);
    let (communication_hub, mut message_receiver) = CommunicationHub::new();
    
    let mut robots = Vec::new();
    
    for _ in 0..3 {
        robots.push(Robot::new(RobotType::Scout, map.base_position));
    }
    
    for _ in 0..5 {
        robots.push(Robot::new(RobotType::Collector, map.base_position));
    }

    let stats = communication_hub.get_base_stats();
    terminal.draw(|frame| {
        UI::render(frame, &map, &robots, &stats);
    }).unwrap();

    let mut update_interval = interval(Duration::from_millis(200));
    let mut render_interval = interval(Duration::from_millis(100));

    loop {
        tokio::select! {
            _ = async {
                loop {
                    if event::poll(Duration::from_millis(10)).unwrap_or(false) {
                        if let Ok(Event::Key(_)) = event::read() {
                            return;
                        }
                    } else {
                        tokio::task::yield_now().await;
                    }
                }
            } => {
                break;
            }

            message = message_receiver.recv() => {
                if let Some(msg) = message {
                    communication_hub.process_message(&msg);
                }
            }

            _ = update_interval.tick() => {
                let scout_count = robots.iter().filter(|r| matches!(r.robot_type, RobotType::Scout)).count() as u32;
                let collector_count = robots.iter().filter(|r| matches!(r.robot_type, RobotType::Collector)).count() as u32;
                communication_hub.update_robot_count(scout_count, collector_count);

                for robot in &mut robots {
                    robot.update(&mut map, &communication_hub).await;
                }
            }

            _ = render_interval.tick() => {
                let stats = communication_hub.get_base_stats();
                terminal.draw(|frame| {
                    UI::render(frame, &map, &robots, &stats);
                }).unwrap();
            }
        }
    }

    disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen
    )?;
    terminal.show_cursor()?;

    Ok(())
}
