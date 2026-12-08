//! A project-local installer. Never replaces an existing installation with different content.
use anyhow::{Context, Result, ensure};
use clap::ValueEnum;
use std::{
    fs,
    path::{Path, PathBuf},
};
#[derive(Clone, Copy, ValueEnum)]
pub enum Agent {
    Codex,
    Dsh,
    Antigravity,
    ClaudeCode,
    Generic,
}
impl Agent {
    fn root(self) -> &'static str {
        match self {
            Self::Codex | Self::Antigravity | Self::Generic => ".agents",
            Self::Dsh => ".dsh",
            Self::ClaudeCode => ".claude",
        }
    }
}
const DOCS: &[(&str, &str)] = &[
    ("SKILL.md", include_str!("../skills/dotwake/SKILL.md")),
    (
        "references/recipe.md",
        include_str!("../skills/dotwake/references/recipe.md"),
    ),
    (
        "references/recipe.en.md",
        include_str!("../skills/dotwake/references/recipe.en.md"),
    ),
    (
        "agents/openai.yaml",
        include_str!("../skills/dotwake/agents/openai.yaml"),
    ),
    ("THIRD-PARTY.txt", include_str!("../docs/THIRD-PARTY.txt")),
];
pub fn install(agent: Agent, project: &Path) -> Result<()> {
    ensure!(project.is_dir(), "project directory does not exist");
    let parent = project.canonicalize()?.join(agent.root()).join("skills");
    fs::create_dir_all(&parent)?;
    let dest = parent.join("dotwake");
    let exe = std::env::current_exe()?;
    let bin = Path::new("bin").join(if cfg!(windows) {
        "dotwake.exe"
    } else {
        "dotwake"
    });
    if dest.exists() {
        let same = dest.join(&bin).is_file()
            && fs::read(dest.join(&bin))? == fs::read(&exe)?
            && DOCS
                .iter()
                .all(|(n, s)| fs::read(dest.join(n)).is_ok_and(|v| v == s.as_bytes()));
        ensure!(
            same,
            "{} exists and differs; move that folder aside before updating",
            dest.display()
        );
        println!("{}", dest.display());
        return Ok(());
    }
    let tmp: PathBuf = parent.join(format!(".dotwake-install-{}", std::process::id()));
    fs::create_dir(&tmp)?;
    let result = (|| -> Result<()> {
        for (n, s) in DOCS {
            let f = tmp.join(n);
            fs::create_dir_all(f.parent().unwrap())?;
            fs::write(f, s)?
        }
        fs::create_dir(tmp.join("bin"))?;
        fs::copy(exe, tmp.join(&bin)).context("copy native renderer")?;
        fs::rename(&tmp, &dest)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&tmp);
    }
    result?;
    println!("{}", dest.display());
    Ok(())
}
