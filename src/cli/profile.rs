use clap::ValueEnum;

use super::{Codec, Preset};
use crate::probe::Source;

pub const DEFAULT_QUALITY: u8 = 24;
pub const DEFAULT_PRESET: Preset = Preset(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Profile {
    /// pick per file from what ffprobe reports
    Auto,
    /// h264 8-bit, plays anywhere
    Web,
    /// phone footage: hevc, keeps the original look
    Phone,
    /// screen recordings: sharp text, slow preset
    Screencast,
    /// keep as much detail as is reasonable
    Archive,
    /// av1, smallest files, slowest to encode
    Smallest,
}

pub(super) struct ProfileDefaults {
    pub codec: Codec,
    pub quality: u8,
    pub preset: Preset,
    pub ten_bit: bool,
}

impl Profile {
    pub(super) fn defaults(self) -> ProfileDefaults {
        match self {
            Self::Auto | Self::Web => ProfileDefaults {
                codec: Codec::H264,
                quality: DEFAULT_QUALITY,
                preset: DEFAULT_PRESET,
                ten_bit: false,
            },
            Self::Phone => ProfileDefaults {
                codec: Codec::Hevc,
                quality: 26,
                preset: Preset(5),
                ten_bit: true,
            },
            Self::Screencast => ProfileDefaults {
                codec: Codec::Hevc,
                quality: 22,
                preset: Preset(6),
                ten_bit: false,
            },
            Self::Archive => ProfileDefaults {
                codec: Codec::Hevc,
                quality: 18,
                preset: Preset(7),
                ten_bit: true,
            },
            Self::Smallest => ProfileDefaults {
                codec: Codec::Av1,
                quality: 34,
                preset: Preset(6),
                ten_bit: false,
            },
        }
    }

    /// h264 on 10-bit or phone footage tends to grow the file, so those go to hevc.
    pub fn for_source(source: &Source) -> Self {
        if source.screen_like {
            Self::Screencast
        } else if source.from_camera || source.is_ten_bit() {
            Self::Phone
        } else {
            Self::Web
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Web => "web",
            Self::Phone => "phone",
            Self::Screencast => "screencast",
            Self::Archive => "archive",
            Self::Smallest => "smallest",
        }
    }
}
