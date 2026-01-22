use std::io;
use std::time::Duration;

use clap::Parser;
use crossterm::{
    event::{self, Event, KeyCode, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::prelude::*;

use rasm_tui::app::{App, Mode};
use rasm_tui::clipboard::copy_to_clipboard;
use rasm_tui::editor::{edit_in_external_editor, EditorResult};
use rasm_tui::secrets::{AwsSecretsRepository, SecretsRepository};
use rasm_tui::ui::render;

#[derive(Parser)]
#[command(version, about = "Terminal UI for AWS Secrets Manager")]
struct Cli {}

#[tokio::main]
async fn main() -> io::Result<()> {
    // Parse CLI arguments (handles --help and --version)
    let _cli = Cli::parse();

    // Setup terminal
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    // Create app with AWS repository
    let repo = AwsSecretsRepository::new().await;
    let mut app = App::new(repo);

    // Load initial secrets
    if let Err(e) = app.load_secrets().await {
        app.error = Some(format!("Failed to load secrets: {}", e));
    }

    // Main loop
    let result = run_app(&mut terminal, &mut app).await;

    // Restore terminal
    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    result
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    app: &mut App<AwsSecretsRepository>,
) -> io::Result<()> {
    let mut pending_g = false; // Track if 'g' was pressed for 'gg' sequence

    loop {
        terminal.draw(|f| render(f, app))?;

        // Poll for events with timeout to allow async operations
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                // Clear error on any key press
                app.error = None;

                // Handle Ctrl+C to quit
                if key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c') {
                    return Ok(());
                }

                match app.mode {
                    Mode::Browse => match key.code {
                        KeyCode::Char('q') => return Ok(()),
                        KeyCode::Char('j') | KeyCode::Down => {
                            pending_g = false;
                            app.move_down();
                        }
                        KeyCode::Char('k') | KeyCode::Up => {
                            pending_g = false;
                            app.move_up();
                        }
                        KeyCode::Char('h') | KeyCode::Left => {
                            pending_g = false;
                            app.collapse_or_back();
                        }
                        KeyCode::Char('l') | KeyCode::Right | KeyCode::Enter => {
                            pending_g = false;
                            app.select().await;
                        }
                        KeyCode::Char('g') => {
                            if pending_g {
                                app.go_to_top();
                                pending_g = false;
                            } else {
                                pending_g = true;
                            }
                        }
                        KeyCode::Char('G') => {
                            pending_g = false;
                            app.go_to_bottom();
                        }
                        KeyCode::Char('o') => {
                            pending_g = false;
                            app.start_create();
                        }
                        KeyCode::Char('d') => {
                            pending_g = false;
                            app.start_delete();
                        }
                        KeyCode::Char('r') => {
                            pending_g = false;
                            let _ = app.load_secrets().await;
                        }
                        _ => {
                            pending_g = false;
                        }
                    },
                    Mode::View => match key.code {
                        KeyCode::Esc | KeyCode::Char('q') => app.cancel(),
                        KeyCode::Char(' ') => app.toggle_value_visibility(),
                        KeyCode::Char('j') | KeyCode::Down => {
                            if app.is_json_secret && app.value_visible {
                                app.json_field_down();
                            }
                        }
                        KeyCode::Char('k') | KeyCode::Up => {
                            if app.is_json_secret && app.value_visible {
                                app.json_field_up();
                            }
                        }
                        KeyCode::Char('y') | KeyCode::Enter => {
                            if app.value_visible {
                                if let Some(value) = app.selected_json_value() {
                                    if let Err(e) = copy_to_clipboard(value) {
                                        app.error = Some(format!("Failed to copy: {}", e));
                                    }
                                }
                            } else {
                                app.error =
                                    Some("Press Space to reveal value before copying".to_string());
                            }
                        }
                        KeyCode::Char('e') | KeyCode::Char('i') => {
                            if let Some(secret) = &app.selected_secret {
                                let value = secret.value.clone();
                                let name = secret.name.clone();

                                // Leave TUI for external editor
                                disable_raw_mode()?;
                                execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
                                terminal.show_cursor()?;

                                // Run external editor
                                let result = edit_in_external_editor(&value);

                                // Re-enter TUI
                                enable_raw_mode()?;
                                execute!(terminal.backend_mut(), EnterAlternateScreen)?;
                                terminal.hide_cursor()?;
                                terminal.clear()?;

                                // Handle result
                                match result {
                                    Ok(EditorResult::Saved(new_value)) => {
                                        app.loading = true;
                                        match app.repo.update(&name, &new_value).await {
                                            Ok(updated) => {
                                                app.selected_secret = Some(updated);
                                                app.loading = false;
                                            }
                                            Err(e) => {
                                                app.error = Some(e.to_string());
                                                app.loading = false;
                                            }
                                        }
                                    }
                                    Ok(EditorResult::Cancelled) => {
                                        // User cancelled or no changes
                                    }
                                    Err(e) => {
                                        app.error = Some(format!("Editor error: {}", e));
                                    }
                                }
                            }
                        }
                        KeyCode::Char('h') | KeyCode::Left => app.collapse_or_back(),
                        _ => {}
                    },
                    Mode::Create => match key.code {
                        KeyCode::Esc => app.cancel(),
                        KeyCode::Enter => app.confirm_create().await,
                        KeyCode::Tab => app.next_field(),
                        KeyCode::Backspace => app.handle_backspace(),
                        KeyCode::Char(c) => app.handle_char(c),
                        _ => {}
                    },
                    Mode::Edit => {
                        // Mode::Edit is no longer used - editing happens in external $EDITOR
                        app.cancel();
                    }
                    Mode::DeleteConfirm => match key.code {
                        KeyCode::Char('y') | KeyCode::Char('Y') => app.confirm_delete().await,
                        KeyCode::Char('n') | KeyCode::Char('N') | KeyCode::Esc => app.cancel(),
                        _ => {}
                    },
                }
            }
        }
    }
}
