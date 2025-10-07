mod front_of_house {
    pub mod hosting {
        pub fn add_to_waitlist(cnt: &mut i32) -> i32 {
            *cnt += 1;
            return *cnt;
        }
 
        pub fn seat_at_table() {}
    }
 
    pub mod serving {
        pub fn take_order() {}
 
        pub fn serve_order() {}
 
        pub fn take_payment() {}
    }
}

pub fn eat_at_restaurant(cnt: &mut i32) -> i32{
    //Absolute path
    crate::front_of_house::hosting::add_to_waitlist(cnt);

    //relative path
    return front_of_house::hosting::add_to_waitlist(cnt);

}

