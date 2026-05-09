use crate::cli::{Cli, InitCmd, RootCmd};
use crate::conf::{CONFIG_FILENAME, CONTENT_DIRNAME, Conf, OUTPUT_DIRNAME};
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
    pub fn run(&self, cli: Cli) -> Result<()> {
        match cli.cmd {
            RootCmd::Init(cmd) => self.run_init(&cmd),
            RootCmd::Check(_) => todo!(),
            RootCmd::Compile(_) => todo!(),
        }
    }

    fn run_init(&self, cmd: &InitCmd) -> Result<()> {
        // Initialize a config file
        let conf = Conf::default();

        // Format some paths
        let path_conf = self.root.join(CONFIG_FILENAME);
        let path_content = self.root.join(CONTENT_DIRNAME);
        let path_output = self.root.join(OUTPUT_DIRNAME);
        let _gitignore = self.root.join(".gitignore");

        // Does any of it already exist? (Without force)
        if path_conf.exists() {
            if !cmd.force {
                return Err(anyhow::anyhow!("Config file already exists"));
            }
        }
        if path_content.exists() {
            if !cmd.force {
                return Err(anyhow::anyhow!("Content directory already exists"));
            }
        }
        if path_output.exists() {
            if !cmd.force {
                return Err(anyhow::anyhow!("Config file already exists"));
            }
        }

        //

        Ok(())
    }

    fn load_conf(&self, path: impl AsRef<Path>) -> Result<Conf> {
        let _path = path.as_ref();
        todo!()
    }
}
