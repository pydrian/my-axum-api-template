mod app;
mod handlers;
mod middlewares;
mod models;
mod routes;
mod docs;

use clap::Parser;
use std::net::SocketAddr;

use app::create_app;


#[derive(Parser, Debug)]
#[command(author, version, about)]
struct Args {
    /// Host to bind the server to
    /// Default is 127.0.0.1
    #[arg(long, default_value = "127.0.0.1")]
    host: String,

    /// Port to bind the server to
    /// Default is 8000
    #[arg(long, default_value = "8000")]
    port: u16,
}

#[tokio::main]
async fn main() {
    let args: Args = Args::parse();
    let app: axum::Router = create_app();
    let addr: SocketAddr = format!("{}:{}", args.host, args.port)
        .parse()
        .expect("Failed to parse socket address");

    println!("Server running at http://{}", addr);

    let listener: tokio::net::TcpListener = tokio::net::TcpListener::bind(&addr)
        .await
        .unwrap();

    axum::serve(listener, app).await.unwrap();
}
