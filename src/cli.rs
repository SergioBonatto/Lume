use clap::{Parser, ValueEnum};

#[derive(Parser, Debug)]
#[command(name = "horos")]
#[command(about = "A minimalist C project scaffolding tool", long_about = None)]
pub struct Args {
    /// Name of the project
    pub name: String,

    /// Project type
    #[arg(short = 't', long = "type", value_enum, default_value_t = ProjectType::Native)]
    pub project_type: ProjectType,

    /// Simulate operations without making changes
    #[arg(long)]
    pub dry_run: bool,

    /// Overwrite existing directory
    #[arg(long)]
    pub force: bool,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectType {
    Native,
    Web,
    Kernel,
}
