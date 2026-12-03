use std::fs::File;
use std::io::BufWriter;
use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};

use cosmos::characterize;
use cosmos::gif_export::{GifOptions, export_gif};
use cosmos::rules::{Rule, RuleCA};
use cosmos::uw::AdvancedUlamWarburtonCA;
use cosmos::{Automaton, Seed};

mod viewer;

/// A cellular automata simulator.
///
/// With no subcommand, opens the interactive viewer on the advanced
/// Ulam-Warburton automaton.
#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Open the interactive viewer.
    View(ViewArgs),
    /// Run an automaton and write an animated GIF.
    Gif(GifArgs),
    /// Count on cells over time for many wait/death combinations of the advanced UW automaton.
    Characterize(CharacterizeArgs),
}

#[derive(Args, Debug, Clone)]
struct AutomatonArgs {
    /// A rule string such as B3/S23 (Life) or B2/S/C3 (Brian's Brain). When
    /// omitted, the advanced Ulam-Warburton automaton is used.
    #[arg(long)]
    rule: Option<Rule>,
    /// Advanced UW: generations a cell must wait after dying before it can turn on again.
    #[arg(long, default_value_t = 5)]
    wait: usize,
    /// Advanced UW: generations a cell stays on before it dies.
    #[arg(long, default_value_t = 1)]
    death: usize,
    /// The starting pattern.
    #[arg(long, value_enum, default_value_t = SeedKind::Plus)]
    seed: SeedKind,
    /// Side length of the square of random cells for `--seed random`.
    #[arg(long, default_value_t = 64)]
    random_size: u32,
    /// Fraction of cells on for `--seed random`.
    #[arg(long, default_value_t = 0.35)]
    density: f64,
    /// Random number seed for `--seed random`.
    #[arg(long, default_value_t = 1)]
    rng_seed: u64,
}

#[derive(ValueEnum, Clone, Copy, Debug)]
enum SeedKind {
    Dot,
    Plus,
    Glider,
    RPentomino,
    Random,
}

impl AutomatonArgs {
    fn seed(&self) -> Seed {
        match self.seed {
            SeedKind::Dot => Seed::Dot,
            SeedKind::Plus => Seed::Plus,
            SeedKind::Glider => Seed::Glider,
            SeedKind::RPentomino => Seed::RPentomino,
            SeedKind::Random => Seed::Random {
                size: self.random_size,
                density: self.density,
                rng_seed: self.rng_seed,
            },
        }
    }

    /// Builds the automaton with its starting pattern planted.
    fn build(&self) -> Box<dyn Automaton> {
        let mut automaton: Box<dyn Automaton> = match &self.rule {
            Some(rule) => Box::new(RuleCA::new(rule.clone())),
            None => Box::new(AdvancedUlamWarburtonCA::new(self.wait, self.death)),
        };
        self.seed().plant(automaton.as_mut());
        automaton
    }
}

#[derive(Args, Debug)]
struct ViewArgs {
    #[command(flatten)]
    automaton: AutomatonArgs,
    /// Milliseconds between generations.
    #[arg(long, default_value_t = 100)]
    speed_ms: u64,
}

#[derive(Args, Debug)]
struct GifArgs {
    #[command(flatten)]
    automaton: AutomatonArgs,
    /// Where to write the GIF.
    #[arg(short, long, default_value = "cosmos.gif")]
    out: PathBuf,
    /// Number of generations to run.
    #[arg(long, default_value_t = 100)]
    steps: usize,
    /// Pixels per cell side.
    #[arg(long, default_value_t = 4)]
    scale: u32,
    /// Milliseconds each frame is shown.
    #[arg(long, default_value_t = 80)]
    delay_ms: u32,
    /// Only draw cells within this many cells of the origin, instead of the whole pattern.
    #[arg(long)]
    radius: Option<i64>,
}

#[derive(Args, Debug)]
struct CharacterizeArgs {
    /// Largest wait time to try (starting from 0).
    #[arg(long, default_value_t = 6)]
    max_wait: usize,
    /// Largest death time to try (starting from 1).
    #[arg(long, default_value_t = 6)]
    max_death: usize,
    /// Generations to run each combination for.
    #[arg(long, default_value_t = 256)]
    steps: usize,
    /// Write the full population history to this CSV file.
    #[arg(long)]
    csv: Option<PathBuf>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // With no subcommand, behave like `cosmos view` with default options.
    let command = match Cli::parse().command {
        Some(command) => command,
        None => Cli::parse_from(["cosmos", "view"])
            .command
            .expect("view was given"),
    };
    match command {
        Command::View(args) => {
            let automaton_args = args.automaton.clone();
            viewer::run(
                automaton_args.build(),
                Box::new(move || automaton_args.build()),
                args.speed_ms,
            );
        }
        Command::Gif(args) => {
            let mut automaton = args.automaton.build();
            let options = GifOptions {
                scale: args.scale,
                frame_delay_ms: args.delay_ms,
                view: args.radius.map(|r| cosmos::grid::Bounds {
                    min_x: -r,
                    min_y: -r,
                    max_x: r,
                    max_y: r,
                }),
                ..Default::default()
            };
            export_gif(automaton.as_mut(), args.steps, &args.out, options)?;
            println!(
                "Wrote {} generations of {} to {}",
                args.steps + 1,
                automaton.name(),
                args.out.display()
            );
        }
        Command::Characterize(args) => {
            let series = characterize::sweep(
                0..=args.max_wait,
                1..=args.max_death,
                args.steps,
                Seed::Plus,
            );
            if let Some(path) = &args.csv {
                characterize::write_csv(&series, BufWriter::new(File::create(path)?))?;
                eprintln!("Wrote population history to {}", path.display());
            }
            println!("{}", characterize::summary_table(&series));
        }
    }
    Ok(())
}
