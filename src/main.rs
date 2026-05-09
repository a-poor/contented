use anyhow::Result;
use clap::Parser;

use contented::app::App;
use contented::cli::Cli;

fn main() -> Result<()> {
    // Parse the command line arguments
    let cli = Cli::parse();

    // Create the app (which will run the command)
    //
    // Note: Maybe configured by the CLI, too?
    let app = App::new();

    // Run it!
    app.run(&cli)?;
    Ok(())
}
