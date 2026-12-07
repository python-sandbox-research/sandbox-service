use python_sandbox::bootstrap::mock_router;
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let address = std::env::var("API_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let listener = TcpListener::bind(&address).await?;
    println!(
        "Mock execution API listening on http://{}",
        listener.local_addr()?
    );
    axum::serve(listener, mock_router()).await
}
