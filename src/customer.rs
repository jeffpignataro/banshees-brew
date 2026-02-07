use rand::Rng;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Personality {
    Normal,
    Rowdy,
    Posh,
    Banshee,
}

impl fmt::Display for Personality {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Personality::Normal => write!(f, "Normal"),
            Personality::Rowdy => write!(f, "Rowdy"),
            Personality::Posh => write!(f, "Posh"),
            Personality::Banshee => write!(f, "BANSHEE"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Customer {
    pub name: String,
    pub personality: Personality,
    pub patience: u8,
    pub preferred_weirdness: u8,
    pub gold: i32,
}

impl Customer {
    pub fn generate_random(rng: &mut impl Rng) -> Customer {
        let names = [
            "Big Dave",
            "Scary Mary",
            "Old Tom",
            "The Banshee",
            "Mad Maggie",
            "Silent Bob",
            "Wee Jimmy",
            "Duchess",
            "Grumpy Greg",
            "Phantom Phil",
            "Soggy Steve",
            "Iron Irene",
        ];

        let name_idx = rng.gen_range(0..names.len());
        let name = names[name_idx].to_string();

        let personality = if name == "The Banshee" {
            Personality::Banshee
        } else if name == "Duchess" {
            Personality::Posh
        } else if name == "Big Dave" || name == "Mad Maggie" || name == "Grumpy Greg" {
            Personality::Rowdy
        } else {
            Personality::Normal
        };

        let patience = match personality {
            Personality::Banshee => rng.gen_range(2..5),
            Personality::Rowdy => rng.gen_range(3..6),
            Personality::Posh => rng.gen_range(5..8),
            Personality::Normal => rng.gen_range(4..8),
        };

        let preferred_weirdness = match personality {
            Personality::Banshee => rng.gen_range(5..10),
            Personality::Posh => rng.gen_range(0..3),
            Personality::Rowdy => rng.gen_range(3..7),
            Personality::Normal => rng.gen_range(1..6),
        };

        let gold = match personality {
            Personality::Banshee => rng.gen_range(20..50),
            Personality::Posh => rng.gen_range(30..60),
            Personality::Rowdy => rng.gen_range(10..25),
            Personality::Normal => rng.gen_range(15..35),
        };

        Customer {
            name,
            personality,
            patience,
            preferred_weirdness,
            gold,
        }
    }

    pub fn reaction_happy(&self, rng: &mut impl Rng) -> (String, i32) {
        match self.personality {
            Personality::Banshee => {
                let messages = [
                    "The Banshee purrs contentedly. Wait... banshees can purr?",
                    "Absolutely GHOULISH flavour, darling! *tips 5 extra gold*",
                    "The Banshee does a little jig. The floorboards weep.",
                ];
                let msg = messages[rng.gen_range(0..messages.len())].to_string();
                let tip = 5;
                (msg, tip)
            }
            Personality::Posh => {
                let messages = [
                    "Duchess nods approvingly. 'Adequate.'",
                    "'I suppose this will do. For a northern establishment.'",
                    "Duchess takes a delicate sip. 'Surprisingly not dreadful.'",
                ];
                (
                    messages[rng.gen_range(0..messages.len())].to_string(),
                    3,
                )
            }
            Personality::Rowdy => {
                let messages = [
                    "THAT'S WHAT I'M TALKIN' ABOUT! *slams table*",
                    "Proper beltin' that, mate! Get us another!",
                    "*aggressive thumbs up* NOW WE'RE COOKIN'!",
                ];
                (
                    messages[rng.gen_range(0..messages.len())].to_string(),
                    2,
                )
            }
            Personality::Normal => {
                let messages = [
                    "Aye, that's a decent pint that.",
                    "Not bad at all! Cheers!",
                    "Now THAT'S what I came here for.",
                ];
                (
                    messages[rng.gen_range(0..messages.len())].to_string(),
                    1,
                )
            }
        }
    }

    pub fn reaction_unhappy(&self, rng: &mut impl Rng) -> String {
        match self.personality {
            Personality::Banshee => {
                let messages = [
                    "AAAEEEEEEEEE! This tastes like sadness!",
                    "The Banshee wails so loud the windows crack!",
                    "SHRIEEEEK! Even the dead wouldn't drink this!",
                ];
                messages[rng.gen_range(0..messages.len())].to_string()
            }
            Personality::Posh => {
                let messages = [
                    "'This is an AFFRONT to brewing.' *leaves in disgust*",
                    "Duchess spits it out onto the bar. 'How DARE you.'",
                    "'I've had bathwater with more character.'",
                ];
                messages[rng.gen_range(0..messages.len())].to_string()
            }
            Personality::Rowdy => {
                let messages = [
                    "OI! This is RUBBISH! *throws glass*",
                    "Me nan could brew better, and she's been dead 40 years!",
                    "I asked for a pint, not a punishment!",
                ];
                messages[rng.gen_range(0..messages.len())].to_string()
            }
            Personality::Normal => {
                let messages = [
                    "This tastes like it was brewed in a wellies boot.",
                    "Nah mate, this ain't it. Not coming back for that.",
                    "I've had worse... actually no, I haven't.",
                ];
                messages[rng.gen_range(0..messages.len())].to_string()
            }
        }
    }

    pub fn reaction_no_beer(&self, rng: &mut impl Rng) -> String {
        match self.personality {
            Personality::Banshee => {
                let messages = [
                    "The Banshee stares into the empty void. It stares back.",
                    "NO BEER?! *the lights flicker ominously*",
                ];
                messages[rng.gen_range(0..messages.len())].to_string()
            }
            _ => {
                let messages = [
                    "You've got NOTHING for me? What kind of pub is this?!",
                    "Empty barrels? On MY night out? Unbelievable.",
                    "I walked three miles in the rain for THIS?!",
                ];
                messages[rng.gen_range(0..messages.len())].to_string()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_customer() {
        let mut rng = rand::thread_rng();
        let customer = Customer::generate_random(&mut rng);
        assert!(!customer.name.is_empty());
        assert!(customer.patience > 0);
        assert!(customer.gold > 0);
    }

    #[test]
    fn test_banshee_is_banshee() {
        let banshee = Customer {
            name: "The Banshee".to_string(),
            personality: Personality::Banshee,
            patience: 3,
            preferred_weirdness: 7,
            gold: 30,
        };
        assert_eq!(banshee.personality, Personality::Banshee);
    }
}
