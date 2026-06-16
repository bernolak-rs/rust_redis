use clap::{Args, Parser, Subcommand};
use std::env;
use utoipa::OpenApi;

#[derive(Parser)]
#[command(name = "simple-database")]
#[command(version, about = "CLI for the simple Redis-like database")]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Start the Redis-compatible TCP server.
    Serve(ServeArgs),
    /// Print the generated OpenAPI document as JSON.
    Openapi,
}

#[derive(Args)]
struct ServeArgs {
    /// Address the server should bind to.
    #[arg(
        short,
        long,
        env = "SIMPLE_DATABASE_ADDR",
        default_value = "127.0.0.1:6379"
    )]
    addr: String,
}

#[derive(OpenApi)]
#[openapi(info(
    title = "simple_database",
    version = "0.1.0",
    description = "A small Redis-like database server written in Rust."
))]
struct ApiDoc;

#[tokio::main]
async fn main() -> mini_redis::Result<()> {
    let cli = Cli::parse();

    match cli.command.unwrap_or_default() {
        Command::Serve(args) => simple_database_lib::run(&args.addr).await,
        Command::Openapi => {
            println!("{}", ApiDoc::openapi().to_pretty_json()?);
            Ok(())
        }
    }
}

impl Default for Command {
    fn default() -> Self {
        Command::Serve(ServeArgs {
            addr: default_addr(),
        })
    }
}

fn default_addr() -> String {
    env::var("SIMPLE_DATABASE_ADDR").unwrap_or_else(|_| "127.0.0.1:6379".to_string())
}
