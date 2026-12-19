use crate::win_loss_detection::win_loss_detection;
use crate::dealer::dealer::dealer_start;
use crate::dealer::dealer::dealer_turn;
use crate::hit_or_stay::hit_or_stay;
use crate::deck::create_shuffled_deck;

mod cards;
mod dealer;
mod hit_or_stay;
mod win_loss_detection;
mod deck;

fn main() {

    let mut deck = create_shuffled_deck();

    loop {

        let (visible, hidden) = dealer_start();
        let total = hit_or_stay();

        let dealer_total = if total <= 21 {
            dealer_turn(visible, hidden)
        } else {
            visible + hidden
        };
        win_loss_detection(total as u32, dealer_total);

        break;
    }
}
