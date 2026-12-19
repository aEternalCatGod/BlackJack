use crate::deck::draw_card;

pub fn deal() -> i32 {
    let drawn_card = draw_card();
    println!("Got: {}", drawn_card);
    drawn_card
}

pub fn dealer() -> u32 {
    let dealer_total = draw_card() + draw_card();
    
    println!("Dealer total: {}", dealer_total);
    dealer_total as u32
}

// Step 1: Deal 2 cards, show 1, hide 1
pub fn dealer_start() -> (u32, u32) {
    let visible_card = draw_card();
    let hidden_card = draw_card();
    println!("Dealer shows: {} (and 1 hidden card)", visible_card);
    (visible_card as u32, hidden_card as u32)
}

// Step 3: Reveal hidden card and draw until 17+
pub fn dealer_turn(visible_card: u32, hidden_card: u32) -> u32 {
    let mut dealer_total = visible_card + hidden_card;
    println!("Dealer reveals hidden card ({}) -> Total: {}", hidden_card, dealer_total);

    while dealer_total < 17 {
        let card: u32 = draw_card() as u32;
        dealer_total += card;
        println!("Dealer draws {} -> Total: {}", card, dealer_total);
    }

    dealer_total
}
