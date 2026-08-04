use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "keychron-k10-pro-ctl")]
#[command(about = "Native Linux CLI tool for Keychron K10 Pro", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print device info and firmware version
    Info,
    /// Keymap operations
    Keymap {
        #[command(subcommand)]
        action: KeymapAction,
    },
    /// Macro operations
    Macro {
        #[command(subcommand)]
        action: MacroAction,
    },
    /// LED operations
    Led {
        #[command(subcommand)]
        action: LedAction,
    },
}

#[derive(Subcommand)]
enum KeymapAction {
    /// Download current keymap to JSON file
    Get { output: Option<String> },
    /// Upload keymap from JSON file to keyboard
    Set { input: String },
    /// Reset keymap to firmware defaults
    Reset,
}

#[derive(Subcommand)]
enum MacroAction {
    /// Download current macros to JSON file
    Get { output: Option<String> },
    /// Upload macros from JSON file to keyboard
    Set { input: String },
}

#[derive(Subcommand)]
enum LedAction {
    /// Print current LED settings
    Get,
    /// List all available LED effects
    List,
    /// Set LED effect by name or ID
    Set {
        #[arg(long)]
        effect: String,
        #[arg(long)]
        brightness: Option<u8>,
        #[arg(long)]
        speed: Option<u8>,
        #[arg(long)]
        hue: Option<u8>,
        #[arg(long)]
        saturation: Option<u8>,
    },
    /// Save current LED settings to EEPROM
    Save,
    /// Apply a named LED preset
    Preset { name: String },
    /// Interactive TUI for LED control
    Interactive,
}

fn main() {
    env_logger::init();
    let cli = Cli::parse();

    let result = match cli.command {
        Commands::Info => keychron_k10_pro_ctl::commands::info::run(),
        Commands::Keymap { action } => match action {
            KeymapAction::Get { output } => keychron_k10_pro_ctl::commands::keymap::get(output),
            KeymapAction::Set { input } => keychron_k10_pro_ctl::commands::keymap::set(input),
            KeymapAction::Reset => keychron_k10_pro_ctl::commands::keymap::reset(),
        },
        Commands::Macro { action } => match action {
            MacroAction::Get { output } => keychron_k10_pro_ctl::commands::r#macro::get(output),
            MacroAction::Set { input } => keychron_k10_pro_ctl::commands::r#macro::set(input),
        },
        Commands::Led { action } => match action {
            LedAction::Get => keychron_k10_pro_ctl::commands::led::get(),
            LedAction::List => keychron_k10_pro_ctl::commands::led::list(),
            LedAction::Set { effect, brightness, speed, hue, saturation } => {
                keychron_k10_pro_ctl::commands::led::set(effect, brightness, speed, hue, saturation)
            }
            LedAction::Save => keychron_k10_pro_ctl::commands::led::save(),
            LedAction::Preset { name } => keychron_k10_pro_ctl::commands::led::preset(name),
            LedAction::Interactive => keychron_k10_pro_ctl::commands::interactive::run(),
        },
    };

    if let Err(e) = result {
        eprintln!("Error: {e}");
        std::process::exit(1);
    }
}
