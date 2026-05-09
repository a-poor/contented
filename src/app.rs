use crate::cli::{Cli, InitCmd, RootCmd};
use crate::conf::{CONFIG_FILENAME, CONTENT_DIRNAME, Conf, OUTPUT_DIRNAME};
use anyhow::Result;
use serde::Serialize;
use std::fs;
use std::io::Write;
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
        // Format some paths
        let path_conf = self.root.join(CONFIG_FILENAME);
        let path_content = self.root.join(CONTENT_DIRNAME);
        let path_output = self.root.join(OUTPUT_DIRNAME);
        let path_gitignore = self.root.join(".gitignore");

        // Does any of it already exist? (Without force)
        if path_conf.exists() {
            if !cmd.force {
                return Err(anyhow::anyhow!(
                    "Config file already exists. To overwrite, rerun with --force"
                ));
            }

            // Force remove the file
            fs::remove_file(&path_conf)?;
        }
        if path_output.exists() {
            if !cmd.force {
                return Err(anyhow::anyhow!(
                    "Output directory already exists. To overwrite, rerun with --force"
                ));
            }

            // Force remove the folder
            fs::remove_dir_all(&path_output)?;
        }
        if path_content.exists() {
            // TODO: What to do here?
        }

        // Initialize a config file
        let conf = Conf::default();

        // Write the file to string
        let conf_str = serde_yaml::to_string(&conf)?;
        fs::write(&path_conf, conf_str)?;

        // Create the content dir (if it doesn't exist)
        fs::create_dir_all(path_content)?;

        // Skip adding to gitignore?
        if cmd.skip_gitignore {
            return Ok(());
        }

        // Get the gitignore handle
        let f = fs::OpenOptions::new()
            .write(true)
            .append(true)
            .create(true)
            .open(&path_gitignore)?;

        // Add the
        writeln!(&f, ".contentd")?;
        Ok(())
    }

    fn load_conf(&self, path: impl AsRef<Path>) -> Result<Conf> {
        let _path = path.as_ref();
        todo!()
    }
}
