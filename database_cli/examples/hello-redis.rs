use mini_redis::{Result, client};
use std::env;

#[tokio::main]
async fn main() -> Result<()> {
    let addr = env::var("SIMPLE_DATABASE_ADDR").unwrap_or_else(|_| "127.0.0.1:6379".to_string());

    // Open a connection to the mini-redis address.
    let mut client = client::connect(addr).await?;

    // Set the key "hello" with value "world"
    client.set("hello", "world".into()).await?;

    // Get key "hello"
    let result = client.get("hello").await?;

    println!("got value from the server; result={:?}", result);

    Ok(())
}
