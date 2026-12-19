pub fn win_loss_detection(total: u32, dealer_total: u32) -> bool {
    // 1. Always check player bust FIRST
    if loss(total, dealer_total) {
        return false; // Returns false so main() prints "Game Over - You Lost!"
    }
    if win(total, dealer_total) {
        return true;  // Returns true so main() prints "Game Over - You Won!"
    }
    
    println!("Tie! You: {}, Dealer: {}", total, dealer_total);
    false
    
}

fn loss(total: u32, dealer_total: u32) -> bool {
    // Player bust is checked at the very top
    if total > 21 {
        println!("Bust! House Wins! You: {}, Dealer: {}", total, dealer_total);
        return true;
    }
    if dealer_total == 21 && total != 21 {
        println!("House Wins! You: {}, Dealer: {}", total, dealer_total);
        return true;
    }
    if dealer_total <= 21 && dealer_total > total {
        println!("House Wins! You: {}, Dealer: {}", total, dealer_total);
        return true;
    }
    false
}

fn win(total: u32, dealer_total: u32) -> bool {
    // Only reaches here if total <= 21
    if dealer_total > 21 || total > dealer_total {
        println!("Win! You: {}, Dealer: {}", total, dealer_total);
        return true;
    }
    false
}
