use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Layout},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
};

use crate::app::{App, ViewMode};

pub fn render(app: &App, frame: &mut Frame) {
    match app.mode {
        ViewMode::Browser => render_browser(app, frame),
        ViewMode::TaskView => render_taskview(app, frame),
    }
}

fn render_browser(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    let cwd = app.cwd.to_string_lossy();
    let header = Paragraph::new(cwd.as_ref())
        .style(Style::default().fg(Color::Cyan))
        .block(Block::default().borders(Borders::ALL).title(" day-note "));
    frame.render_widget(header, chunks[0]);

    let items: Vec<ListItem> = app
        .entries
        .iter()
        .map(|p| {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("?");
            let (icon, style) = if p.is_dir() {
                (
                    " ",
                    Style::default()
                        .fg(Color::Blue)
                        .add_modifier(Modifier::BOLD),
                )
            } else {
                (" ", Style::default().fg(Color::White))
            };
            ListItem::new(Line::from(vec![
                Span::raw(icon),
                Span::styled(name.to_string(), style),
            ]))
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title(" files "))
        .highlight_style(
            Style::default()
                .bg(Color::DarkGray)
                .add_modifier(Modifier::BOLD),
        )
        .highlight_symbol("> ");

    let mut state = ListState::default();
    state.select(Some(app.selected));
    frame.render_stateful_widget(list, chunks[1], &mut state);

    let hints = Paragraph::new("  j/k move  l/enter open  h/esc back  q quit")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(hints, chunks[2]);
}

fn render_taskview(app: &App, frame: &mut Frame) {
    let area = frame.area();
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    let filename = app
        .current_file
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("unknown");

    let done = app.tasks.iter().filter(|t| t.complete).count();
    let total = app.tasks.len();

    let header = Paragraph::new(filename)
        .style(Style::default().fg(Color::Cyan))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title(format!(" tasks [{}/{}] ", done, total)),
        );
    frame.render_widget(header, chunks[0]);

    if app.tasks.is_empty() {
        let empty = Paragraph::new("no tasks found")
            .alignment(Alignment::Center)
            .style(Style::default().fg(Color::DarkGray))
            .block(Block::default().borders(Borders::ALL));
        frame.render_widget(empty, chunks[1]);
    } else {
        let items: Vec<ListItem> = app
            .tasks
            .iter()
            .map(|task| {
                let checkbox = if task.complete { "[x]" } else { "[ ]" };
                let pad = " ".repeat(task.indent);

                let (check_style, text_style) = if task.complete {
                    (
                        Style::default().fg(Color::Green),
                        Style::default()
                            .fg(Color::DarkGray)
                            .add_modifier(Modifier::CROSSED_OUT),
                    )
                } else {
                    (
                        Style::default().fg(Color::Yellow),
                        Style::default().fg(Color::White),
                    )
                };

                ListItem::new(Line::from(vec![
                    Span::raw(pad),
                    Span::styled(checkbox, check_style),
                    Span::raw(" "),
                    Span::styled(task.text.clone(), text_style),
                ]))
            })
            .collect();

        let list = List::new(items)
            .block(Block::default().borders(Borders::ALL))
            .highlight_style(Style::default().bg(Color::DarkGray))
            .highlight_symbol("> ");

        let mut state = ListState::default();
        state.select(Some(app.task_selected));
        frame.render_stateful_widget(list, chunks[1], &mut state);
    }

    let hints = Paragraph::new("  j/k move  space toggle  h/esc back  q quit")
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(hints, chunks[2]);
}
