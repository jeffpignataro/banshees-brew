use banshees_brew::brewing::{Beer, BeerStyle, Ingredient};
use banshees_brew::customer::{Customer, Personality};
use banshees_brew::game::{BrewingPhase, Game, GameState};
use banshees_brew::inventory::Inventory;

// === Game Initialization ===

#[test]
fn test_new_game_defaults() {
    let game = Game::new();
    assert_eq!(game.gold, 100);
    assert_eq!(game.reputation, 50);
    assert_eq!(game.day, 1);
    assert_eq!(game.state, GameState::MainMenu);
    assert!(!game.should_quit);
    assert!(game.message_log.len() >= 1);
}

#[test]
fn test_start_new_game_transitions_to_brewing() {
    let mut game = Game::new();
    game.start_new_game();
    assert_eq!(game.state, GameState::Brewing(BrewingPhase::SelectStyle));
    assert_eq!(game.day, 1);
    assert_eq!(game.gold, 100);
}

// === Brewing Flow ===

#[test]
fn test_style_selection() {
    let mut game = Game::new();
    game.start_new_game();
    game.handle_style_selection(0); // Bitter
    assert_eq!(game.selected_style, Some(BeerStyle::Bitter));
    assert_eq!(
        game.state,
        GameState::Brewing(BrewingPhase::SelectIngredients)
    );
}

#[test]
fn test_ingredient_selection_builds_up() {
    let mut game = Game::new();
    game.start_new_game();
    game.handle_style_selection(0);
    game.handle_ingredient_selection(0); // Malt
    assert_eq!(game.selected_ingredients.len(), 1);
    game.handle_ingredient_selection(1); // Hops
    assert_eq!(game.selected_ingredients.len(), 2);
}

#[test]
fn test_duplicate_ingredient_rejected() {
    let mut game = Game::new();
    game.start_new_game();
    game.handle_style_selection(0);
    game.handle_ingredient_selection(0); // Malt
    game.handle_ingredient_selection(0); // Malt again
    assert_eq!(game.selected_ingredients.len(), 1);
}

#[test]
fn test_three_ingredients_auto_brews() {
    let mut game = Game::new();
    game.start_new_game();
    game.handle_style_selection(0);
    game.handle_ingredient_selection(0); // Malt
    game.handle_ingredient_selection(1); // Hops
    game.handle_ingredient_selection(2); // Yeast
    // Should have brewed and either moved to next brew or pub
    assert!(!game.inventory.brewed_beers.is_empty() || game.state == GameState::PubOpen);
}

#[test]
fn test_brew_with_two_ingredients() {
    let mut game = Game::new();
    game.start_new_game();
    game.handle_style_selection(0);
    game.handle_ingredient_selection(0); // Malt
    game.handle_ingredient_selection(1); // Hops
    game.try_finish_brewing();
    assert!(
        game.inventory.brewed_beers.len() >= 1
            || game.state == GameState::Brewing(BrewingPhase::SelectStyle)
            || game.state == GameState::PubOpen
    );
}

#[test]
fn test_cant_brew_with_one_ingredient() {
    let mut game = Game::new();
    game.start_new_game();
    game.handle_style_selection(0);
    game.handle_ingredient_selection(0); // Malt only
    game.try_finish_brewing();
    // Should still be in ingredient selection
    assert_eq!(
        game.state,
        GameState::Brewing(BrewingPhase::SelectIngredients)
    );
}

// === Beer Properties ===

#[test]
fn test_beer_quality_in_range() {
    for _ in 0..20 {
        let beer = Beer::brew(BeerStyle::Stout, &[Ingredient::Malt, Ingredient::Hops]);
        assert!(beer.quality >= 1 && beer.quality <= 10);
    }
}

#[test]
fn test_beer_weirdness_capped() {
    let beer = Beer::brew(
        BeerStyle::Bitter,
        &[Ingredient::GhostPepper, Ingredient::MysteryMushroom],
    );
    assert!(beer.weirdness <= 10);
}

#[test]
fn test_normal_ingredients_low_weirdness() {
    let beer = Beer::brew(
        BeerStyle::Pale,
        &[Ingredient::Malt, Ingredient::Hops, Ingredient::Yeast],
    );
    assert_eq!(beer.weirdness, 0);
}

#[test]
fn test_beer_has_name() {
    let beer = Beer::brew(BeerStyle::Porter, &[Ingredient::Malt, Ingredient::Hops]);
    assert!(!beer.name.is_empty());
    assert!(beer.name.contains(' ')); // Two-word name
}

#[test]
fn test_beer_cost_includes_base() {
    let beer = Beer::brew(BeerStyle::Bitter, &[Ingredient::Malt, Ingredient::Hops]);
    let ingredient_cost = Ingredient::Malt.cost() + Ingredient::Hops.cost();
    assert_eq!(beer.cost_to_brew, ingredient_cost + 5);
}

// === Customer Generation ===

#[test]
fn test_customer_generation_valid() {
    let mut rng = rand::thread_rng();
    for _ in 0..50 {
        let customer = Customer::generate_random(&mut rng);
        assert!(!customer.name.is_empty());
        assert!(customer.patience > 0);
        assert!(customer.gold > 0);
        assert!(customer.preferred_weirdness <= 10);
    }
}

#[test]
fn test_banshee_customer_properties() {
    let banshee = Customer {
        name: "The Banshee".to_string(),
        personality: Personality::Banshee,
        patience: 3,
        preferred_weirdness: 7,
        gold: 30,
    };
    assert_eq!(banshee.personality, Personality::Banshee);
    let mut rng = rand::thread_rng();
    let (msg, tip) = banshee.reaction_happy(&mut rng);
    assert!(!msg.is_empty());
    assert_eq!(tip, 5);
}

#[test]
fn test_normal_customer_tip() {
    let customer = Customer {
        name: "Big Dave".to_string(),
        personality: Personality::Normal,
        patience: 5,
        preferred_weirdness: 3,
        gold: 20,
    };
    let mut rng = rand::thread_rng();
    let (_, tip) = customer.reaction_happy(&mut rng);
    assert_eq!(tip, 1);
}

// === Inventory Management ===

#[test]
fn test_inventory_starts_stocked() {
    let inv = Inventory::new();
    for ing in &Ingredient::ALL {
        assert_eq!(inv.ingredient_count(ing), 5);
    }
}

#[test]
fn test_inventory_restock() {
    let mut inv = Inventory::new();
    inv.use_ingredient(&Ingredient::Malt);
    inv.use_ingredient(&Ingredient::Malt);
    assert_eq!(inv.ingredient_count(&Ingredient::Malt), 3);
    inv.restock_ingredients();
    assert_eq!(inv.ingredient_count(&Ingredient::Malt), 6);
}

#[test]
fn test_cant_use_empty_ingredient() {
    let mut inv = Inventory::new();
    for _ in 0..5 {
        assert!(inv.use_ingredient(&Ingredient::Malt));
    }
    assert!(!inv.use_ingredient(&Ingredient::Malt));
}

#[test]
fn test_find_matching_beer() {
    let mut inv = Inventory::new();
    let beer = Beer::brew(
        BeerStyle::Stout,
        &[Ingredient::BogWater, Ingredient::GhostPepper],
    );
    let weirdness = beer.weirdness;
    inv.add_beer(beer);
    // Should find it when target is within +-2
    assert!(inv.find_beer_for_weirdness(weirdness).is_some());
    if weirdness >= 2 {
        assert!(inv.find_beer_for_weirdness(weirdness - 2).is_some());
    }
}

#[test]
fn test_no_matching_beer_returns_none() {
    let mut inv = Inventory::new();
    let beer = Beer::brew(
        BeerStyle::Pale,
        &[Ingredient::Malt, Ingredient::Hops, Ingredient::Yeast],
    );
    inv.add_beer(beer); // weirdness 0
    assert!(inv.find_beer_for_weirdness(10).is_none());
}

// === State Transitions ===

#[test]
fn test_open_pub_generates_customers() {
    let mut game = Game::new();
    game.start_new_game();
    // Brew a beer first
    game.handle_style_selection(0);
    game.handle_ingredient_selection(0);
    game.handle_ingredient_selection(1);
    game.try_finish_brewing();
    game.open_pub();
    assert_eq!(game.state, GameState::PubOpen);
    assert!(!game.customers.is_empty());
    assert!(game.customers.len() >= 3 && game.customers.len() <= 6);
}

#[test]
fn test_end_of_day_updates_reputation() {
    let mut game = Game::new();
    game.start_new_game();
    game.day_reputation_change = 10;
    game.end_of_day();
    assert_eq!(game.state, GameState::EndOfDay);
    assert_eq!(game.reputation, 60);
}

#[test]
fn test_advance_day_increments() {
    let mut game = Game::new();
    game.start_new_game();
    game.end_of_day();
    game.advance_day();
    assert_eq!(game.day, 2);
    assert_eq!(game.state, GameState::Brewing(BrewingPhase::SelectStyle));
}

// === Edge Cases / Game Over ===

#[test]
fn test_bankruptcy_game_over() {
    let mut game = Game::new();
    game.start_new_game();
    game.gold = 0;
    game.end_of_day();
    game.advance_day();
    assert_eq!(game.state, GameState::GameOver);
}

#[test]
fn test_day_31_game_over() {
    let mut game = Game::new();
    game.start_new_game();
    game.day = 30;
    game.end_of_day();
    game.advance_day();
    assert_eq!(game.state, GameState::GameOver);
}

#[test]
fn test_reputation_clamped() {
    let mut game = Game::new();
    game.start_new_game();
    game.day_reputation_change = 200;
    game.end_of_day();
    assert_eq!(game.reputation, 100);

    let mut game2 = Game::new();
    game2.start_new_game();
    game2.day_reputation_change = -200;
    game2.end_of_day();
    assert_eq!(game2.reputation, 0);
}

#[test]
fn test_final_score_calculation() {
    let mut game = Game::new();
    game.gold = 200;
    game.reputation = 80;
    assert_eq!(game.final_score(), 200 + 800);
}

#[test]
fn test_message_log_doesnt_overflow() {
    let mut game = Game::new();
    for i in 0..100 {
        game.log(format!("Message {}", i));
    }
    assert!(game.message_log.len() <= 51);
}

// === All Beer Styles Brewable ===

#[test]
fn test_all_styles_produce_valid_beer() {
    for style in &BeerStyle::ALL {
        let beer = Beer::brew(*style, &[Ingredient::Malt, Ingredient::Hops]);
        assert!(beer.quality >= 1);
        assert!(beer.sell_price > 0);
    }
}

// === All Ingredient Properties Valid ===

#[test]
fn test_all_ingredients_have_costs() {
    for ing in &Ingredient::ALL {
        assert!(ing.cost() > 0);
        assert!(ing.weirdness_factor() <= 10);
    }
}

// === NEW TESTS ===

#[test]
fn test_serve_customer_earns_gold() {
    let mut game = Game::new();
    game.start_new_game();
    // Brew a low-weirdness beer
    game.handle_style_selection(2); // Pale Ale
    game.handle_ingredient_selection(0); // Malt
    game.handle_ingredient_selection(1); // Hops
    game.try_finish_brewing();
    // Open pub
    game.open_pub();
    assert_eq!(game.state, GameState::PubOpen);
    // Should have at least one customer
    assert!(!game.customers.is_empty());
    let initial_customer_index = game.current_customer_index;
    let initial_gold = game.gold;
    // Serve the customer
    game.serve_current_customer();
    // Index should increment
    assert_eq!(game.current_customer_index, initial_customer_index + 1);
    // Gold should have increased or stayed the same (served a customer)
    // The customer may be unsatisfied but still pays something
    assert!(game.gold >= initial_gold);
}

#[test]
fn test_serve_when_no_beer_hurts_reputation() {
    let mut game = Game::new();
    game.start_new_game();
    // Brew one beer
    game.handle_style_selection(0); // Bitter
    game.handle_ingredient_selection(0); // Malt
    game.handle_ingredient_selection(1); // Hops
    game.try_finish_brewing();
    // Open pub
    game.open_pub();
    let initial_reputation_change = game.day_reputation_change;
    // Remove all beers from inventory
    game.inventory.brewed_beers.clear();
    // Serve customer (no beer available)
    game.serve_current_customer();
    // day_reputation_change should have decreased (no beer costs -2)
    assert!(game.day_reputation_change < initial_reputation_change);
}

#[test]
fn test_full_day_cycle() {
    let mut game = Game::new();
    game.start_new_game();
    // Brew beers
    game.handle_style_selection(0);
    game.handle_ingredient_selection(0);
    game.handle_ingredient_selection(1);
    game.try_finish_brewing();
    // Open pub
    game.open_pub();
    assert_eq!(game.state, GameState::PubOpen);
    // Serve all customers
    while game.state == GameState::PubOpen {
        game.serve_current_customer();
    }
    // Should be at EndOfDay
    assert_eq!(game.state, GameState::EndOfDay);
    // Advance day
    game.advance_day();
    // Day should be 2
    assert_eq!(game.day, 2);
    // Should be back to Brewing
    assert_eq!(game.state, GameState::Brewing(BrewingPhase::SelectStyle));
}

#[test]
fn test_weird_beer_matches_banshee() {
    let beer = Beer::brew(
        BeerStyle::Stout,
        &[Ingredient::GhostPepper, Ingredient::MysteryMushroom, Ingredient::Peat],
    );
    // Should have high weirdness (GhostPepper=5 + MysteryMushroom=7 + Peat=3 = 15 capped at 10)
    assert!(beer.weirdness >= 5);
    assert!(beer.weirdness <= 10);
    // This beer should be findable for weirdness 7 or nearby
    // Since find_beer_for_weirdness allows ±2 range, test with actual weirdness
    let mut inv = Inventory::new();
    inv.add_beer(beer.clone());
    // Should find it when looking for its actual weirdness
    assert!(inv.find_beer_for_weirdness(beer.weirdness).is_some());
}

#[test]
fn test_beer_sell_price_formula() {
    let beer = Beer::brew(BeerStyle::Bitter, &[Ingredient::Malt, Ingredient::Hops]);
    let expected_price = (beer.quality as i32 * 3) + (beer.weirdness as i32);
    assert_eq!(beer.sell_price, expected_price);
}

#[test]
fn test_posh_customer_low_weirdness() {
    let posh = Customer {
        name: "Duchess".to_string(),
        personality: Personality::Posh,
        patience: 6,
        preferred_weirdness: 1,
        gold: 40,
    };
    let mut rng = rand::thread_rng();
    let (_, tip) = posh.reaction_happy(&mut rng);
    assert_eq!(tip, 3);
}

#[test]
fn test_rowdy_customer_tip() {
    let rowdy = Customer {
        name: "Big Dave".to_string(),
        personality: Personality::Rowdy,
        patience: 4,
        preferred_weirdness: 4,
        gold: 18,
    };
    let mut rng = rand::thread_rng();
    let (_, tip) = rowdy.reaction_happy(&mut rng);
    assert_eq!(tip, 2);
}

#[test]
fn test_remove_beer_from_inventory() {
    let mut inv = Inventory::new();
    let beer = Beer::brew(BeerStyle::Porter, &[Ingredient::Malt, Ingredient::Hops]);
    inv.add_beer(beer);
    assert_eq!(inv.brewed_beers.len(), 1);
    let removed = inv.remove_beer(0);
    assert_eq!(inv.brewed_beers.len(), 0);
    assert!(!removed.name.is_empty());
}

#[test]
fn test_game_over_resets_on_enter() {
    let mut game = Game::new();
    game.start_new_game();
    // Force bankruptcy
    game.gold = 0;
    game.end_of_day();
    game.advance_day();
    assert_eq!(game.state, GameState::GameOver);
    // Start a fresh game
    game.start_new_game();
    // Should reset to defaults
    assert_eq!(game.gold, 100);
    assert_eq!(game.reputation, 50);
    assert_eq!(game.day, 1);
    assert_eq!(game.state, GameState::Brewing(BrewingPhase::SelectStyle));
}

#[test]
fn test_barley_wine_highest_base_quality() {
    let base_qualities: Vec<u8> = BeerStyle::ALL
        .iter()
        .map(|style| style.base_quality())
        .collect();
    let barley_wine_quality = BeerStyle::BarleyWine.base_quality();
    for quality in base_qualities {
        assert!(barley_wine_quality >= quality);
    }
}
