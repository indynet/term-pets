#![feature(iterator_try_collect)]
#![feature(iter_intersperse)]
#![feature(if_let_guard)]

#![allow(unused)]

use std::{
    io::{stdout, Read},
    time::Duration,
    path::PathBuf,
    fs::File, 
};

use animate::Animate;
use clap::Parser;
use crossterm::cursor::{Hide, Show};
use pet::{dino, Pet};

mod animate;
mod frames;
mod parser;
mod pet;

#[derive(
    clap::Subcommand,
    Debug,
    Clone,
)]

enum AnimateCommand {
    /// Animate a custom pet
    /// from a directory
    Custom {
        /// The time between frames (ms)
        #[arg(short, long)]
        frame_time: u64,

        /// Optional name for pet
        #[arg(short, long)]
        name: Option<String>,

        /// The path
        #[arg(short, long)]
        path: PathBuf,

        /// Whether to loop the
        /// animation or not
        #[arg(short, long)]
        r#loop: bool,
    },
    /// The built in dino
    /// animation
    Dino {
        /// Whether to loop the
        /// animation or not
        #[arg(short, long)]
        r#loop: bool,
    },
}

#[derive(
    clap::Subcommand,
    Debug,
    Clone,
)]

enum StaticCommand {
    /// Display a static pet
    /// frame from a file
    Custom {
        #[arg(short, long)]
        name: Option<String>,

        #[arg(short, long)]
        path: PathBuf,
    },
    /// The built in dino
    /// pet as a static frame
    Dino {
        #[arg(short, long, default_value_t = 0)]
        frame: usize,
    }
}

#[derive(
    clap::Subcommand,
    Debug,
    Clone,
)]

enum Mode {
    /// Animate a pet
    Animate {
        #[command(subcommand)]
        command: AnimateCommand,
    },
    /// Display a static
    /// frame of a pet
    Static {
        #[command(subcommand)]
        command: StaticCommand,
    },
}

#[derive(
    clap::Parser,
    Debug,
)]

struct Args {
    /// The mode you want to
    /// run term-pets in
    #[command(subcommand)]
    mode: Mode,
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();

    let mut stdout = stdout();

    match args.mode {
        Mode::Static { command } => match command {
            StaticCommand::Dino { frame } if let Some(str) =
                dino(&mut stdout).frames.get(frame) =>
            {
                println!("{}", parser::parse(str));
            },
            StaticCommand::Dino { .. } => {
                eprintln!("Invalid frame!");
            },
            StaticCommand::Custom { name, path } => {
                let mut file = File::open(path)?;

                let mut str = String::new();

                file.read_to_string(&mut str)?;

                println!("{}", parser::parse(str));
            },
        },
        Mode::Animate { command } => match command {
            AnimateCommand::Custom {
                r#loop,
                frame_time,
                name,
                path,
            } => {
                let name = name.unwrap_or(String::from(
                    "custom_pet"
                ));

                let frames =
                    frames::read_frames(path)?;

                let frame_time = Duration::from_millis(
                    frame_time
                );

                let mut pet = Pet::new(
                    name,
                    frames,
                    frame_time,
                    stdout,
                );

                if r#loop {
                    pet.r#loop()?;
                } else {
                    pet.animate()?;
                }
            },
            AnimateCommand::Dino {
                r#loop: false,
            } => dino(&mut stdout).animate()?,
            AnimateCommand::Dino {
                r#loop: true,
            } => dino(&mut stdout).r#loop()?,
        },
    }

    Ok(())
}
