#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    //snip---
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn main() {
    let config_max = Some(3u8);
    if let Some(max) = config_max {
        // if config_max is variant "Some", do the action in bracket and bind value to max.
        println!("The maximum is configured to be {max}");
    }

    let mut count = 0;
    let coin = Coin::Quarter(UsState::Alaska);
    if let Coin::Quarter(state) = coin {
        println!("State quarter from {state:?}!");
    } else {
        // if let, else ...
        count += 1;
    }
}
