use lear_rust::{DefaultSummary, DefaultSummaryFromSummary, SocialMedia, notify};

fn main() {
    let latest_post = SocialMedia {
        username: String::from("Dhiraj Shrestha"),
        content: String::from("I don't give a shit"),
        reply: String::from("nahh"),
        repost: String::from("none"),
    };

    println!("{}", latest_post.default_summarization1());
    println!("{}", latest_post.default_summarization2());

    notify(&latest_post);
}
