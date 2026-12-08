use std::fmt;

use super::{Backend, Codec, Profile};
use crate::probe::Source;

/// How one particular file gets encoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub codec: Codec,
    pub backend: Backend,
    pub rate: RateControl,
    pub preset: Preset,
    pub ten_bit: bool,
    pub keep_metadata: bool,
    pub profile: Profile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Preset(pub u8);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateControl {
    Quality(u8),
    Bitrate(u64),
}

impl Plan {
    /// A file already light, in a codec no worse than the target, only loses
    /// quality on the way through.
    pub fn pointless_for(&self, source: &Source, bytes: u64) -> Option<String> {
        let current = Codec::from_stream(source.video_codec.as_deref()?)?;
        if self.codec.is_more_efficient_than(current) {
            return None;
        }
        let bpp = source.bits_per_pixel(bytes)?;
        self.codec.is_below_useful_bitrate(bpp).then(|| {
            let weight = if bpp < 0.001 {
                "under 0.001".to_owned()
            } else {
                format!("{bpp:.3}")
            };
            format!(
                "already {} at {weight} bits/pixel",
                source.video_codec.as_deref().unwrap_or("encoded")
            )
        })
    }
}

impl Preset {
    /// x264/x265 take named presets; p1 is the fastest end of both scales.
    pub fn x26x(self) -> &'static str {
        match self.0 {
            1 => "ultrafast",
            2 => "superfast",
            3 => "veryfast",
            4 => "faster",
            5 => "medium",
            6 => "slow",
            _ => "slower",
        }
    }

    /// SVT-AV1 counts the other way round: 0 is slowest, 13 is fastest.
    pub fn svtav1(self) -> &'static str {
        match self.0 {
            1 => "10",
            2 => "9",
            3 => "8",
            4 => "7",
            5 => "6",
            6 => "4",
            _ => "2",
        }
    }

    pub fn nvenc(self) -> String {
        self.to_string()
    }
}

impl fmt::Display for Preset {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "p{}", self.0)
    }
}

pub(super) fn parse_preset(raw: &str) -> Result<Preset, String> {
    let digits = raw
        .strip_prefix('p')
        .or_else(|| raw.strip_prefix('P'))
        .unwrap_or(raw);
    match digits.parse::<u8>() {
        Ok(n @ 1..=7) => Ok(Preset(n)),
        _ => Err(format!("expected p1 to p7, got {raw:?}")),
    }
}
