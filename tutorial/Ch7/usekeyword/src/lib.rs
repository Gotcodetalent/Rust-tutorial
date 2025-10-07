mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist() {}
    }
}


mod customer {
    use crate::front_of_house::hosting; // if use super, skip this line
    pub fn eat_at_restaurant() {
        hosting::add_to_waitlist();
    }
}