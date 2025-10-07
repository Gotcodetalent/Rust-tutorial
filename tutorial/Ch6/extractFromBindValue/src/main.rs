#[derive(Debug)] // so we can inspect the state in a minute
enum UsState {
    Alabama,
    Alaska,
    // --snip--
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn value_in_cents(coin: Coin) -> u8 {
    match coin {
        Coin::Penny => 1,
        Coin::Nickel => 5,
        Coin::Dime => 10,
        Coin::Quarter(state) => {
            println!("State quarter from {state:?}!"); // when pattern is matched, enum variant is binding to the value of attached data
            25
        }
    }
}

fn main() {
    let coin = Coin::Quarter(UsState::Alaska);
    let val = value_in_cents(coin);
    println!("Coin value is {val}.");
}
