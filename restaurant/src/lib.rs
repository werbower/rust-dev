pub mod front_of_house; 

pub mod back_of_hose {
    pub enum Appetizer {
        Soup,
        Salad,
    }
    pub struct Breakfast {
        pub toast: String,
        seasonal_fruit: String,
    }

    impl Breakfast {
        pub fn summer(toast: &str) -> Breakfast {
            Breakfast {
                toast: String::from(toast),
                seasonal_fruit: String::from("peaches"),
            }
        }
    }

    fn fix_incorrect_order() {
        cook_order();
        super::deliver_order();
    }

    fn cook_order() {}
}

pub use crate::front_of_house::hosting;

pub fn deliver_order() {}

mod customer {
    pub fn eat_at_restaurant() {
        let order1 = super::back_of_hose::Appetizer::Soup;
        let order2 = super::back_of_hose::Appetizer::Salad;

        //order
        let mut meal = super::back_of_hose::Breakfast::summer("Rye");
        //change meal toast
        meal.toast = String::from("Wheat");
        println!("I'd like {} toast please", meal.toast);

        super::hosting::add_to_waitlist();
    }
}
