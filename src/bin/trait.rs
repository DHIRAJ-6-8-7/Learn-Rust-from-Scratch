use lear_rust::{NewsArticle, Summary};

fn main() {
    let news_article = NewsArticle {
        author: String::from("Dhiraj Shrestha"),
        location: String::from("suryabinayak"),
        headline: String::from("annnd bannd  tola"),
        content: String::from("hey happy saturday"),
    };
    println!("news article summary: {}", news_article.summarize());
}
