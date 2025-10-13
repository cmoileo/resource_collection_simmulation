use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Span, Line},
    widgets::{Block, Borders, Paragraph},
    Frame,
};
use crate::types::{Robot, RobotType, Position, BaseStats, CellType};
use crate::map::Map;

pub struct UI;

impl UI {
    pub fn render(
        frame: &mut Frame,
        map: &Map,
        robots: &[Robot],
        stats: &BaseStats,
    ) {
        let chunks = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Min(50), Constraint::Length(25)].as_ref())
            .split(frame.area());

        Self::render_map(frame, chunks[0], map, robots);
        
        Self::render_stats(frame, chunks[1], stats, robots);
    }

    fn render_map(
        frame: &mut Frame,
        area: Rect,
        map: &Map,
        robots: &[Robot],
    ) {
        let map_block = Block::default()
            .title("Resource Collection Simulation")
            .borders(Borders::ALL);

        let inner_area = map_block.inner(area);
        frame.render_widget(map_block, area);

        let available_width = inner_area.width as usize;
        let available_height = inner_area.height as usize;

        let map_width = map.width.min(available_width);
        let map_height = map.height.min(available_height);

        let start_x = inner_area.x + (inner_area.width.saturating_sub(map_width as u16)) / 2;
        let start_y = inner_area.y + (inner_area.height.saturating_sub(map_height as u16)) / 2;

        let mut lines = Vec::new();

        for y in 0..map_height {
            let mut spans = Vec::new();
            
            for x in 0..map_width {
                let pos = Position::new(x, y);
                let cell_char = Self::get_cell_char(&map.cells[y][x]);
                let cell_color = Self::get_cell_color(&map.cells[y][x]);

                let mut robot_char = None;
                for robot in robots {
                    if robot.position == pos {
                        robot_char = Some(Self::get_robot_char(&robot.robot_type));
                        break;
                    }
                }

                let (display_char, color) = if let Some(robot_c) = robot_char {
                    (robot_c, Self::get_robot_color(&robots.iter().find(|r| r.position == pos).unwrap().robot_type))
                } else {
                    (cell_char, cell_color)
                };

                spans.push(Span::styled(display_char.to_string(), Style::default().fg(color)));
            }
            
            lines.push(Line::from(spans));
        }

        let map_text = Paragraph::new(lines);
        let map_area = Rect::new(start_x, start_y, map_width as u16, map_height as u16);
        frame.render_widget(map_text, map_area);
    }

    fn render_stats(
        frame: &mut Frame,
        area: Rect,
        stats: &BaseStats,
        robots: &[Robot],
    ) {
        let stats_block = Block::default()
            .title("Statistics")
            .borders(Borders::ALL);

        let mut text_lines = vec![
            Line::from(vec![Span::styled("Resources Collected:", Style::default().fg(Color::Yellow))]),
            Line::from(vec![
                Span::styled("Energy: ", Style::default().fg(Color::Green)),
                Span::styled(stats.total_energy.to_string(), Style::default().fg(Color::White)),
            ]),
            Line::from(vec![
                Span::styled("Crystals: ", Style::default().fg(Color::LightMagenta)),
                Span::styled(stats.total_crystals.to_string(), Style::default().fg(Color::White)),
            ]),
            Line::from(vec![]),
            Line::from(vec![Span::styled("Active Robots:", Style::default().fg(Color::Yellow))]),
            Line::from(vec![
                Span::styled("Scouts: ", Style::default().fg(Color::Red)),
                Span::styled(stats.active_scouts.to_string(), Style::default().fg(Color::White)),
            ]),
            Line::from(vec![
                Span::styled("Collectors: ", Style::default().fg(Color::Magenta)),
                Span::styled(stats.active_collectors.to_string(), Style::default().fg(Color::White)),
            ]),
            Line::from(vec![]),
        ];

        text_lines.push(Line::from(vec![Span::styled("Robot States:", Style::default().fg(Color::Yellow))]));
        
        let mut scout_states = std::collections::HashMap::new();
        let mut collector_states = std::collections::HashMap::new();
        
        for robot in robots {
            match robot.robot_type {
                RobotType::Scout => {
                    *scout_states.entry(robot.state.clone()).or_insert(0) += 1;
                }
                RobotType::Collector => {
                    *collector_states.entry(robot.state.clone()).or_insert(0) += 1;
                }
            }
        }

        text_lines.push(Line::from(vec![Span::styled("Scouts:", Style::default().fg(Color::Red))]));
        for (state, count) in scout_states {
            text_lines.push(Line::from(vec![
                Span::styled("  ", Style::default()),
                Span::styled(format!("{:?}: ", state), Style::default().fg(Color::Gray)),
                Span::styled(count.to_string(), Style::default().fg(Color::White)),
            ]));
        }

        text_lines.push(Line::from(vec![Span::styled("Collectors:", Style::default().fg(Color::Magenta))]));
        for (state, count) in collector_states {
            text_lines.push(Line::from(vec![
                Span::styled("  ", Style::default()),
                Span::styled(format!("{:?}: ", state), Style::default().fg(Color::Gray)),
                Span::styled(count.to_string(), Style::default().fg(Color::White)),
            ]));
        }

        text_lines.push(Line::from(vec![]));
        text_lines.push(Line::from(vec![Span::styled("Press any key to exit", Style::default().fg(Color::DarkGray))]));

        let stats_text = Paragraph::new(text_lines).block(stats_block);
        frame.render_widget(stats_text, area);
    }

    fn get_cell_char(cell: &CellType) -> char {
        match cell {
            CellType::Empty => ' ',
            CellType::Obstacle => 'O',
            CellType::Base => '#',
            CellType::Energy(_) => 'E',
            CellType::Crystal(_) => 'C',
        }
    }

    fn get_cell_color(cell: &CellType) -> Color {
        match cell {
            CellType::Empty => Color::Black,
            CellType::Obstacle => Color::Cyan,
            CellType::Base => Color::LightGreen,
            CellType::Energy(_) => Color::Green,
            CellType::Crystal(_) => Color::LightMagenta,
        }
    }

    fn get_robot_char(robot_type: &RobotType) -> char {
        match robot_type {
            RobotType::Scout => 'x',
            RobotType::Collector => 'o',
        }
    }

    fn get_robot_color(robot_type: &RobotType) -> Color {
        match robot_type {
            RobotType::Scout => Color::Red,
            RobotType::Collector => Color::Magenta,
        }
    }
}