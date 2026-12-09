use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{bail, Context, Result};
use broadsword_catalog::Catalog;
use broadsword_core::{init_workspace, validate_workspace, Workspace};
use clap::{Parser, Subcommand};
use tracing::info;

#[derive(Parser, Debug)]
#[command(name = "broadsword", version, about = "Broadsword — open-source data & AI studio")]
struct Cli {
    /// Workspace root (default: current directory)
    #[arg(long, global = true, default_value = ".")]
    path: PathBuf,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Create a new Broadsword workspace
    Init {
        name: String,
    },
    /// Validate project.yaml and context.yaml
    Validate,
    /// Start the local control plane and Studio
    Up {
        #[arg(long, default_value = "0.0.0.0:8080")]
        bind: SocketAddr,
        #[arg(long)]
        studio_dir: Option<PathBuf>,
    },
    /// Manage catalog data branches
    Branch {
        #[command(subcommand)]
        action: BranchCommands,
    },
    /// Diff a branch against main (or --base)
    Diff {
        /// Branch to compare
        branch: String,
        #[arg(long, default_value = "main")]
        base: String,
    },
}

#[derive(Subcommand, Debug)]
enum BranchCommands {
    Create {
        name: String,
        #[arg(long, default_value = "main")]
        from: String,
    },
    List,
    Switch {
        name: String,
    },
    Merge {
        name: String,
        #[arg(long, default_value = "main")]
        into: String,
    },
    Delete {
        name: String,
    },
}

#[tokio::main]
async fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    match run().await {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("error: {err:#}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();
    let path = cli.path;
    match cli.command {
        Commands::Init { name } => {
            let root = path.join(&name);
            init_workspace(&root, &name)
                .with_context(|| format!("failed to init workspace at {}", root.display()))?;
            let catalog = Catalog::open(root.join(".broadsword/catalog.db"), root.join("data"))
                .context("failed to initialize catalog")?;
            seed_demo(&catalog)?;
            println!("Initialized Broadsword workspace at {}", root.display());
            println!("Next: cd {} && broadsword up", root.display());
            Ok(())
        }
        Commands::Validate => {
            let workspace = open_workspace(&path)?;
            let report = validate_workspace(&workspace);
            if report.ok {
                println!("✓ project.yaml valid");
                println!("✓ context.yaml valid");
                if let Some(project) = &report.project {
                    println!(
                        "workspace: {} (storage: {})",
                        project.name,
                        project.storage_kinds().join(", ")
                    );
                }
                Ok(())
            } else {
                for issue in &report.issues {
                    eprintln!("✗ {}: {}", issue.path, issue.message);
                }
                bail!("validation failed");
            }
        }
        Commands::Up { bind, studio_dir } => {
            let workspace = open_workspace(&path)?;
            let report = validate_workspace(&workspace);
            if !report.ok {
                for issue in &report.issues {
                    eprintln!("✗ {}: {}", issue.path, issue.message);
                }
                bail!("refusing to start: workspace validation failed");
            }
            let studio =
                broadsword_server::resolve_studio_dir(studio_dir.as_deref(), workspace.root());
            info!(
                "starting Broadsword for workspace {}",
                workspace.root().display()
            );
            broadsword_server::serve(workspace, bind, studio).await?;
            Ok(())
        }
        Commands::Branch { action } => {
            let catalog = open_catalog(&path)?;
            match action {
                BranchCommands::Create { name, from } => {
                    let info = catalog.create_branch(&name, &from)?;
                    println!("created branch {} (from {})", info.name, from);
                }
                BranchCommands::List => {
                    for b in catalog.list_branches()? {
                        let mark = if b.is_current { "*" } else { " " };
                        let parent = b.parent.unwrap_or_else(|| "-".into());
                        println!("{mark} {} (parent: {})", b.name, parent);
                    }
                }
                BranchCommands::Switch { name } => {
                    catalog.set_current_branch(&name)?;
                    println!("switched to {name}");
                }
                BranchCommands::Merge { name, into } => {
                    let updated = catalog.merge_branch(&name, &into)?;
                    if updated.is_empty() {
                        println!("merge complete; no tables updated");
                    } else {
                        println!("merged {} into {}:", name, into);
                        for t in updated {
                            println!("  - {t}");
                        }
                    }
                }
                BranchCommands::Delete { name } => {
                    catalog.delete_branch(&name)?;
                    println!("deleted branch {name}");
                }
            }
            Ok(())
        }
        Commands::Diff { branch, base } => {
            let catalog = open_catalog(&path)?;
            let diff = catalog.diff_branch(&branch, &base)?;
            if diff.is_empty() {
                println!("no tables to compare");
            }
            for entry in diff {
                println!(
                    "{}.{}  [{}]  branch={:?} {base}={:?} base={:?}",
                    entry.namespace,
                    entry.table,
                    entry.status,
                    entry.branch_snapshot,
                    entry.main_snapshot,
                    entry.base_snapshot
                );
            }
            Ok(())
        }
    }
}

fn seed_demo(catalog: &Catalog) -> Result<()> {
    if catalog.list_namespaces()?.is_empty() {
        use broadsword_catalog::{ColumnSchema, TableIdent};
        catalog.create_namespace("analytics")?;
        catalog.create_table(
            &TableIdent::new("analytics", "example_events"),
            vec![
                ColumnSchema {
                    name: "event_id".into(),
                    data_type: "BIGINT".into(),
                },
                ColumnSchema {
                    name: "email".into(),
                    data_type: "VARCHAR".into(),
                },
            ],
            Some("main"),
        )?;
    }
    Ok(())
}

fn open_workspace(path: &PathBuf) -> Result<Workspace> {
    Workspace::try_open(path)
        .or_else(|_| Workspace::open(path))
        .with_context(|| format!("failed to open workspace at {}", path.display()))
}

fn open_catalog(path: &PathBuf) -> Result<Catalog> {
    let workspace = open_workspace(path)?;
    Catalog::open(workspace.state_dir().join("catalog.db"), workspace.root().join("data"))
        .context("failed to open catalog")
}
