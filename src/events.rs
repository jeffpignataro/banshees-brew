use rand::Rng;

use crate::game::Game;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RandomEvent {
    BarrelLeak,
    TravelingMerchant,
    PubInspection,
    TheBansheeSings,
    BarFight,
    LuckyBrew,
}

impl RandomEvent {
    pub fn name(&self) -> &str {
        match self {
            RandomEvent::BarrelLeak => "Barrel Leak!",
            RandomEvent::TravelingMerchant => "Traveling Merchant",
            RandomEvent::PubInspection => "Pub Inspection",
            RandomEvent::TheBansheeSings => "The Banshee Sings!",
            RandomEvent::BarFight => "Bar Fight!",
            RandomEvent::LuckyBrew => "Lucky Brew",
        }
    }

    pub fn description(&self) -> &str {
        match self {
            RandomEvent::BarrelLeak => "A barrel sprung a leak overnight! Some beer was lost.",
            RandomEvent::TravelingMerchant => "A merchant offers rare ingredients at a discount!",
            RandomEvent::PubInspection => "The pub inspector visited. They judged your establishment.",
            RandomEvent::TheBansheeSings => "The Banshee herself sang in your pub! Word spreads far and wide!",
            RandomEvent::BarFight => "A fight broke out! Tables were smashed and repairs are needed.",
            RandomEvent::LuckyBrew => "You feel inspired! Your next brew will be extra special.",
        }
    }

    pub fn apply(&self, game: &mut Game) {
        match self {
            RandomEvent::BarrelLeak => {
                if !game.inventory.brewed_beers.is_empty() {
                    let index = rand::thread_rng().gen_range(0..game.inventory.brewed_beers.len());
                    let beer = game.inventory.remove_beer(index);
                    game.log(format!("Lost '{}' to the leak!", beer.name));
                } else {
                    game.log("Lucky! No beer in stock to lose.");
                }
            }
            RandomEvent::TravelingMerchant => {
                let discount = 5;
                game.gold += discount;
                game.log(format!("Merchant gave you {}g worth of free ingredients!", discount));
            }
            RandomEvent::PubInspection => {
                let mut rng = rand::thread_rng();
                if game.reputation >= 60 {
                    let bonus = rng.gen_range(3..=6);
                    game.reputation = (game.reputation + bonus).min(100);
                    game.log(format!("Inspector impressed! Reputation +{}", bonus));
                } else {
                    let penalty = rng.gen_range(2..=5);
                    game.reputation = (game.reputation - penalty).max(0);
                    game.log(format!("Inspector not pleased. Reputation -{}", penalty));
                }
            }
            RandomEvent::TheBansheeSings => {
                let bonus = 15;
                game.reputation = (game.reputation + bonus).min(100);
                game.log(format!("THE BANSHEE SANG! Reputation +{} !!!", bonus));
            }
            RandomEvent::BarFight => {
                let repair_cost = rand::thread_rng().gen_range(10..=20);
                game.gold -= repair_cost;
                game.log(format!("Repairs cost {}g!", repair_cost));
            }
            RandomEvent::LuckyBrew => {
                game.lucky_brew_bonus = true;
                game.log("Your next beer will have +2 quality!");
            }
        }
    }

    pub fn trigger_random_event(game: &mut Game) {
        let mut rng = rand::thread_rng();

        // 50% chance of an event
        if !rng.gen_bool(0.5) {
            return;
        }

        let events = [
            RandomEvent::BarrelLeak,
            RandomEvent::TravelingMerchant,
            RandomEvent::PubInspection,
            RandomEvent::TheBansheeSings,
            RandomEvent::BarFight,
            RandomEvent::LuckyBrew,
        ];

        let event = events[rng.gen_range(0..events.len())];
        game.last_event = Some(format!("{}: {}", event.name(), event.description()));
        game.log(format!("*** {} ***", event.name()));
        game.log(event.description());
        event.apply(game);
    }
}
