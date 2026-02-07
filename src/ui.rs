use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, List, ListItem, Paragraph, Wrap},
};

use crate::brewing::{BeerStyle, Ingredient};
use crate::game::{BrewingPhase, Game, GameState};

pub fn draw(frame: &mut Frame, game: &Game) {
    let area = frame.area();

    let main_layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(10),
            Constraint::Length(3),
        ])
        .split(area);

    draw_title_bar(frame, main_layout[0], game);
    draw_main_content(frame, main_layout[1], game);
    draw_status_bar(frame, main_layout[2], game);
}

fn draw_title_bar(frame: &mut Frame, area: Rect, game: &Game) {
    let title = Line::from(vec![
        Span::styled(format!(" {} ", game.pub_name), Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD)),
        Span::raw(" | "),
        Span::styled(format!("Day {}", game.day), Style::default().fg(Color::Cyan)),
        Span::raw(" | "),
        Span::styled(
            format!("{} beers in stock", game.inventory.brewed_beers.len()),
            Style::default().fg(Color::Green),
        ),
    ]);

    let block = Block::bordered()
        .title("  Banshee's Brew - Northern Brewery Simulator  ")
        .style(Style::default().fg(Color::White));

    let paragraph = Paragraph::new(title).block(block);
    frame.render_widget(paragraph, area);
}

fn draw_status_bar(frame: &mut Frame, area: Rect, game: &Game) {
    let status = Line::from(vec![
        Span::styled(
            format!(" Gold: {}g ", game.gold),
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" | "),
        Span::styled(
            format!("Reputation: {}/100 ", game.reputation),
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        ),
        Span::raw(" | "),
        Span::styled(
            " [q]uit [Enter]select [Up/Down]navigate ",
            Style::default().fg(Color::DarkGray),
        ),
    ]);

    let block = Block::bordered();
    let paragraph = Paragraph::new(status).block(block);
    frame.render_widget(paragraph, area);
}

fn draw_main_content(frame: &mut Frame, area: Rect, game: &Game) {
    let content_layout = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(65), Constraint::Percentage(35)])
        .split(area);

    match &game.state {
        GameState::MainMenu => draw_main_menu(frame, content_layout[0], game),
        GameState::Brewing(phase) => draw_brewing(frame, content_layout[0], game, phase),
        GameState::PubOpen => draw_pub_open(frame, content_layout[0], game),
        GameState::EndOfDay => draw_end_of_day(frame, content_layout[0], game),
        GameState::GameOver => draw_game_over(frame, content_layout[0], game),
    }

    draw_message_log(frame, content_layout[1], game);
}

fn draw_main_menu(frame: &mut Frame, area: Rect, game: &Game) {
    let ascii_art = vec![
        "",
        "        ____",
        "       |    |",
        "       |    |  ~~",
        "       |    | ~  ~",
        "       |    |~~~~~~",
        "       |    |######",
        "       |    |######",
        "       |    |######",
        "       |____|######",
        "       (__________)  ",
        "",
        "   THE BANSHEE'S BREW",
        "   ~~~~~~~~~~~~~~~~~~~",
        "   A Northern Brewery Simulator",
        "   Where the beer is weird and",
        "   the patrons are weirder.",
        "",
    ];

    let mut lines: Vec<Line> = ascii_art
        .iter()
        .map(|s| Line::from(Span::styled(*s, Style::default().fg(Color::Yellow))))
        .collect();

    let menu_items = ["  > New Game", "  > Quit"];
    for (i, item) in menu_items.iter().enumerate() {
        let style = if i == game.selected_index {
            Style::default()
                .fg(Color::Yellow)
                .add_modifier(Modifier::BOLD | Modifier::REVERSED)
        } else {
            Style::default().fg(Color::White)
        };
        lines.push(Line::from(Span::styled(*item, style)));
    }

    let block = Block::bordered().title(" Main Menu ");
    let paragraph = Paragraph::new(lines).block(block);
    frame.render_widget(paragraph, area);
}

fn draw_brewing(frame: &mut Frame, area: Rect, game: &Game, phase: &BrewingPhase) {
    match phase {
        BrewingPhase::SelectStyle => draw_style_selection(frame, area, game),
        BrewingPhase::SelectIngredients => draw_ingredient_selection(frame, area, game),
    }
}

fn draw_style_selection(frame: &mut Frame, area: Rect, game: &Game) {
    let items: Vec<ListItem> = BeerStyle::ALL
        .iter()
        .enumerate()
        .map(|(i, style)| {
            let content = format!("  {} (base quality: {})", style, style.base_quality());
            let style_attr = if i == game.selected_index {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD | Modifier::REVERSED)
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(Line::from(Span::styled(content, style_attr)))
        })
        .collect();

    let block = Block::bordered().title(" Select Beer Style [Enter to choose, 'o' to open pub] ");
    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}

fn draw_ingredient_selection(frame: &mut Frame, area: Rect, game: &Game) {
    let items: Vec<ListItem> = Ingredient::ALL
        .iter()
        .enumerate()
        .map(|(i, ing)| {
            let count = game.inventory.ingredient_count(ing);
            let selected = if game.selected_ingredients.contains(ing) {
                " [ADDED]"
            } else {
                ""
            };
            let content = format!(
                "  {} - Cost: {}g, Weird: +{}, Stock: {}{}",
                ing,
                ing.cost(),
                ing.weirdness_factor(),
                count,
                selected
            );
            let style = if i == game.selected_index {
                Style::default()
                    .fg(Color::Cyan)
                    .add_modifier(Modifier::BOLD | Modifier::REVERSED)
            } else if game.selected_ingredients.contains(ing) {
                Style::default().fg(Color::Green)
            } else if count == 0 {
                Style::default().fg(Color::DarkGray)
            } else {
                Style::default().fg(Color::White)
            };
            ListItem::new(Line::from(Span::styled(content, style)))
        })
        .collect();

    let title = format!(
        " Select Ingredients ({}/3) [Enter to add, 'b' to brew with 2+] ",
        game.selected_ingredients.len()
    );
    let block = Block::bordered().title(title);
    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}

fn draw_pub_open(frame: &mut Frame, area: Rect, game: &Game) {
    let mut lines = Vec::new();

    lines.push(Line::from(Span::styled(
        format!(
            " Customers: {}/{}",
            game.current_customer_index,
            game.customers.len()
        ),
        Style::default().fg(Color::White).add_modifier(Modifier::BOLD),
    )));
    lines.push(Line::from(""));

    if game.current_customer_index < game.customers.len() {
        let customer = &game.customers[game.current_customer_index];
        lines.push(Line::from(Span::styled(
            format!(" Current: {} ({})", customer.name, customer.personality),
            Style::default().fg(if customer.personality == crate::customer::Personality::Banshee {
                Color::Red
            } else {
                Color::Cyan
            }).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(format!(
            "   Wants weirdness: ~{}",
            customer.preferred_weirdness
        )));
        lines.push(Line::from(format!("   Patience: {}", customer.patience)));
        lines.push(Line::from(format!("   Gold: {}g", customer.gold)));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            " Press [Space] to serve them!",
            Style::default().fg(Color::Yellow),
        )));
    } else {
        lines.push(Line::from(Span::styled(
            " All customers served!",
            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
        lines.push(Line::from(Span::styled(
            " Press [Enter] to end the day.",
            Style::default().fg(Color::Yellow),
        )));
    }

    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        " Beers in stock:",
        Style::default().add_modifier(Modifier::BOLD),
    )));
    if game.inventory.brewed_beers.is_empty() {
        lines.push(Line::from(Span::styled(
            "   (none - you're dry!)",
            Style::default().fg(Color::Red),
        )));
    } else {
        for beer in &game.inventory.brewed_beers {
            lines.push(Line::from(vec![
                Span::styled(format!("   {} ", beer.name), Style::default().fg(Color::Cyan)),
                Span::raw(format!(
                    "({}) Q:{} W:{} - {}g",
                    beer.style, beer.quality, beer.weirdness, beer.sell_price
                )),
            ]));
        }
    }

    let block = Block::bordered().title(" Pub is OPEN! ");
    let paragraph = Paragraph::new(lines).block(block).wrap(Wrap { trim: false });
    frame.render_widget(paragraph, area);
}

fn draw_end_of_day(frame: &mut Frame, area: Rect, game: &Game) {
    let rep_color = if game.day_reputation_change >= 0 {
        Color::Green
    } else {
        Color::Red
    };

    let mut lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            format!("  === End of Day {} ===", game.day),
            Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::raw("  Gold earned: "),
            Span::styled(
                format!("{}g", game.day_gold_earned),
                Style::default().fg(Color::Yellow),
            ),
        ]),
        Line::from(vec![
            Span::raw("  Beers sold: "),
            Span::styled(
                format!("{}", game.day_beers_sold),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(vec![
            Span::raw("  Reputation: "),
            Span::styled(
                format!(
                    "{}{} (now {}/100)",
                    if game.day_reputation_change >= 0 { "+" } else { "" },
                    game.day_reputation_change,
                    game.reputation
                ),
                Style::default().fg(rep_color),
            ),
        ]),
        Line::from(vec![
            Span::raw("  Total gold: "),
            Span::styled(
                format!("{}g", game.gold),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
    ];

    // Show last event if one occurred
    if let Some(ref event) = game.last_event {
        lines.push(Line::from(Span::styled(
            format!("  Event: {}", event),
            Style::default().fg(Color::Magenta).add_modifier(Modifier::BOLD),
        )));
        lines.push(Line::from(""));
    }

    lines.push(Line::from(Span::styled(
        "  Ingredients restocked overnight.",
        Style::default().fg(Color::Green),
    )));
    lines.push(Line::from(""));
    lines.push(Line::from(Span::styled(
        "  Press [Enter] to start the next day!",
        Style::default().fg(Color::Yellow),
    )));

    let block = Block::bordered().title(" Daily Summary ");
    let paragraph = Paragraph::new(lines).block(block);
    frame.render_widget(paragraph, area);
}

fn draw_game_over(frame: &mut Frame, area: Rect, game: &Game) {
    let score = game.final_score();
    let rating = match score {
        s if s > 500 => "LEGENDARY BREWMASTER!",
        s if s > 300 => "Master Brewer - The Banshee is proud!",
        s if s > 150 => "Decent Publican - Not bad, pet!",
        s if s > 50 => "Struggling Barkeep - Could be worse...",
        _ => "Absolute Disaster - The Banshee weeps.",
    };

    let lines = vec![
        Line::from(""),
        Line::from(Span::styled(
            "  GAME OVER",
            Style::default().fg(Color::Red).add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(vec![
            Span::raw("  Final Gold: "),
            Span::styled(
                format!("{}g", game.gold),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::raw("  Final Reputation: "),
            Span::styled(
                format!("{}/100", game.reputation),
                Style::default().fg(Color::Green),
            ),
        ]),
        Line::from(vec![
            Span::raw("  Days Survived: "),
            Span::styled(
                format!("{}", game.day),
                Style::default().fg(Color::Cyan),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::raw("  SCORE: "),
            Span::styled(
                format!("{}", score),
                Style::default().fg(Color::Yellow).add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(Span::styled(
            format!("  \"{}\"", rating),
            Style::default().fg(Color::Magenta).add_modifier(Modifier::ITALIC),
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  Press [Enter] for Main Menu, [q] to Quit",
            Style::default().fg(Color::Yellow),
        )),
    ];

    let block = Block::bordered().title(" GAME OVER ");
    let paragraph = Paragraph::new(lines).block(block);
    frame.render_widget(paragraph, area);
}

fn draw_message_log(frame: &mut Frame, area: Rect, game: &Game) {
    let visible_count = (area.height as usize).saturating_sub(2);
    let start = game.message_log.len().saturating_sub(visible_count);
    let items: Vec<ListItem> = game.message_log[start..]
        .iter()
        .map(|msg| {
            let color = if msg.contains("AAAE") || msg.contains("SHRIEEE") || msg.contains("wails")
            {
                Color::Red
            } else if msg.contains("gold") || msg.contains("Gold") || msg.contains("Earned") {
                Color::Yellow
            } else if msg.contains("Brewed") || msg.contains("purr") || msg.contains("jig") {
                Color::Green
            } else if msg.contains("===") {
                Color::Cyan
            } else {
                Color::White
            };
            ListItem::new(Line::from(Span::styled(
                format!(" {}", msg),
                Style::default().fg(color),
            )))
        })
        .collect();

    let block = Block::bordered()
        .title(" Event Log ")
        .style(Style::default().fg(Color::DarkGray));
    let list = List::new(items).block(block);
    frame.render_widget(list, area);
}
