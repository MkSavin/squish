use clap::ValueEnum;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Codec {
    H264,
    Hevc,
    Av1,
}

/// Where the encoding happens. Picked from the platform unless `--cpu` is given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    Nvenc,
    VideoToolbox,
    Cpu,
}

impl Codec {
    pub fn encoder(self, backend: Backend) -> &'static str {
        match (self, backend) {
            (Self::H264, Backend::Nvenc) => "h264_nvenc",
            (Self::Hevc, Backend::Nvenc) => "hevc_nvenc",
            (Self::Av1, Backend::Nvenc) => "av1_nvenc",
            (Self::H264, Backend::VideoToolbox) => "h264_videotoolbox",
            (Self::Hevc, Backend::VideoToolbox) => "hevc_videotoolbox",
            (Self::Av1, Backend::VideoToolbox) => "libsvtav1",
            (Self::H264, Backend::Cpu) => "libx264",
            (Self::Hevc, Backend::Cpu) => "libx265",
            (Self::Av1, Backend::Cpu) => "libsvtav1",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::H264 => "h264",
            Self::Hevc => "hevc",
            Self::Av1 => "av1",
        }
    }

    /// mp4 brand tag QuickTime and Safari need to recognise the track.
    pub fn mp4_tag(self) -> Option<&'static str> {
        match self {
            Self::H264 => None,
            Self::Hevc => Some("hvc1"),
            Self::Av1 => Some("av01"),
        }
    }

    pub fn supports_ten_bit(self) -> bool {
        !matches!(self, Self::H264)
    }

    /// What ffprobe calls the codec, for the ones squish can also produce.
    pub(super) fn from_stream(name: &str) -> Option<Self> {
        match name {
            "h264" | "avc1" => Some(Self::H264),
            "hevc" | "h265" => Some(Self::Hevc),
            "av1" => Some(Self::Av1),
            _ => None,
        }
    }

    /// How much a codec squeezes out of the same bits.
    fn rank(self) -> u8 {
        match self {
            Self::H264 => 0,
            Self::Hevc => 1,
            Self::Av1 => 2,
        }
    }

    /// Bits per pixel below which this codec is already at its useful limit.
    fn bpp_floor(self) -> f64 {
        match self {
            Self::H264 => 0.06,
            Self::Hevc => 0.04,
            Self::Av1 => 0.03,
        }
    }

    pub(super) fn is_more_efficient_than(self, other: Self) -> bool {
        self.rank() > other.rank()
    }

    pub(super) fn is_below_useful_bitrate(self, bits_per_pixel: f64) -> bool {
        bits_per_pixel < self.bpp_floor()
    }
}
