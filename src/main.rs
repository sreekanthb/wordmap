use std::{collections::VecDeque, env, io, net::SocketAddr, path::PathBuf, process::Command};
use tracing::info;
use tracing_subscriber::EnvFilter;
use wordmap::{
    app,
    db::{
        Database,
        mapping::{DEFAULT_ALGORITHM_VERSION, StartRunOptions},
    },
};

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
        Some("map") => map_command(database, arguments.collect()).await?,
        Some(command) => {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                format!("unknown command {command:?}; use serve, import-wordnet, coverage, or map"),
            )
            .into());
        }
    }
    Ok(())
}

async fn map_command(
    database: Database,
    arguments: Vec<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut arguments = VecDeque::from(arguments);
    match arguments.pop_front().as_deref() {
        Some("start") => {
            let source_path = option_path(&mut arguments, "--source")?
                .unwrap_or_else(|| PathBuf::from("data/english-wordnet-2025.xml.gz"));
            if option_string(&mut arguments, "--model")?.is_some() {
                return Err(invalid_input(
                    "map start uses the selected Codex runtime model; do not pass --model",
                )
                .into());
            }
            let model = "codex-runtime-selected".to_owned();
            let prompt_version = option_string(&mut arguments, "--prompt-version")?
                .unwrap_or_else(|| "wordmap-batched-v2".to_owned());
            let algorithm_version = option_string(&mut arguments, "--algorithm-version")?
                .unwrap_or_else(|| DEFAULT_ALGORITHM_VERSION.to_owned());
            let work_root = option_path(&mut arguments, "--work-dir")?
                .unwrap_or_else(|| PathBuf::from(".wordmap-work"));
            reject_extra_arguments(&arguments)?;
            let manifest = database
                .start_mapping_run(StartRunOptions {
                    source_path,
                    model,
                    prompt_version,
                    algorithm_version,
                    code_revision: git_revision(),
                    work_root,
                })
                .await?;
            print_json(&manifest)?;
        }
        Some("profile") => {
            let run_id = required_run_id(&mut arguments)?;
            reject_extra_arguments(&arguments)?;
            print_json(&database.profile_mapping_run(run_id).await?)?;
        }
        Some("export") => {
            let run_id = required_run_id(&mut arguments)?;
            let stage = arguments
                .pop_front()
                .ok_or_else(|| invalid_input("map export requires a stage"))?;
            let partition = option_string(&mut arguments, "--partition")?;
            reject_extra_arguments(&arguments)?;
            print_json(
                &database
                    .export_mapping_jobs(run_id, stage, partition)
                    .await?,
            )?;
        }
        Some("import") => {
            let run_id = required_run_id(&mut arguments)?;
            let stage = arguments
                .pop_front()
                .ok_or_else(|| invalid_input("map import requires a stage"))?;
            let input = option_path(&mut arguments, "--input")?;
            let partition = option_string(&mut arguments, "--partition")?;
            reject_extra_arguments(&arguments)?;
            print_json(
                &database
                    .import_mapping_outputs(run_id, stage, input, partition)
                    .await?,
            )?;
        }
        Some("worker") => {
            let run_id = required_run_id(&mut arguments)?;
            let stage = arguments
                .pop_front()
                .ok_or_else(|| invalid_input("map worker requires a stage"))?;
            let command = option_path(&mut arguments, "--command")?
                .ok_or_else(|| invalid_input("map worker requires --command <executable>"))?;
            let partition = option_string(&mut arguments, "--partition")?;
            let limit = option_string(&mut arguments, "--limit")?
                .map(|value| {
                    value
                        .parse::<usize>()
                        .map_err(|_| invalid_input("--limit must be a positive integer"))
                })
                .transpose()?
                .unwrap_or(100);
            let concurrency = option_string(&mut arguments, "--concurrency")?
                .map(|value| {
                    value
                        .parse::<usize>()
                        .map_err(|_| invalid_input("--concurrency must be a positive integer"))
                })
                .transpose()?
                .unwrap_or(1);
            let batch_size = option_string(&mut arguments, "--batch-size")?
                .map(|value| {
                    value
                        .parse::<usize>()
                        .map_err(|_| invalid_input("--batch-size must be a positive integer"))
                })
                .transpose()?
                .unwrap_or(1);
            reject_extra_arguments(&arguments)?;
            print_json(
                &database
                    .run_mapping_worker(
                        run_id,
                        stage,
                        command,
                        partition,
                        limit,
                        concurrency,
                        batch_size,
                    )
                    .await?,
            )?;
        }
        Some("review-direction") => {
            let run_id = required_run_id(&mut arguments)?;
            let category_slug = arguments
                .pop_front()
                .ok_or_else(|| invalid_input("map review-direction requires a category slug"))?;
            let direction_slug = arguments
                .pop_front()
                .ok_or_else(|| invalid_input("map review-direction requires a direction slug"))?;
            let decision = arguments
                .pop_front()
                .ok_or_else(|| invalid_input("map review-direction requires approve or reject"))?;
            reject_extra_arguments(&arguments)?;
            print_json(
                &database
                    .review_direction_proposal(run_id, category_slug, direction_slug, decision)
                    .await?,
            )?;
        }
        Some("hold") => {
            let run_id = required_run_id(&mut arguments)?;
            let kept_partition = option_string(&mut arguments, "--except-partition")?
                .ok_or_else(|| invalid_input("map hold requires --except-partition <partition>"))?;
            reject_extra_arguments(&arguments)?;
            print_json(
                &database
                    .hold_unprocessed_mapping_candidates(run_id, kept_partition)
                    .await?,
            )?;
        }
        Some("validate") => {
            let run_id = required_run_id(&mut arguments)?;
            reject_extra_arguments(&arguments)?;
            print_json(&database.validate_mapping_run(run_id).await?)?;
        }
        Some("report") => {
            let run_id = required_run_id(&mut arguments)?;
            reject_extra_arguments(&arguments)?;
            print_json(&database.mapping_report(run_id).await?)?;
        }
        Some("activate") => {
            let run_id = required_run_id(&mut arguments)?;
            reject_extra_arguments(&arguments)?;
            print_json(&database.activate_mapping_run(run_id).await?)?;
        }
        Some("rollback") => {
            reject_extra_arguments(&arguments)?;
            print_json(&database.rollback_mapping_run().await?)?;
        }
        Some(command) => {
            return Err(invalid_input(format!(
                "unknown map command {command:?}; use start, profile, export, worker, import, review-direction, hold, validate, report, activate, or rollback"
            ))
            .into());
        }
        None => {
            return Err(invalid_input(
                "usage: wordmap map <start|profile|export|worker|import|review-direction|hold|validate|report|activate|rollback>",
            )
            .into());
        }
    }
    Ok(())
}

fn option_string(
    arguments: &mut VecDeque<String>,
    name: &str,
) -> Result<Option<String>, io::Error> {
    let Some(index) = arguments.iter().position(|argument| argument == name) else {
        return Ok(None);
    };
    arguments.remove(index);
    arguments
        .remove(index)
        .map(Some)
        .ok_or_else(|| invalid_input(format!("{name} requires a value")))
}

fn option_path(arguments: &mut VecDeque<String>, name: &str) -> Result<Option<PathBuf>, io::Error> {
    Ok(option_string(arguments, name)?.map(PathBuf::from))
}

fn required_run_id(arguments: &mut VecDeque<String>) -> Result<i64, io::Error> {
    arguments
        .pop_front()
        .ok_or_else(|| invalid_input("mapping command requires a run ID"))?
        .parse()
        .map_err(|_| invalid_input("mapping run ID must be an integer"))
}

fn reject_extra_arguments(arguments: &VecDeque<String>) -> Result<(), io::Error> {
    if arguments.is_empty() {
        Ok(())
    } else {
        Err(invalid_input(format!(
            "unexpected arguments: {}",
            arguments.iter().cloned().collect::<Vec<_>>().join(" ")
        )))
    }
}

fn invalid_input(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn git_revision() -> Option<String> {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn print_json(value: &impl serde::Serialize) -> Result<(), serde_json::Error> {
    println!("{}", serde_json::to_string_pretty(value)?);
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
