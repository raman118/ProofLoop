use clap::{Parser, Subcommand};
#[derive(Parser)]
#[command(
    version,
    about = "Persistent project skills and executable engineering proof"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Action,
}
#[derive(Subcommand)]
pub enum Action {
    /// Install repository-local skills, instructions and state.
    Init {
        #[arg(long, value_delimiter = ',')]
        agent: Vec<String>,
        #[arg(long)]
        noninteractive: bool,
    },
    /// Inspect manifest-based language and tool suggestions.
    Detect,
    /// Inspect reusable resources, commands and verification status.
    Toolbox,
    /// Validate configuration and integrations without executing checks.
    Doctor,
    /// Show current tasks, failures and next ready task.
    Status,
    /// Browse installed playbooks or find candidates.
    Skills {
        #[command(subcommand)]
        action: SkillAction,
    },
    /// Register work and enforce evidence-backed transitions.
    Task {
        #[command(subcommand)]
        action: TaskAction,
    },
    /// Inspect or execute configured proof checks.
    Verify {
        #[arg(long)]
        task: Option<String>,
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        approve: Option<String>,
        #[arg(long)]
        json: bool,
    },
    /// Review evidence-backed procedural improvements.
    Learn {
        #[command(subcommand)]
        action: LearnAction,
    },
    /// Emit compact continuation context.
    Resume,
    /// Print the complete local evidence report as JSON.
    Report,
    /// Remove unchanged managed integrations while preserving knowledge.
    Uninstall {
        #[arg(long)]
        dry_run: bool,
        #[arg(long)]
        yes: bool,
    },
}
#[derive(Subcommand)]
pub enum SkillAction {
    List,
    Show { name: String },
    Suggest { description: String },
}
#[derive(Subcommand)]
pub enum TaskAction {
    /// Add a task. Each --criterion describes behavior for human review.
    Add {
        id: String,
        title: String,
        #[arg(long, default_value = "")]
        description: String,
        #[arg(long, default_value_t = 10)]
        priority: u32,
        #[arg(long, required = true)]
        criterion: Vec<String>,
        #[arg(long)]
        depends: Vec<String>,
        #[arg(long)]
        check: Vec<String>,
        #[arg(long)]
        skill: Vec<String>,
    },
    List,
    Show {
        id: String,
    },
    Start {
        id: String,
    },
    Complete {
        id: String,
    },
}
#[derive(Subcommand)]
pub enum LearnAction {
    /// Propose an additive procedure from a recorded failing check.
    Propose {
        id: String,
        #[arg(long)]
        failure: String,
        #[arg(long)]
        reproduction: String,
        #[arg(long)]
        cause: String,
        #[arg(long)]
        skill: String,
        #[arg(long, default_value = "")]
        procedure: String,
        #[arg(long)]
        improvement: String,
        #[arg(long)]
        run: usize,
        #[arg(long)]
        check: String,
        #[arg(long)]
        regression: String,
    },
    List,
    Approve {
        id: String,
    },
}
