use native_messaging::host::get_message;
use tokio;
#[tokio::main]
async fn main() {
    let url: String = get_message().await.unwrap();
    println!("{:?}", url);
}