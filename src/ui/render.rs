use ratatui::{
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Paragraph, Wrap},
    Frame,
};

use crate::app::{App, InputField, Mode};
use crate::editor::pretty_print_json;
use crate::secrets::SecretsRepository;
use crate::tree::{FlattenedNode, FlattenedNodeType};

/// Render the entire application
pub fn render<R: SecretsRepository>(frame: &mut Frame, app: &App<R>) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header
            Constraint::Min(1),    // Main content
            Constraint::Length(3), // Help bar
        ])
        .split(frame.area());

    render_header(frame, chunks[0], app);

    match app.mode {
        Mode::Browse => render_tree(frame, chunks[1], app),
        Mode::View => render_detail(frame, chunks[1], app),
        Mode::Create => {
            render_tree(frame, chunks[1], app);
            render_create_dialog(frame, app);
        }
        Mode::Edit => render_edit(frame, chunks[1], app),
        Mode::DeleteConfirm => {
            render_tree(frame, chunks[1], app);
            render_delete_confirm(frame, app);
        }
    }

    render_help_bar(frame, chunks[2], app);

    // Show error if present
    if let Some(error) = &app.error {
        render_error(frame, error);
    }

    // Show loading indicator
    if app.loading {
        render_loading(frame);
    }
}

fn render_header<R: SecretsRepository>(frame: &mut Frame, area: Rect, _app: &App<R>) {
    let title = Paragraph::new("AWS Secrets Manager")
        .style(
            Style::default()
                .fg(Color::Cyan)
                .add_modifier(Modifier::BOLD),
        )
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(title, area);
}

fn render_tree<R: SecretsRepository>(frame: &mut Frame, area: Rect, app: &App<R>) {
    let flat = app.tree.flatten();

    let items: Vec<ListItem> = flat
        .iter()
        .enumerate()
        .map(|(i, node)| {
            let is_selected = i == app.tree.cursor;
            let style = if is_selected {
                Style::default()
                    .bg(Color::Blue)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default()
            };

            let line = format_tree_node(node);
            ListItem::new(line).style(style)
        })
        .collect();

    let list = List::new(items)
        .block(Block::default().borders(Borders::ALL).title("Secrets"))
        .highlight_style(Style::default().add_modifier(Modifier::BOLD));

    frame.render_widget(list, area);
}

fn format_tree_node(node: &FlattenedNode) -> String {
    let indent = "  ".repeat(node.depth);
    match &node.node_type {
        FlattenedNodeType::Directory { name, expanded } => {
            let icon = if *expanded { "v" } else { ">" };
            format!("{}{} {}/", indent, icon, name)
        }
        FlattenedNodeType::Secret { name, .. } => {
            format!("{}  {}", indent, name)
        }
    }
}

fn render_detail<R: SecretsRepository>(frame: &mut Frame, area: Rect, app: &App<R>) {
    let Some(secret) = &app.selected_secret else {
        return;
    };

    // Split area: header section + value section
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(7), // Name + ARN + instructions
            Constraint::Min(1),    // Value content
        ])
        .split(area);

    // Build header lines
    let mut header_lines = vec![
        Line::from(vec![
            Span::styled("Name: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(&secret.name),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("ARN: ", Style::default().add_modifier(Modifier::BOLD)),
            Span::raw(&secret.arn),
        ]),
        Line::from(""),
    ];

    // Add instruction hint
    header_lines.push(if !app.value_visible {
        Line::from(Span::styled(
            "[Space to reveal]",
            Style::default().fg(Color::Yellow),
        ))
    } else if app.is_json_secret {
        Line::from(Span::styled(
            "[j/k to navigate, y to copy, Space to hide]",
            Style::default().fg(Color::Yellow),
        ))
    } else {
        Line::from(Span::styled(
            "[y to copy, Space to hide]",
            Style::default().fg(Color::Yellow),
        ))
    });

    let header = Paragraph::new(header_lines).block(
        Block::default()
            .borders(Borders::ALL)
            .title(format!("Secret: {}", secret.name)),
    );
    frame.render_widget(header, chunks[0]);

    // Render value section differently based on JSON or not
    if app.is_json_secret && app.value_visible {
        // Render as navigable list of key-value pairs
        render_json_fields(frame, chunks[1], app);
    } else {
        // Render as simple text (original behavior)
        render_simple_value(frame, chunks[1], app, secret);
    }
}

/// Render JSON fields as a navigable list
fn render_json_fields<R: SecretsRepository>(frame: &mut Frame, area: Rect, app: &App<R>) {
    let items: Vec<ListItem> = app
        .json_fields
        .iter()
        .enumerate()
        .map(|(i, (key, value))| {
            let is_selected = i == app.json_field_cursor;

            // Truncate long values for display
            let display_value = if value.len() > 60 {
                format!("{}...", &value[..57])
            } else {
                value.clone()
            };

            let content = format!("{}: {}", key, display_value);

            let style = if is_selected {
                Style::default()
                    .bg(Color::Blue)
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD)
            } else {
                Style::default().fg(Color::Green)
            };

            ListItem::new(Span::styled(content, style))
        })
        .collect();

    let list = List::new(items).block(
        Block::default()
            .borders(Borders::ALL)
            .title("JSON Fields"),
    );

    frame.render_widget(list, area);
}

/// Render simple (non-JSON) value display
fn render_simple_value<R: SecretsRepository>(
    frame: &mut Frame,
    area: Rect,
    app: &App<R>,
    secret: &crate::secrets::SecretDetail,
) {
    let value_display = if app.value_visible {
        pretty_print_json(&secret.value)
    } else {
        "*".repeat(secret.value.len().min(40))
    };

    let value_style = if app.value_visible {
        Style::default().fg(Color::Green)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let lines: Vec<Line> = value_display
        .lines()
        .map(|line| Line::from(Span::styled(line.to_string(), value_style)))
        .collect();

    let paragraph = Paragraph::new(lines)
        .block(Block::default().borders(Borders::ALL).title("Value"))
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}

fn render_create_dialog<R: SecretsRepository>(frame: &mut Frame, app: &App<R>) {
    let area = centered_rect(60, 50, frame.area());
    frame.render_widget(Clear, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .margin(1)
        .constraints([
            Constraint::Length(3), // Name field
            Constraint::Min(3),    // Value field
        ])
        .split(area);

    let block = Block::default()
        .borders(Borders::ALL)
        .title("Create Secret");
    frame.render_widget(block, area);

    // Name field
    let name_style = if app.input_field == InputField::Name {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };
    let name_input = Paragraph::new(app.input_name.as_str())
        .style(name_style)
        .block(Block::default().borders(Borders::ALL).title("Name"));
    frame.render_widget(name_input, chunks[0]);

    // Value field
    let value_style = if app.input_field == InputField::Value {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default()
    };
    let value_input = Paragraph::new(app.input_value.as_str())
        .style(value_style)
        .block(Block::default().borders(Borders::ALL).title("Value"))
        .wrap(Wrap { trim: false });
    frame.render_widget(value_input, chunks[1]);
}

fn render_edit<R: SecretsRepository>(frame: &mut Frame, area: Rect, app: &App<R>) {
    let Some(secret) = &app.selected_secret else {
        return;
    };

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3), // Header with secret name
            Constraint::Min(3),    // Value editor
        ])
        .split(area);

    let header = Paragraph::new(format!("Editing: {}", secret.name))
        .style(Style::default().add_modifier(Modifier::BOLD))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(header, chunks[0]);

    let value_input = Paragraph::new(app.input_value.as_str())
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL).title("Value"))
        .wrap(Wrap { trim: false });
    frame.render_widget(value_input, chunks[1]);
}

fn render_delete_confirm<R: SecretsRepository>(frame: &mut Frame, app: &App<R>) {
    let secret_name = app.tree.selected_secret_name().unwrap_or_default();

    let area = centered_rect(50, 20, frame.area());
    frame.render_widget(Clear, area);

    let text = vec![
        Line::from(""),
        Line::from(Span::styled(
            "Are you sure you want to delete this secret?",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(Span::styled(secret_name, Style::default().fg(Color::Red))),
        Line::from(""),
        Line::from(""),
        Line::from(vec![
            Span::styled("[y]", Style::default().fg(Color::Green)),
            Span::raw(" Yes   "),
            Span::styled("[n]", Style::default().fg(Color::Red)),
            Span::raw(" No"),
        ]),
    ];

    let paragraph = Paragraph::new(text)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Confirm Delete")
                .border_style(Style::default().fg(Color::Red)),
        )
        .alignment(ratatui::layout::Alignment::Center);

    frame.render_widget(paragraph, area);
}

fn render_help_bar<R: SecretsRepository>(frame: &mut Frame, area: Rect, app: &App<R>) {
    let help_text = match app.mode {
        Mode::Browse => {
            "[j/k] navigate  [l/Enter] select  [o] new  [d] delete  [r] refresh  [q] quit"
        }
        Mode::View => {
            if app.is_json_secret && app.value_visible {
                "[Esc/q] back  [j/k] navigate  [y/Enter] copy  [Space] hide  [e] edit"
            } else {
                "[Esc/q] back  [Space] toggle  [y] copy  [e] edit in $EDITOR"
            }
        }
        Mode::Create => "[Tab] switch field  [Enter] save  [Esc] cancel",
        Mode::Edit => "[Esc] cancel",
        Mode::DeleteConfirm => "[y] confirm  [n] cancel",
    };

    let help = Paragraph::new(help_text)
        .style(Style::default().fg(Color::DarkGray))
        .block(Block::default().borders(Borders::ALL));
    frame.render_widget(help, area);
}

fn render_error(frame: &mut Frame, message: &str) {
    let area = centered_rect(60, 15, frame.area());
    frame.render_widget(Clear, area);

    let paragraph = Paragraph::new(message)
        .style(Style::default().fg(Color::Red))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .title("Error")
                .border_style(Style::default().fg(Color::Red)),
        )
        .wrap(Wrap { trim: false });

    frame.render_widget(paragraph, area);
}

fn render_loading(frame: &mut Frame) {
    let area = centered_rect(30, 10, frame.area());
    frame.render_widget(Clear, area);

    let paragraph = Paragraph::new("Loading...")
        .style(Style::default().fg(Color::Yellow))
        .block(Block::default().borders(Borders::ALL))
        .alignment(ratatui::layout::Alignment::Center);

    frame.render_widget(paragraph, area);
}

/// Helper function to create a centered rect
fn centered_rect(percent_x: u16, percent_y: u16, r: Rect) -> Rect {
    let popup_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(r);

    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(popup_layout[1])[1]
}
