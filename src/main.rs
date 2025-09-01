use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "ghm", about = "GitHub Issue Manager")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List issues
    List { repo: String },
    /// Create issue
    Create { repo: String, title: String, body: String },
    /// Close issue
    Close { repo: String, id: u64 },
    /// Run API server
    Serve { port: u16 },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::List { repo } => {
            println!("Would list issues for {}", repo);
        }
        Commands::Create { repo, title, body } => {
            println!("Would create issue '{}' in {} with body '{}'", title, repo, body);
        }
        Commands::Close { repo, id } => {
            println!("Would close issue #{} in {}", id, repo);
        }
        Commands::Serve { port } => {
            println!("Would start API server on port {}", port);
        }
    }

    Ok(())
}
