# The Banshee's Brew

```
        ____
       |    |
       |    |  ~~
       |    | ~  ~
       |    |~~~~~~
       |    |######
       |    |######
       |    |######
       |____|######
       (__________)

   🍺 THE BANSHEE'S BREW 🍺
   A Northern Brewery Simulator
```

> *"Where the beer is weird, the patrons are weirder, and the Banshee tips well if you don't make her scream."*

## What Is This?

**Banshee's Brew** is a terminal-based brewery and pub simulator set in the gloriously unhinged north of Britain. You run a pub. You brew bizarre beers. You serve even more bizarre customers. You try not to go bankrupt.

It's basically Tuesday in Yorkshire, but as a video game.

## Features

- **Brew Weird Beers** - Combine ingredients like Malt, Hops, Bog Water, Ghost Peppers, Heather, Peat, and Mystery Mushrooms to create uniquely named concoctions like "Screaming Badger" and "Haunted Puddle"
- **Manage Your Pub** - Balance your gold reserves and reputation over 30 days of brewing chaos
- **Serve Unhinged Patrons** - From Big Dave to Scary Mary to the Banshee herself, each customer has their own weirdness preference. Match it and they'll pay handsomely. Miss it and... well, the Banshee *will* scream
- **Five Beer Styles** - Bitter, Stout, Pale Ale, Porter, and Barley Wine, each with different base qualities
- **Dynamic Reputation System** - Happy customers boost your rep, unhappy ones tank it. The Banshee is... particularly vocal about her displeasure
- **Colourful Terminal UI** - Built with ratatui for a proper retro pub management experience

## Building & Running

### Prerequisites

- Rust 1.93+ (edition 2024)

### Build

```bash
cargo build --release
```

### Run

```bash
cargo run
```

### Test

```bash
cargo test
```

## Controls

| Key | Action |
|---|---|
| `q` | Quit (but why would you?) |
| `Up` / `k` | Navigate up |
| `Down` / `j` | Navigate down |
| `Enter` | Select / Confirm |
| `b` | Brew beer (when you have 2+ ingredients selected) |
| `o` | Open the pub (when you've brewed at least one beer) |
| `Space` | Serve the next customer |

## Game Mechanics

### The Daily Grind

Each day follows a simple loop:

1. **Brew** - Pick a beer style and 2-3 ingredients. Each ingredient affects the beer's quality and weirdness score. Weird ingredients cost more but appeal to... certain clientele.
2. **Open the Pub** - 3-6 random customers roll in each night. Each wants beer matching their weirdness preference (within +/- 2 of their target). Serve them right and earn gold + reputation.
3. **End of Day** - See your daily takings, reputation changes, and ingredients restock overnight.
4. **Repeat** - For 30 days, or until you're bankrupt. Whichever comes first.

### Ingredients

| Ingredient | Cost | Weirdness | Quality |
|---|---|---|---|
| Malt | 3g | - | +2 |
| Hops | 4g | - | +2 |
| Yeast | 2g | - | +1 |
| Bog Water | 1g | +3 | -1 |
| Ghost Pepper | 6g | +5 | -2 |
| Heather | 3g | +2 | +1 |
| Peat | 2g | +3 | - |
| Mystery Mushroom | 8g | +7 | +3 |

### The Banshee

She's the star patron. She likes her beer *weird* (weirdness 5-9). Get it right and she'll purr (yes, apparently banshees can purr), tip 5 extra gold, and maybe do a little jig. Get it wrong and she'll scream so loud the windows crack, your other patrons will cover their ears, and your reputation takes a proper beating.

Worth the risk though. Always worth the risk.

### Scoring

Your final score after 30 days is: `Gold + (Reputation x 10)`

| Score | Rating |
|---|---|
| 500+ | LEGENDARY BREWMASTER! |
| 300-499 | Master Brewer - The Banshee is proud! |
| 150-299 | Decent Publican - Not bad, pet! |
| 50-149 | Struggling Barkeep - Could be worse... |
| < 50 | Absolute Disaster - The Banshee weeps. |

## Project Structure

```
src/
  main.rs       - Entry point, terminal setup, game loop
  game.rs       - Game state machine and core logic
  brewing.rs    - Beer styles, ingredients, brewing mechanics
  customer.rs   - Patron types, personalities, reactions
  events.rs     - Random daily events (barrel leaks, bar fights, etc.)
  inventory.rs  - Stock and resource management
  ui.rs         - Terminal UI rendering (ratatui)
  lib.rs        - Library exports for testing
tests/
  integration_tests.rs - Comprehensive test suite
```

## Architecture

The game follows a **state machine pattern** that cycles through five distinct states:

1. **MainMenu** - The starting point where players choose to start a new game or quit
2. **Brewing** - Select a beer style, then pick 2-3 ingredients to brew
3. **PubOpen** - Serve customers their preferred beers and earn gold and reputation
4. **EndOfDay** - Review your daily takings and reputation changes
5. **GameOver** - Triggered by bankruptcy (gold ≤ 0) or reaching day 31

Each day follows the loop: Brewing → PubOpen → EndOfDay → Advance Day, then either back to Brewing or to GameOver. The state machine ensures clear, predictable flow and makes the game easy to reason about (and test!)

## Tips and Strategy

- **The Banshee Always Tips 5g** - When the Banshee is happy (beer weirdness 5-9), she tips an extra 5 gold. That's the best tip in the game. Worth chasing.
- **Mystery Mushroom is Expensive but Worth It** - At 8g per ingredient, Mystery Mushroom is pricey. But it boosts both weirdness (+7) AND quality (+3), making beers that sell for more and match weird customers. It's an investment in higher-tier beer.
- **Match Customer Preferences Within ±2** - Customers are forgiving if your beer's weirdness is within 2 points of their preference. Go more than 2 points off and they'll be unhappy (or angry if it's the Banshee).
- **Reputation is a Long Game** - Each happy customer gives +2 reputation, but unhappy ones (especially the Banshee's screams) hurt badly. Build reputation steadily in the early days so you can afford to take risks later.

## Credits

Built with:
- **Rust** - Because if it compiles, it probably works (and it definitely compiles)
- **ratatui** - For making terminals beautiful again
- **crossterm** - For cross-platform terminal wrangling
- **rand** - For ensuring no two nights at the pub are the same

Orchestrated by some very enthusiastic AI agents who have never actually been to a pub in the north of England but have *strong opinions* about Bog Water as a brewing ingredient.

---

*"In the north, we don't just brew beer. We brew character."*
*- Nobody, ever, but it sounds like something Big Dave would say*
