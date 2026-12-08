mod install;
mod preview;
mod raster;
mod scene;
use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use std::path::PathBuf;
#[derive(Parser)]
#[command(
    version,
    about = "Offline halftone printmaking from a photo and a composition recipe"
)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}
#[derive(Subcommand)]
enum Command {
    /// Install the complete skill in an agent’s project-local discovery directory.
    Install {
        #[arg(long, value_enum)]
        agent: install::Agent,
        #[arg(long, default_value = ".")]
        project: PathBuf,
    },
    /// Create a value study, print, and (by default) an offline interactive page.
    Render {
        photo: PathBuf,
        recipe: PathBuf,
        output: PathBuf,
        #[arg(long, value_enum, default_value = "interactive")]
        mode: Mode,
    },
    /// Export a looping demonstration of the interactive scene as a GIF.
    Preview {
        page: PathBuf,
        gif: PathBuf,
        #[arg(long,default_value_t=400,value_parser=clap::value_parser!(u16).range(160..=900))]
        width: u16,
        #[arg(long,default_value_t=15,value_parser=clap::value_parser!(u8).range(5..=30))]
        fps: u8,
    },
}
#[derive(Clone, ValueEnum)]
enum Mode {
    Static,
    Interactive,
}
fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Install { agent, project } => install::install(agent, &project),
        Command::Render {
            photo,
            recipe,
            output,
            mode,
        } => scene::render(&photo, &recipe, &output, matches!(mode, Mode::Interactive)),
        Command::Preview {
            page,
            gif,
            width,
            fps,
        } => preview::export(&page, &gif, width, fps),
    }
}
