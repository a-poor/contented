use std::env;

use anyhow::Result;
use clap::Parser;

use contented::app::App;
use contented::cli::Cli;

fn main() -> Result<()> {
    // Parse the command line arguments
    let cli = Cli::parse();

    //
    let root_dir = match cli.root_dir {
        Some(ref p) => p.clone(),
        None => env::current_dir()?,
    };

    // Create the app (which will run the command)
    let app = App::new(&root_dir);

    // Run it!
    app.run(cli)?;

    Ok(())
}
