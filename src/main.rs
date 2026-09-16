use std::{env, io, net::SocketAddr, path::PathBuf};
use tracing::info;
use tracing_subscriber::EnvFilter;
use wordmap::{app, db::Database};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("wordmap=info")),
        )
        .init();

    let database_path = env::var_os("WORDMAP_DB_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("wordmap.sqlite3"));
    let database = Database::new(database_path);
    database.initialize().await?;

    let mut arguments = env::args().skip(1);
    match arguments.next().as_deref() {
        None | Some("serve") => serve(database).await?,
        Some("import-wordnet") => {
            let input = arguments.next().map(PathBuf::from).ok_or_else(|| {
                io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "usage: wordmap import-wordnet <WN-LMF.xml[.gz]>",
                )
            })?;
            let stats = database.import_wordnet(input).await?;
            println!("{}", serde_json::to_string_pretty(&stats)?);
        }
        Some("coverage") => {
            println!(
                "{}",
                serde_json::to_string_pretty(&database.coverage().await?)?
            );
        }
        Some(command) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unknown command {command:?}; use serve, import-wordnet, or coverage"),
            )
            .into());
        }
    }
    Ok(())
}

async fn serve(database: Database) -> Result<(), Box<dyn std::error::Error>> {
    let address: SocketAddr = env::var("WORDMAP_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3000".to_owned())
        .parse()?;
    let web_directory = env::var_os("WORDMAP_WEB_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("web"));
    let listener = tokio::net::TcpListener::bind(address).await?;
    info!(address = %listener.local_addr()?, "WordMap is ready");
    axum::serve(listener, app::router(database, web_directory))
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(%error, "failed to install shutdown signal handler");
    }
}
