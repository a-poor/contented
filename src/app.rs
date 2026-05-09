use crate::cli::{Cli, RootCmd};
use crate::conf::Conf;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub struct App {
    pub root: PathBuf,
}

impl App {
    pub fn new(root: impl AsRef<Path>) -> Self {
        let root = root.as_ref().into();
        Self { root }
    }

    /// Run the CLI command
    pub fn run(&self, cli: &Cli) -> Result<()> {
        match cli.cmd {
            RootCmd::Init(_) => self.run_init(),
            RootCmd::Check(_) => todo!(),
            RootCmd::Compile(_) => todo!(),
        }
    }

    fn run_init(&self) -> Result<()> {
        Ok(())
    }

    fn load_conf(&self, path: impl AsRef<Path>) -> Result<Conf> {
        let _path = path.as_ref();
        todo!()
    }
}
