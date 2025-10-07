#[derive(Debug)]
enum UsState {
    Alabama,
    Alaska,
    //snip---
}

impl UsState {
    fn existed_in(&self, year: u16) -> bool {
        match self {
            UsState::Alabama => year >= 1819,
            UsState::Alaska => year >= 1959,
            // --snip--
        }
    }
}

enum Coin {
    Penny,
    Nickel,
    Dime,
    Quarter(UsState),
}

fn describe_state_quarter(coin: Coin) -> Option<String> {
    if let Coin::Quarter(state) = coin {
        if state.existed_in(1900) {
            Some(format!("{state:?} is pretty old, for America."))
        } else {
            Some(format!("{state:?} is relatively new."))
        }
    } else {
        None
    }
}

fn describe_state_quarter_let_else(coin: Coin) -> Option<String> {
    let Coin::Quarter(state) = coin else {
        return None;
    };

    if state.existed_in(1900) {
        Some(format!("{state:?} is pretty old, for America!"))
    } else {
        Some(format!("{state:?} is relatively new."))
    }
}


fn main() {
    let config_max = Some(6u8); // unsigned 8-bit integer, value is 3
    if let Some(max) = config_max {
        // if config_max is variant "Some", do the action in bracket and bind value to max.
        println!("The maximum is configured to be {max}");
    }

    let coin = Coin::Quarter(UsState::Alabama); // if let ... else ...
    let statement = describe_state_quarter(coin);
    println!("{statement:?}");

    let coin = Coin::Quarter(UsState::Alaska);
    let statement = describe_state_quarter_let_else(coin); // let ... else ...
    println!("{statement:?}");
}
