use rand::seq::SliceRandom;
use rand::thread_rng;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shape {
    Circle,
    Triangle,
    Square,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CardColor {
    Red,
    Green,
    Blue,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shading {
    Outline,
    Striped,
    Filled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    pub shape: Shape,
    pub color: CardColor,
    pub number: u8,
    pub shading: Shading,
}

impl Card {
    fn all() -> Vec<Self> {
        let shapes = [Shape::Circle, Shape::Triangle, Shape::Square];
        let colors = [CardColor::Red, CardColor::Green, CardColor::Blue];
        let shadings = [Shading::Outline, Shading::Striped, Shading::Filled];
        let mut cards = Vec::with_capacity(81);
        for shape in shapes {
            for color in colors {
                for number in 1..=3 {
                    for shading in shadings {
                        cards.push(Self {
                            shape,
                            color,
                            number,
                            shading,
                        });
                    }
                }
            }
        }
        cards
    }
}

#[derive(Debug)]
pub struct Game {
    pub score: i32,
    deck: Vec<Card>,
    pub deck_exhausted: bool,
}

impl Default for Game {
    fn default() -> Self {
        let mut game = Self {
            score: 0,
            deck: Vec::new(),
            deck_exhausted: false,
        };
        game.reset();
        game
    }
}

fn all_same_or_different<T: PartialEq>(a: T, b: T, c: T) -> bool {
    (a == b && b == c) || (a != b && a != c && b != c)
}

impl Game {
    pub fn reset(&mut self) -> Vec<Card> {
        self.score = 0;
        self.deck = Card::all();
        self.deck.shuffle(&mut thread_rng());
        self.deck_exhausted = false;
        self.draw(12)
    }

    pub fn draw(&mut self, count: usize) -> Vec<Card> {
        let amount = count.min(self.deck.len());
        let cards: Vec<_> = self.deck.drain(..amount).collect();
        self.deck_exhausted = self.deck.is_empty();
        cards
    }

    pub fn cards_remaining(&self) -> usize {
        self.deck.len()
    }

    pub fn is_set(cards: [Card; 3]) -> bool {
        all_same_or_different(cards[0].shape, cards[1].shape, cards[2].shape)
            && all_same_or_different(cards[0].color, cards[1].color, cards[2].color)
            && all_same_or_different(cards[0].number, cards[1].number, cards[2].number)
            && all_same_or_different(cards[0].shading, cards[1].shading, cards[2].shading)
    }

    pub fn find_hint(cards: &[Card]) -> Option<[usize; 3]> {
        for i in 0..cards.len() {
            for j in i + 1..cards.len() {
                for k in j + 1..cards.len() {
                    if Self::is_set([cards[i], cards[j], cards[k]]) {
                        return Some([i, j, k]);
                    }
                }
            }
        }
        None
    }

    pub fn check_selection(&mut self, cards: [Card; 3]) -> bool {
        let valid = Self::is_set(cards);
        if valid {
            self.score += 1;
        } else {
            self.score -= 1;
        }
        valid
    }
}
