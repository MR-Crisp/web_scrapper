#[tokio::main]
async fn main() -> Result<(), reqwest::Error> {
    let html= get_html().await?;
    println!("{html}");
    Ok(())
}


    async fn get_html() -> Result<String, reqwest::Error> {
        let url:&str = "https://www.polar.com/uk-en/";
        reqwest::get(url)
            .await?
            .text()
            .await
    }