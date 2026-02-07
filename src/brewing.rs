use rand::Rng;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BeerStyle {
    Bitter,
    Stout,
    Pale,
    Porter,
    BarleyWine,
}

impl BeerStyle {
    pub const ALL: [BeerStyle; 5] = [
        BeerStyle::Bitter,
        BeerStyle::Stout,
        BeerStyle::Pale,
        BeerStyle::Porter,
        BeerStyle::BarleyWine,
    ];

    pub fn base_quality(&self) -> u8 {
        match self {
            BeerStyle::Bitter => 5,
            BeerStyle::Stout => 6,
            BeerStyle::Pale => 4,
            BeerStyle::Porter => 5,
            BeerStyle::BarleyWine => 7,
        }
    }
}

impl fmt::Display for BeerStyle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BeerStyle::Bitter => write!(f, "Bitter"),
            BeerStyle::Stout => write!(f, "Stout"),
            BeerStyle::Pale => write!(f, "Pale Ale"),
            BeerStyle::Porter => write!(f, "Porter"),
            BeerStyle::BarleyWine => write!(f, "Barley Wine"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Ingredient {
    Malt,
    Hops,
    Yeast,
    BogWater,
    GhostPepper,
    Heather,
    Peat,
    MysteryMushroom,
}

impl Ingredient {
    pub const ALL: [Ingredient; 8] = [
        Ingredient::Malt,
        Ingredient::Hops,
        Ingredient::Yeast,
        Ingredient::BogWater,
        Ingredient::GhostPepper,
        Ingredient::Heather,
        Ingredient::Peat,
        Ingredient::MysteryMushroom,
    ];

    pub fn cost(&self) -> i32 {
        match self {
            Ingredient::Malt => 3,
            Ingredient::Hops => 4,
            Ingredient::Yeast => 2,
            Ingredient::BogWater => 1,
            Ingredient::GhostPepper => 6,
            Ingredient::Heather => 3,
            Ingredient::Peat => 2,
            Ingredient::MysteryMushroom => 8,
        }
    }

    pub fn weirdness_factor(&self) -> u8 {
        match self {
            Ingredient::Malt => 0,
            Ingredient::Hops => 0,
            Ingredient::Yeast => 0,
            Ingredient::BogWater => 3,
            Ingredient::GhostPepper => 5,
            Ingredient::Heather => 2,
            Ingredient::Peat => 3,
            Ingredient::MysteryMushroom => 7,
        }
    }

    pub fn quality_bonus(&self) -> i8 {
        match self {
            Ingredient::Malt => 2,
            Ingredient::Hops => 2,
            Ingredient::Yeast => 1,
            Ingredient::BogWater => -1,
            Ingredient::GhostPepper => -2,
            Ingredient::Heather => 1,
            Ingredient::Peat => 0,
            Ingredient::MysteryMushroom => 3,
        }
    }
}

impl fmt::Display for Ingredient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Ingredient::Malt => write!(f, "Malt"),
            Ingredient::Hops => write!(f, "Hops"),
            Ingredient::Yeast => write!(f, "Yeast"),
            Ingredient::BogWater => write!(f, "Bog Water"),
            Ingredient::GhostPepper => write!(f, "Ghost Pepper"),
            Ingredient::Heather => write!(f, "Heather"),
            Ingredient::Peat => write!(f, "Peat"),
            Ingredient::MysteryMushroom => write!(f, "Mystery Mushroom"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Beer {
    pub name: String,
    pub style: BeerStyle,
    pub quality: u8,
    pub weirdness: u8,
    pub cost_to_brew: i32,
    pub sell_price: i32,
}

impl Beer {
    pub fn brew(style: BeerStyle, ingredients: &[Ingredient]) -> Beer {
        let mut rng = rand::thread_rng();

        let name = generate_beer_name(&mut rng);

        let cost_to_brew: i32 = ingredients.iter().map(|i| i.cost()).sum::<i32>() + 5;

        let total_weirdness: u8 = ingredients
            .iter()
            .map(|i| i.weirdness_factor())
            .sum::<u8>()
            .min(10);

        let quality_mod: i8 = ingredients.iter().map(|i| i.quality_bonus()).sum();
        let base = style.base_quality() as i8;
        let quality = (base + quality_mod).clamp(1, 10) as u8;

        let sell_price = (quality as i32 * 3) + (total_weirdness as i32);

        Beer {
            name,
            style,
            quality,
            weirdness: total_weirdness,
            cost_to_brew,
            sell_price,
        }
    }
}

fn generate_beer_name(rng: &mut impl Rng) -> String {
    let first_words = [
        "Screaming",
        "Haunted",
        "Boggy",
        "Cursed",
        "Feral",
        "Misty",
        "Thundering",
        "Wobbling",
        "Drunken",
        "Ancient",
    ];
    let second_words = [
        "Banshee", "Goblin", "Moor", "Ghost", "Badger", "Puddle", "Storm", "Sheep", "Viking",
        "Hag",
    ];

    let first = first_words[rng.gen_range(0..first_words.len())];
    let second = second_words[rng.gen_range(0..second_words.len())];
    format!("{} {}", first, second)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_ingredient_costs() {
        assert_eq!(Ingredient::Malt.cost(), 3);
        assert_eq!(Ingredient::MysteryMushroom.cost(), 8);
    }

    #[test]
    fn test_brew_beer() {
        let beer = Beer::brew(BeerStyle::Bitter, &[Ingredient::Malt, Ingredient::Hops]);
        assert!(beer.quality >= 1 && beer.quality <= 10);
        assert!(beer.weirdness <= 10);
        assert!(beer.cost_to_brew > 0);
        assert!(!beer.name.is_empty());
    }

    #[test]
    fn test_weird_beer() {
        let beer = Beer::brew(
            BeerStyle::Stout,
            &[Ingredient::GhostPepper, Ingredient::MysteryMushroom],
        );
        assert!(beer.weirdness > 5);
    }
}
