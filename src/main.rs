use std::io;
use scraper::{Html, Selector};
#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let html= get_html().await?;
    let fragment = Html::parse_document(html.as_str());
    let mut input = String::new();
    println!("What do you want from the website: p tags, heading tags, or the title");
    io::stdin().read_line(&mut input);
    let input = input.trim();

    let p = Selector::parse(input).unwrap();
    for element in fragment.select(&p) {
        println!("{}", element.text().collect::<String>());

    }
    Ok(())
}


    async fn get_html() -> Result<String, reqwest::Error> {
        let url:&str = "https://www.polar.com/uk-en/";
        reqwest::get(url)
            .await?
            .text()
            .await
    }