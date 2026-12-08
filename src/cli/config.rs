use std::path::PathBuf;

use anyhow::{Context, Result, bail};

use super::{Backend, Cli, Codec, Plan, Preset, Profile, RateControl};
use crate::probe::Source;

pub const DEFAULT_JOBS: u16 = 2;

/// What the command line asked for, before a profile fills in the gaps.
#[derive(Debug, Clone)]
struct Requested {
    codec: Option<Codec>,
    rate: Option<RateControl>,
    preset: Option<Preset>,
    ten_bit: bool,
}

/// Settings that do not depend on any single file.
#[derive(Debug, Clone)]
pub struct Config {
    requested: Requested,
    profile: Profile,
    pub backend: Backend,
    pub jobs: usize,
    pub output: Option<PathBuf>,
    pub out_dir: Option<PathBuf>,
    /// Directory the inputs share, so `--out-dir` can mirror their tree.
    pub out_base: Option<PathBuf>,
    pub recursive: bool,
    pub raw: bool,
    pub quiet: bool,
    pub trash_originals: bool,
    pub force: bool,
    pub verify: bool,
    pub dry_run: bool,
    pub keep_metadata: bool,
}

impl Cli {
    pub fn resolve(self) -> Result<(Vec<String>, Config)> {
        let rate = match &self.bitrate {
            Some(raw) => Some(RateControl::Bitrate(
                super::parse_bitrate(raw)
                    .with_context(|| format!("bad --bitrate value {raw:?}"))?,
            )),
            None => self.quality.map(RateControl::Quality),
        };

        let backend = if self.cpu {
            Backend::Cpu
        } else if cfg!(target_os = "macos") {
            Backend::VideoToolbox
        } else {
            Backend::Nvenc
        };
        if self.ten_bit && self.codec == Some(Codec::H264) {
            bail!("--ten-bit needs hevc or av1: h264 is 8-bit 4:2:0 only");
        }

        let config = Config {
            requested: Requested {
                codec: self.codec,
                rate,
                preset: self.preset,
                ten_bit: self.ten_bit,
            },
            profile: self.profile,
            backend,
            // Raw ffmpeg output from several encodes at once is unreadable.
            jobs: if self.raw { 1 } else { self.jobs as usize },
            output: self.output,
            out_dir: self.out_dir,
            out_base: None,
            recursive: self.recursive,
            raw: self.raw,
            quiet: self.quiet,
            trash_originals: !self.keep_originals,
            force: self.force,
            verify: !self.no_verify,
            dry_run: self.dry_run,
            keep_metadata: self.keep_metadata,
        };
        config.check_backend()?;
        Ok((self.patterns, config))
    }
}

impl Config {
    /// Merges the command line with the profile for one file.
    pub fn plan_for(&self, source: &Source) -> Plan {
        let profile = match self.profile {
            Profile::Auto => Profile::for_source(source),
            fixed => fixed,
        };
        let defaults = profile.defaults();

        let codec = self.requested.codec.unwrap_or(defaults.codec);
        let ten_bit = (self.requested.ten_bit || defaults.ten_bit) && codec.supports_ten_bit();

        Plan {
            codec,
            backend: self.backend,
            rate: self
                .requested
                .rate
                .unwrap_or(RateControl::Quality(defaults.quality)),
            preset: self.requested.preset.unwrap_or(defaults.preset),
            ten_bit,
            keep_metadata: self.keep_metadata,
            profile,
        }
    }

    /// The one combination that can never work, caught before any file is touched.
    fn check_backend(&self) -> Result<()> {
        let av1_requested = self.requested.codec == Some(Codec::Av1)
            || matches!(self.profile, Profile::Smallest) && self.requested.codec.is_none();
        if self.backend == Backend::VideoToolbox && av1_requested {
            bail!("VideoToolbox has no av1 encoder; add --cpu to use libsvtav1");
        }
        Ok(())
    }
}
