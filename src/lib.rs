#![allow(unused)]

use std::fmt::Result;
use std::fs::File;

use std::io::{Result as IoResult, Write};

use std::collections::*;
use std::io::{self, Read};
use std::iter::Sum; //  * this this glob operator any item inside the module define public is all imported

// Returns std::fmt::Result
fn function1() -> Result {
    // fmt::Result is an alias for:
    // std::result::Result<(), std::fmt::Error>

    Ok(())
}

// Returns std::io::Result
fn function2() -> IoResult<()> {
    // Create a file.
    let mut file = File::create("example.txt")?;

    // Write content into the file.
    file.write_all(b"Hello from Rust!")?;

    Ok(())
}

fn main() {
    match function1() {
        Ok(()) => println!("Function 1 completed successfully"),
        Err(error) => println!("Formatting error: {error}"),
    }

    match function2() {
        Ok(()) => println!("Function 2 completed successfully"),
        Err(error) => println!("I/O error: {error}"),
    }
}

mod front_of_house;
pub use crate::front_of_house::hosting; //Bring this item into my current scope, and make it public so that anyone using my library can access it right from here.

#[test]
pub fn eat_at_restaurant() {
    // Order a breakfast in the summer with Rye toast.
    let mut meal = front_of_house::Breakfast::choose_bread("Rye");
    // Change our mind about what bread we'd like.
    meal.toast = String::from("Wheat");
    println!("I'd like {} toast please", meal.toast);

    // The next line won't compile if we uncomment i t; we're not allowed
    // to see or modify the seasonal fruit that comes with the meal.
    // meal.seasonal_fruit = String::from("blueberries");

    // absolute path
    hosting::add_to_waitlist();

    // relative path
    front_of_house::hosting::seat_at_table();

    let order1 = front_of_house::Appetizer::Soup;
    let order2 = front_of_house::Appetizer::Salad;
}

fn deliver_order() {}

mod back_of_house {
    fn fix_incorrect_order() {
        cook_order();
        super::deliver_order();
    }

    fn cook_order() {}
}

// trait

pub trait Summary {
    fn summarize(&self) -> String;
}

pub struct NewsArticle {
    pub headline: String,
    pub location: String,
    pub author: String,
    pub content: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}, by {} ({})", self.headline, self.author, self.location)
    }
}

pub struct SocialMedia {
    pub username: String,
    pub content: String,
    pub reply: String,
    pub repost: String,
}

impl Summary for SocialMedia {
    fn summarize(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

pub trait DefaultSummary {
    fn default_summarization1(&self) -> String {
        String::from("this is default summary")
    }
}

impl DefaultSummary for SocialMedia {}

pub trait DefaultSummaryFromSummary {
    fn default_summarization2(&self) -> String {
        format!("this is default summary: {}", self.summarize2())
    }

    fn summarize2(&self) -> String;
}

impl DefaultSummaryFromSummary for SocialMedia {
    fn summarize2(&self) -> String {
        format!("{}: {}", self.username, self.content)
    }
}

pub fn notify(item: &impl Summary) {
    println!("Breaking news! {}", item.summarize());
}
//impl Trait can allow different types for different parameters, whereas using the same generic type T can force parameters to have the same concrete type.
pub fn notify1<T: Summary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

// A trait bound is a restriction placed on a generic type that specifies which trait the type must implement.
pub fn notify_same<T: Summary>(item1: &T, item2: &T) {
    println!(
        "Breaking news! {}\n Breaking post! {}",
        item1.summarize(),
        item2.summarize()
    );
}

fn notify_different(item1: &impl Summary, item2: &impl Summary) {
    println!("{}", item1.summarize());
    println!("{}", item2.summarize());
}

fn multiple_trait_bound(item: &(impl Summary + DefaultSummary)) {
    println!("Breaking news! {}", item.summarize());
}

fn multiple_trait_generic_trait_bound<T: Summary + DefaultSummary>(item: &T) {
    println!("Breaking news! {}", item.summarize());
}

fn clearer_trait_bound<T, U, V>(x: &T, y: &U, z: &V) -> String
where
    T: Summary + DefaultSummary,
    U: Summary,
    V: Summary + DefaultSummary + DefaultSummaryFromSummary,
{
    format!(
        "Breaking news!{}, {}, {}",
        x.summarize(),
        y.summarize(),
        z.summarize2()
    )
}

fn returning_using_impl(item: &(impl Summary + DefaultSummaryFromSummary)) -> impl Summary {
    SocialMedia {
        username: String::from("Dhiraj Shrestha"),
        content: String::from("I don't give a shit"),
        reply: String::from("nahh"),
        repost: String::from("none"),
    }
}

use std::fmt::Display;

struct Pair<T> {
    x: T,
    y: T,
}

impl<T> Pair<T> {
    fn new(x: T, y: T) -> Self {
        Self { x, y }
    }
}

impl<T: Display + PartialOrd> Pair<T> {
    fn cmp_display(&self) {
        if self.x >= self.y {
            println!("The largest member is x = {}", self.x);
        } else {
            println!("The largest member is y = {}", self.y);
        }
    }
}
