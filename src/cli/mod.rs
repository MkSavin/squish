use std::path::PathBuf;

use clap::Parser;

mod codec;
mod config;
mod plan;
mod profile;
mod value;

pub use codec::{Backend, Codec};
pub use config::{Config, DEFAULT_JOBS};
pub use plan::{Plan, Preset, RateControl};
pub use profile::Profile;
pub use value::parse_bitrate;

use plan::parse_preset;

#[derive(Debug, Parser)]
#[command(
    name = "squish",
    version,
    about = "Batch video re-encoder on top of ffmpeg (hardware constant quality by default)",
    after_help = "With no patterns, every video in the current directory is taken.\n\
                  Patterns are expanded by squish itself, because cmd and PowerShell do not do it."
)]
pub struct Cli {
    /// Files or glob patterns, e.g. *.mov [default: every video here]
    #[arg(value_name = "PATTERNS")]
    pub patterns: Vec<String>,

    /// Constant quality target, 0-51, lower is better [default: 24]
    #[arg(
        short = 'Q',
        long,
        value_name = "N",
        value_parser = clap::value_parser!(u8).range(0..=51),
    )]
    pub quality: Option<u8>,

    /// Target bitrate instead of constant quality, e.g. 8M or 4500k
    #[arg(short = 'b', long, value_name = "RATE", conflicts_with = "quality")]
    pub bitrate: Option<String>,

    /// Video codec [default: from the profile]
    #[arg(short = 'c', long, value_name = "CODEC")]
    pub codec: Option<Codec>,

    /// Settings for a kind of footage; `auto` reads it off the file
    #[arg(short = 'p', long, value_name = "NAME", default_value = "auto")]
    pub profile: Profile,

    /// Keep 10-bit depth when the source has it (needs hevc or av1)
    #[arg(long)]
    pub ten_bit: bool,

    /// Encode on the CPU (libx264/libx265/libsvtav1 + CRF) instead of the GPU
    #[arg(long)]
    pub cpu: bool,

    /// Encoder speed/quality preset, p1 (fastest) to p7 (slowest) [default: p5]
    #[arg(long, value_name = "P", value_parser = parse_preset)]
    pub preset: Option<Preset>,

    /// Look in subdirectories too
    #[arg(short = 'r', long)]
    pub recursive: bool,

    /// Files to encode at the same time
    #[arg(
        short = 'j',
        long,
        value_name = "N",
        default_value_t = DEFAULT_JOBS,
        value_parser = clap::value_parser!(u16).range(1..=64),
    )]
    pub jobs: u16,

    /// Write the result here; only valid for a single input file
    #[arg(short = 'o', long, value_name = "FILE", conflicts_with = "out_dir")]
    pub output: Option<PathBuf>,

    /// Write outputs into this directory instead of next to the source
    #[arg(long, value_name = "DIR")]
    pub out_dir: Option<PathBuf>,

    /// Let ffmpeg write to the terminal itself instead of the status list; implies -j 1
    #[arg(long, conflicts_with = "quiet")]
    pub raw: bool,

    /// Print nothing but the path of every file written
    #[arg(short = 'q', long)]
    pub quiet: bool,

    /// Keep source files instead of moving successfully re-encoded ones to the trash
    #[arg(short = 'k', long)]
    pub keep_originals: bool,

    /// Overwrite existing outputs, and encode files that are already small
    #[arg(long)]
    pub force: bool,

    /// Do not read the outputs back to check their length and audio
    #[arg(long)]
    pub no_verify: bool,

    /// Print the ffmpeg commands without running them
    #[arg(long)]
    pub dry_run: bool,

    /// Carry over container metadata and the capture timestamp
    #[arg(long)]
    pub keep_metadata: bool,
}

#[cfg(test)]
mod tests;
