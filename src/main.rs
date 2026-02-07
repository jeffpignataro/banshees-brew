mod brewing;
mod customer;
mod events;
mod game;
mod inventory;
mod ui;

use std::io;
use std::time::Duration;

use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::crossterm::execute;
use ratatui::prelude::CrosstermBackend;
use ratatui::Terminal;

use game::{BrewingPhase, Game, GameState};

fn main() -> io::Result<()> {
    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut game = Game::new();
    let result = run_game_loop(&mut terminal, &mut game);

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;

    if let Err(e) = result {
        eprintln!("Error: {}", e);
    }

    Ok(())
}

fn run_game_loop(
    terminal: &mut Terminal<CrosstermBackend<io::Stdout>>,
    game: &mut Game,
) -> io::Result<()> {
    loop {
        terminal.draw(|frame| ui::draw(frame, game))?;

        if game.should_quit {
            return Ok(());
        }

        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }

                match key.code {
                    KeyCode::Char('q') => {
                        game.should_quit = true;
                    }
                    _ => handle_input(game, key.code),
                }
            }
        }
    }
}

fn handle_input(game: &mut Game, key: KeyCode) {
    match &game.state {
        GameState::MainMenu => handle_main_menu(game, key),
        GameState::Brewing(phase) => {
            let phase = phase.clone();
            handle_brewing(game, key, &phase);
        }
        GameState::PubOpen => handle_pub_open(game, key),
        GameState::EndOfDay => handle_end_of_day(game, key),
        GameState::GameOver => handle_game_over(game, key),
    }
}

fn handle_main_menu(game: &mut Game, key: KeyCode) {
    match key {
        KeyCode::Up | KeyCode::Char('k') => {
            if game.selected_index > 0 {
                game.selected_index -= 1;
            }
        }
        KeyCode::Down | KeyCode::Char('j') => {
            if game.selected_index < 1 {
                game.selected_index += 1;
            }
        }
        KeyCode::Enter => {
            game.handle_main_menu_input(game.selected_index);
        }
        _ => {}
    }
}

fn handle_brewing(game: &mut Game, key: KeyCode, phase: &BrewingPhase) {
    match phase {
        BrewingPhase::SelectStyle => match key {
            KeyCode::Up | KeyCode::Char('k') => {
                if game.selected_index > 0 {
                    game.selected_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if game.selected_index < brewing::BeerStyle::ALL.len() - 1 {
                    game.selected_index += 1;
                }
            }
            KeyCode::Enter => {
                game.handle_style_selection(game.selected_index);
            }
            KeyCode::Char('o') => {
                if !game.inventory.brewed_beers.is_empty() {
                    game.open_pub();
                } else {
                    game.log("Brew at least one beer before opening!");
                }
            }
            _ => {}
        },
        BrewingPhase::SelectIngredients => match key {
            KeyCode::Up | KeyCode::Char('k') => {
                if game.selected_index > 0 {
                    game.selected_index -= 1;
                }
            }
            KeyCode::Down | KeyCode::Char('j') => {
                if game.selected_index < brewing::Ingredient::ALL.len() - 1 {
                    game.selected_index += 1;
                }
            }
            KeyCode::Enter => {
                game.handle_ingredient_selection(game.selected_index);
            }
            KeyCode::Char('b') => {
                game.try_finish_brewing();
            }
            _ => {}
        },
    }
}

fn handle_pub_open(game: &mut Game, key: KeyCode) {
    match key {
        KeyCode::Char(' ') => {
            game.serve_current_customer();
        }
        KeyCode::Enter => {
            if game.current_customer_index >= game.customers.len() {
                game.end_of_day();
            }
        }
        _ => {}
    }
}

fn handle_end_of_day(game: &mut Game, key: KeyCode) {
    if key == KeyCode::Enter {
        game.advance_day();
    }
}

fn handle_game_over(game: &mut Game, key: KeyCode) {
    if key == KeyCode::Enter {
        *game = Game::new();
    }
}
