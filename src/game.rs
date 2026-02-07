use rand::Rng;

use crate::brewing::{Beer, BeerStyle, Ingredient};
use crate::customer::{Customer, Personality};
use crate::events::RandomEvent;
use crate::inventory::Inventory;

#[derive(Debug, Clone, PartialEq)]
pub enum GameState {
    MainMenu,
    Brewing(BrewingPhase),
    PubOpen,
    EndOfDay,
    GameOver,
}

#[derive(Debug, Clone, PartialEq)]
pub enum BrewingPhase {
    SelectStyle,
    SelectIngredients,
}

pub struct Game {
    pub pub_name: String,
    pub gold: i32,
    pub reputation: i32,
    pub day: u32,
    pub state: GameState,
    pub inventory: Inventory,
    pub customers: Vec<Customer>,
    pub current_customer_index: usize,
    pub message_log: Vec<String>,
    pub selected_index: usize,
    pub selected_style: Option<BeerStyle>,
    pub selected_ingredients: Vec<Ingredient>,
    pub day_gold_earned: i32,
    pub day_beers_sold: u32,
    pub day_reputation_change: i32,
    pub should_quit: bool,
    pub lucky_brew_bonus: bool,
    pub last_event: Option<String>,
}

impl Game {
    pub fn new() -> Self {
        Game {
            pub_name: "The Banshee's Brew".to_string(),
            gold: 100,
            reputation: 50,
            day: 1,
            state: GameState::MainMenu,
            inventory: Inventory::new(),
            customers: Vec::new(),
            current_customer_index: 0,
            message_log: vec!["Welcome to The Banshee's Brew!".to_string()],
            selected_index: 0,
            selected_style: None,
            selected_ingredients: Vec::new(),
            day_gold_earned: 0,
            day_beers_sold: 0,
            day_reputation_change: 0,
            should_quit: false,
            lucky_brew_bonus: false,
            last_event: None,
        }
    }

    pub fn log(&mut self, msg: impl Into<String>) {
        let msg = msg.into();
        self.message_log.push(msg);
        if self.message_log.len() > 50 {
            self.message_log.remove(0);
        }
    }

    pub fn start_new_game(&mut self) {
        *self = Game::new();
        self.state = GameState::Brewing(BrewingPhase::SelectStyle);
        self.log("Day 1 begins! Time to brew some beer.");
        self.log("Pick a style for your first brew.");
    }

    pub fn handle_main_menu_input(&mut self, selection: usize) {
        match selection {
            0 => self.start_new_game(),
            1 => self.should_quit = true,
            _ => {}
        }
    }

    pub fn handle_style_selection(&mut self, index: usize) {
        if index < BeerStyle::ALL.len() {
            let style = BeerStyle::ALL[index];
            self.selected_style = Some(style);
            self.selected_ingredients.clear();
            self.selected_index = 0;
            self.state = GameState::Brewing(BrewingPhase::SelectIngredients);
            self.log(format!("Selected style: {}. Now pick 2-3 ingredients.", style));
        }
    }

    pub fn handle_ingredient_selection(&mut self, index: usize) {
        if index < Ingredient::ALL.len() {
            let ingredient = Ingredient::ALL[index];

            if self.selected_ingredients.contains(&ingredient) {
                self.log(format!("Already added {}!", ingredient));
                return;
            }

            if self.inventory.ingredient_count(&ingredient) == 0 {
                self.log(format!("Out of {}!", ingredient));
                return;
            }

            self.selected_ingredients.push(ingredient);
            self.log(format!(
                "Added {} ({}/{} ingredients).",
                ingredient,
                self.selected_ingredients.len(),
                3
            ));

            if self.selected_ingredients.len() >= 3 {
                self.finish_brewing();
            }
        }
    }

    pub fn try_finish_brewing(&mut self) {
        if self.selected_ingredients.len() >= 2 {
            self.finish_brewing();
        } else {
            self.log("Need at least 2 ingredients! Keep picking.");
        }
    }

    fn finish_brewing(&mut self) {
        let style = self.selected_style.unwrap();
        let ingredients = self.selected_ingredients.clone();

        for ing in &ingredients {
            self.inventory.use_ingredient(ing);
        }

        let mut beer = Beer::brew(style, &ingredients);

        // Apply lucky brew bonus if active
        if self.lucky_brew_bonus {
            beer.quality = (beer.quality + 2).min(10);
            self.lucky_brew_bonus = false;
            self.log("Lucky brew bonus applied! +2 quality!");
        }

        let cost = beer.cost_to_brew;
        let name = beer.name.clone();
        let quality = beer.quality;
        let weirdness = beer.weirdness;

        self.gold -= cost;
        self.inventory.add_beer(beer);

        self.log(format!(
            "Brewed '{}' ({})! Quality: {}, Weirdness: {}, Cost: {}g",
            name, style, quality, weirdness, cost
        ));

        self.selected_style = None;
        self.selected_ingredients.clear();
        self.selected_index = 0;

        if self.inventory.brewed_beers.len() >= 2 || self.gold < 10 {
            self.open_pub();
        } else {
            self.state = GameState::Brewing(BrewingPhase::SelectStyle);
            self.log("Brew another, or press 'o' to open the pub!");
        }
    }

    pub fn open_pub(&mut self) {
        let mut rng = rand::thread_rng();
        let num_customers = rng.gen_range(3..=6);
        self.customers.clear();
        for _ in 0..num_customers {
            self.customers.push(Customer::generate_random(&mut rng));
        }
        self.current_customer_index = 0;
        self.day_gold_earned = 0;
        self.day_beers_sold = 0;
        self.day_reputation_change = 0;
        self.state = GameState::PubOpen;
        self.selected_index = 0;

        self.log(format!(
            "The pub is OPEN! {} customers tonight.",
            self.customers.len()
        ));

        if let Some(customer) = self.customers.first() {
            self.log(format!(
                "{} ({}) walks in wanting something with weirdness ~{}.",
                customer.name, customer.personality, customer.preferred_weirdness
            ));
        }
    }

    pub fn serve_current_customer(&mut self) {
        if self.current_customer_index >= self.customers.len() {
            self.end_of_day();
            return;
        }

        let mut rng = rand::thread_rng();
        let customer = self.customers[self.current_customer_index].clone();

        let beer_index = self
            .inventory
            .find_beer_for_weirdness(customer.preferred_weirdness);

        match beer_index {
            Some(idx) => {
                let beer = self.inventory.remove_beer(idx);
                let weirdness_diff = (beer.weirdness as i16 - customer.preferred_weirdness as i16)
                    .unsigned_abs() as u8;

                if weirdness_diff <= 2 {
                    let (msg, tip) = customer.reaction_happy(&mut rng);
                    let earnings = beer.sell_price + tip;
                    self.gold += earnings;
                    self.day_gold_earned += earnings;
                    self.day_beers_sold += 1;
                    self.day_reputation_change += 2;
                    self.log(format!(
                        "{} drinks '{}' - {}",
                        customer.name, beer.name, msg
                    ));
                    self.log(format!("Earned {}g (+ {}g tip)!", beer.sell_price, tip));
                } else {
                    let msg = customer.reaction_unhappy(&mut rng);
                    let partial = beer.sell_price / 2;
                    self.gold += partial;
                    self.day_gold_earned += partial;
                    self.day_reputation_change -= 3;
                    self.log(format!(
                        "{} tries '{}' - {}",
                        customer.name, beer.name, msg
                    ));
                    if customer.personality == Personality::Banshee {
                        self.day_reputation_change -= 2;
                        self.log("The other patrons cover their ears...");
                    }
                }
            }
            None => {
                let msg = customer.reaction_no_beer(&mut rng);
                self.day_reputation_change -= 2;
                self.log(format!("{}: {}", customer.name, msg));
            }
        }

        self.current_customer_index += 1;

        if self.current_customer_index < self.customers.len() {
            let next = &self.customers[self.current_customer_index];
            self.log(format!(
                "{} ({}) walks in wanting weirdness ~{}.",
                next.name, next.personality, next.preferred_weirdness
            ));
        } else {
            self.log("Last call! No more customers tonight.");
        }
    }

    pub fn end_of_day(&mut self) {
        self.reputation = (self.reputation + self.day_reputation_change).clamp(0, 100);
        self.state = GameState::EndOfDay;
        self.selected_index = 0;

        self.log(format!("=== End of Day {} ===", self.day));
        self.log(format!("Gold earned today: {}g", self.day_gold_earned));
        self.log(format!("Beers sold: {}", self.day_beers_sold));
        self.log(format!(
            "Reputation change: {}",
            if self.day_reputation_change >= 0 {
                format!("+{}", self.day_reputation_change)
            } else {
                self.day_reputation_change.to_string()
            }
        ));
    }

    pub fn advance_day(&mut self) {
        self.day += 1;
        self.inventory.restock_ingredients();
        self.last_event = None;

        if self.gold <= 0 {
            self.state = GameState::GameOver;
            self.log("You've gone bankrupt! The Banshee repossesses your pub.");
        } else if self.day > 30 {
            self.state = GameState::GameOver;
            self.log(format!(
                "30 days are up! Final score: {}g gold, {} reputation.",
                self.gold, self.reputation
            ));
        } else {
            RandomEvent::trigger_random_event(self);
            self.state = GameState::Brewing(BrewingPhase::SelectStyle);
            self.log(format!(
                "Day {} begins! Ingredients restocked. Time to brew!",
                self.day
            ));
        }
    }

    pub fn final_score(&self) -> i32 {
        self.gold + (self.reputation as i32 * 10)
    }
}
