use std::net::SocketAddr;
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{bail, Context, Result};
use broadsword_catalog::Catalog;
use broadsword_core::{
    append_branch_name, check_branch_name, context_changes, forget_context_base, init_workspace,
    load_context_base, read_branch_names, remember_context_base, remove_branch_name,
    validate_workspace, Workspace,
};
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
    /// Serve governed MCP tools on stdin/stdout
    Mcp {
        /// Role from project.yaml. Defaults to the agent guardrails.
        #[arg(long, default_value = "agent")]
        role: String,
    },
    /// Run or list SQL pipelines from project.yaml
    Pipeline {
        #[command(subcommand)]
        action: PipelineCommands,
    },
    /// Load a CSV or text file into a branch-local table
    Ingest {
        file: PathBuf,
        #[arg(long)]
        table: String,
        #[arg(long, default_value = "main")]
        branch: String,
    },
    /// Export or import context.yaml as JSON
    Context {
        #[command(subcommand)]
        action: ContextCommands,
    },
    /// Markdown data-PR report for a branch
    PrReport {
        branch: String,
        #[arg(long, default_value = "main")]
        base: String,
    },
    /// Start a Marimo notebook when the marimo binary is installed
    Notebook,
    /// Drop unreferenced snapshots and compact a table to one file
    Maintain {
        #[command(subcommand)]
        action: MaintainCommands,
    },
}

#[derive(Subcommand, Debug)]
enum PipelineCommands {
    List,
    Run { name: String },
    /// Markdown report of pipeline steps
    Report,
}

#[derive(Subcommand, Debug)]
enum ContextCommands {
    Export,
    Import { file: PathBuf },
    /// Write context documents for OpenMetadata, DataHub, and Unity targets
    Sync,
}

#[derive(Subcommand, Debug)]
enum MaintainCommands {
    Expire,
    Compact {
        table: String,
        #[arg(long, default_value = "main")]
        branch: String,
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
            let workspace = open_workspace(&path)?;
            let catalog = Catalog::open(
                workspace.state_dir().join("catalog.db"),
                workspace.root().join("data"),
            )
            .context("failed to open catalog")?;
            match action {
                BranchCommands::Create { name, from } => {
                    check_branch_name(&name)?;
                    let info = catalog.create_branch(&name, &from)?;
                    append_branch_name(workspace.root(), &name)?;
                    remember_context_base(workspace.root(), &name)?;
                    println!("created branch {} (from {})", info.name, from);
                    println!("recorded {} in branches.txt", info.name);
                }
                BranchCommands::List => {
                    let recorded = read_branch_names(workspace.root())?;
                    let catalog_branches = catalog.list_branches()?;
                    for b in &catalog_branches {
                        let mark = if b.is_current { "*" } else { " " };
                        let parent = b.parent.clone().unwrap_or_else(|| "-".into());
                        let shared = if recorded.iter().any(|name| name == &b.name) {
                            " recorded"
                        } else {
                            ""
                        };
                        println!("{mark} {} (parent: {}){shared}", b.name, parent);
                    }
                    for name in &recorded {
                        if !catalog_branches.iter().any(|b| &b.name == name) {
                            println!("  {name} (branches.txt, no local copy)");
                        }
                    }
                    println!("branches.txt: {}", recorded.join(", "));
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
                    remove_branch_name(workspace.root(), &name)?;
                    forget_context_base(workspace.root(), &name)?;
                    println!("deleted branch {name}");
                    println!("removed {name} from branches.txt");
                }
            }
            Ok(())
        }
        Commands::Diff { branch, base } => {
            let workspace = open_workspace(&path)?;
            let catalog = Catalog::open(
                workspace.state_dir().join("catalog.db"),
                workspace.root().join("data"),
            )
            .context("failed to open catalog")?;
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
            match load_context_base(workspace.root(), &branch)? {
                Some(base_yaml) => {
                    let head = workspace.read_context_yaml().unwrap_or_default();
                    let changes = context_changes(&base_yaml, &head)?;
                    println!("context.yaml:");
                    if changes.is_empty() {
                        println!("  no definition changes");
                    }
                    for change in changes {
                        println!("  {} {} {}", change.kind, change.subject, change.name);
                        if !change.detail.is_empty() {
                            println!("    {}", change.detail);
                        }
                    }
                }
                None => println!("context.yaml: no snapshot from branch create"),
            }
            Ok(())
        }
        Commands::Mcp { role } => cmd_mcp(&path, &role),
        Commands::Pipeline { action } => cmd_pipeline(&path, action),
        Commands::Ingest { file, table, branch } => cmd_ingest(&path, &file, &table, &branch),
        Commands::Context { action } => cmd_context(&path, action),
        Commands::PrReport { branch, base } => cmd_pr_report(&path, &branch, &base),
        Commands::Notebook => cmd_notebook(&path),
        Commands::Maintain { action } => cmd_maintain(&path, action),
    }
}

fn cmd_mcp(path: &PathBuf, role: &str) -> Result<()> {
    use std::io::{BufRead, Write};
    let workspace = open_workspace(path)?;
    let catalog = open_catalog(path)?;
    let (project, context, context_yaml) = manifests(&workspace)?;
    let session = broadsword_server::session_for_role(&project, &context, role)
        .map_err(|err| anyhow::anyhow!(err))?;
    let stdin = std::io::stdin();
    let mut stdout = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let request: serde_json::Value = serde_json::from_str(&line)?;
        let response = broadsword_server::handle_mcp(
            &broadsword_server::McpContext {
                catalog: &catalog,
                context_yaml: &context_yaml,
                context: &context,
                project: &project,
                session: &session,
                workspace_root: workspace.root(),
            },
            &request,
        );
        writeln!(stdout, "{response}")?;
        stdout.flush()?;
    }
    Ok(())
}

fn cmd_pipeline(path: &PathBuf, action: PipelineCommands) -> Result<()> {
    let workspace = open_workspace(path)?;
    let catalog = open_catalog(path)?;
    let (project, context, context_yaml) = manifests(&workspace)?;
    match action {
        PipelineCommands::List => {
            for pipeline in &project.pipelines {
                println!(
                    "{} (branch {}, {} steps)",
                    pipeline.name,
                    pipeline.branch,
                    pipeline.steps.len()
                );
            }
            Ok(())
        }
        PipelineCommands::Report => {
            println!("# Data pipeline report");
            println!();
            for pipeline in &project.pipelines {
                println!("## {}", pipeline.name);
                println!("branch: `{}`", pipeline.branch);
                for step in &pipeline.steps {
                    println!("- `{}`: {}", step.name, step.sql.replace('\n', " "));
                }
                println!();
            }
            Ok(())
        }
        PipelineCommands::Run { name } => {
            let session = broadsword_server::session_for_role(&project, &context, "engineer")
                .map_err(|err| anyhow::anyhow!(err))?;
            let response = broadsword_server::handle_mcp(
                &broadsword_server::McpContext {
                    catalog: &catalog,
                    context_yaml: &context_yaml,
                    context: &context,
                    project: &project,
                    session: &session,
                    workspace_root: workspace.root(),
                },
                &serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": 1,
                    "method": "tools/call",
                    "params": { "name": "run_pipeline", "arguments": { "name": name } }
                }),
            );
            if let Some(message) = response.pointer("/error/message").and_then(|v| v.as_str()) {
                anyhow::bail!("{message}");
            }
            println!(
                "{}",
                response
                    .pointer("/result/content/0/text")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
            );
            Ok(())
        }
    }
}

fn cmd_ingest(path: &PathBuf, file: &PathBuf, table: &str, branch: &str) -> Result<()> {
    let catalog = open_catalog(path)?;
    let ident = parse_ident(table)?;
    let response = catalog.ingest_file(branch, &ident, file)?;
    println!(
        "ingested {} into {} on {branch}",
        file.display(),
        ident.fqn()
    );
    if let Some(tables) = &response.committed_tables {
        for table in tables {
            println!("  committed {table}");
        }
    }
    Ok(())
}

fn cmd_context(path: &PathBuf, action: ContextCommands) -> Result<()> {
    let workspace = open_workspace(path)?;
    match action {
        ContextCommands::Export => {
            let (_, context, _) = manifests(&workspace)?;
            println!("{}", serde_json::to_string_pretty(&context)?);
            Ok(())
        }
        ContextCommands::Sync => {
            let (project, context, _) = manifests(&workspace)?;
            if project.catalog_sync.is_empty() {
                println!("{}", broadsword_core::context_sync_document(&context, "file"));
                return Ok(());
            }
            for target in &project.catalog_sync {
                let body = broadsword_core::context_sync_document(&context, &target.kind);
                let file = workspace
                    .state_dir()
                    .join(format!("sync-{}.json", target.kind));
                std::fs::write(&file, serde_json::to_string_pretty(&body)?)?;
                println!("wrote {} sync document to {}", target.kind, file.display());
            }
            Ok(())
        }
        ContextCommands::Import { file } => {
            let raw = std::fs::read_to_string(&file)?;
            let incoming: broadsword_core::ContextManifest = serde_json::from_str(&raw)?;
            let mut current: broadsword_core::ContextManifest =
                serde_yaml::from_str(&workspace.read_context_yaml()?)?;
            current.merge_from(&incoming);
            std::fs::write(
                workspace.context_path(),
                serde_yaml::to_string(&current)?,
            )?;
            println!("imported context from {}", file.display());
            Ok(())
        }
    }
}

fn cmd_pr_report(path: &PathBuf, branch: &str, base: &str) -> Result<()> {
    let catalog = open_catalog(path)?;
    println!("{}", catalog.pr_report(branch, base)?);
    Ok(())
}

fn cmd_notebook(path: &PathBuf) -> Result<()> {
    let workspace = open_workspace(path)?;
    let notebook = workspace.root().join("notebooks").join("overview.py");
    match broadsword_core::run_tool(
        "marimo",
        &["edit", notebook.to_str().unwrap_or("notebooks/overview.py")],
        workspace.root(),
    ) {
        Ok(text) => {
            println!("{text}");
            Ok(())
        }
        Err(err) => {
            println!("marimo is not running ({err}).");
            println!("notebook file: {}", notebook.display());
            println!("install marimo, then run: broadsword notebook");
            Ok(())
        }
    }
}

fn cmd_maintain(path: &PathBuf, action: MaintainCommands) -> Result<()> {
    let catalog = open_catalog(path)?;
    match action {
        MaintainCommands::Expire => {
            let report = catalog.expire_snapshots()?;
            println!(
                "removed {} snapshots and {} files",
                report.snapshots_removed, report.files_removed
            );
            Ok(())
        }
        MaintainCommands::Compact { table, branch } => {
            let ident = parse_ident(&table)?;
            let files = catalog.compact_table(&ident, &branch)?;
            println!("compacted {} on {branch} to {files} file(s)", ident.fqn());
            Ok(())
        }
    }
}

fn manifests(
    workspace: &broadsword_core::Workspace,
) -> Result<(
    broadsword_core::ProjectManifest,
    broadsword_core::ContextManifest,
    String,
)> {
    let report = broadsword_core::validate_workspace(workspace);
    if !report.ok {
        anyhow::bail!("workspace validation failed");
    }
    let context_yaml = workspace.read_context_yaml()?;
    Ok((
        report
            .project
            .ok_or_else(|| anyhow::anyhow!("project.yaml missing"))?,
        report
            .context
            .ok_or_else(|| anyhow::anyhow!("context.yaml missing"))?,
        context_yaml,
    ))
}

fn parse_ident(raw: &str) -> Result<broadsword_catalog::TableIdent> {
    let (namespace, name) = raw
        .split_once('.')
        .ok_or_else(|| anyhow::anyhow!("expected namespace.table, got '{raw}'"))?;
    Ok(broadsword_catalog::TableIdent::new(namespace, name))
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
        catalog.execute_sql(
            "INSERT INTO analytics.example_events VALUES (1, 'ada@example.com'), (2, 'grace@example.com')",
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
