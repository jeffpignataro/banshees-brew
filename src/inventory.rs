use crate::brewing::{Beer, Ingredient};

#[derive(Debug, Clone)]
pub struct Inventory {
    pub ingredients: Vec<(Ingredient, u32)>,
    pub brewed_beers: Vec<Beer>,
}

impl Inventory {
    pub fn new() -> Self {
        Inventory {
            ingredients: Ingredient::ALL.iter().map(|&i| (i, 5)).collect(),
            brewed_beers: Vec::new(),
        }
    }

    pub fn ingredient_count(&self, ingredient: &Ingredient) -> u32 {
        self.ingredients
            .iter()
            .find(|(i, _)| i == ingredient)
            .map(|(_, count)| *count)
            .unwrap_or(0)
    }

    pub fn use_ingredient(&mut self, ingredient: &Ingredient) -> bool {
        if let Some(entry) = self.ingredients.iter_mut().find(|(i, _)| i == ingredient) {
            if entry.1 > 0 {
                entry.1 -= 1;
                return true;
            }
        }
        false
    }

    pub fn add_beer(&mut self, beer: Beer) {
        self.brewed_beers.push(beer);
    }

    pub fn find_beer_for_weirdness(&self, target_weirdness: u8) -> Option<usize> {
        self.brewed_beers
            .iter()
            .enumerate()
            .filter(|(_, beer)| {
                let diff = (beer.weirdness as i16 - target_weirdness as i16).unsigned_abs() as u8;
                diff <= 2
            })
            .max_by_key(|(_, beer)| beer.quality)
            .map(|(idx, _)| idx)
    }

    pub fn remove_beer(&mut self, index: usize) -> Beer {
        self.brewed_beers.remove(index)
    }

    pub fn restock_ingredients(&mut self) {
        for entry in &mut self.ingredients {
            entry.1 += 3;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::brewing::BeerStyle;

    #[test]
    fn test_new_inventory() {
        let inv = Inventory::new();
        assert_eq!(inv.ingredients.len(), 8);
        assert_eq!(inv.ingredient_count(&Ingredient::Malt), 5);
    }

    #[test]
    fn test_use_ingredient() {
        let mut inv = Inventory::new();
        assert!(inv.use_ingredient(&Ingredient::Malt));
        assert_eq!(inv.ingredient_count(&Ingredient::Malt), 4);
    }

    #[test]
    fn test_find_beer_for_weirdness() {
        let mut inv = Inventory::new();
        let beer = Beer::brew(BeerStyle::Bitter, &[Ingredient::Malt, Ingredient::Hops]);
        let weirdness = beer.weirdness;
        inv.add_beer(beer);
        let found = inv.find_beer_for_weirdness(weirdness);
        assert!(found.is_some());
    }
}
