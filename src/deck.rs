use rand::seq::SliceRandom;
use std::sync::{Mutex, OnceLock};

struct DeckState {
    cards: Vec<i32>,
    index: usize,
}

static DECK: OnceLock<Mutex<DeckState>> = OnceLock::new();

pub fn create_shuffled_deck() -> Vec<i32> {
    let mut cards = Vec::with_capacity(52);
    for _ in 0..4 {
        cards.push(11);
        for value in 2..=10 {
            cards.push(value);
        }
        cards.push(10); // Jack
        cards.push(10); // Queen
        cards.push(10); // King
    }

    let mut rng = rand::rng();
    cards.shuffle(&mut rng);
    cards
}


pub fn draw_card() -> i32 {
    let mutex = DECK.get_or_init(|| {
        Mutex::new(DeckState {
            cards: create_shuffled_deck(),
            index: 0,
        })
    });

    let mut state = mutex.lock().unwrap();
    let card = state.cards[state.index];


    state.index = (state.index + 1) % state.cards.len();

    card
}
