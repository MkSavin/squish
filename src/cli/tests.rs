use anyhow::Result;
use clap::Parser;

use super::profile::{DEFAULT_PRESET, DEFAULT_QUALITY};
use super::*;
use crate::probe::Source;

fn config(args: &[&str]) -> Result<Config> {
    let mut argv = vec!["squish"];
    argv.extend_from_slice(args);
    argv.push("a.mov");
    Ok(Cli::try_parse_from(argv)?.resolve()?.1)
}

fn plan(args: &[&str], source: &Source) -> Plan {
    config(args).unwrap().plan_for(source)
}

fn plain() -> Source {
    Source {
        pix_fmt: Some("yuv420p".into()),
        bit_depth: Some(8),
        ..Source::default()
    }
}

fn phone_clip() -> Source {
    Source {
        pix_fmt: Some("yuv420p10le".into()),
        bit_depth: Some(10),
        from_camera: true,
        ..Source::default()
    }
}

fn screen_capture() -> Source {
    Source {
        pix_fmt: Some("yuv444p".into()),
        bit_depth: Some(8),
        screen_like: true,
        ..Source::default()
    }
}

#[test]
fn bitrate_suffixes() {
    assert_eq!(parse_bitrate("8M").unwrap(), 8_000_000);
    assert_eq!(parse_bitrate("8m").unwrap(), 8_000_000);
    assert_eq!(parse_bitrate("4500k").unwrap(), 4_500_000);
    assert_eq!(parse_bitrate("4500K").unwrap(), 4_500_000);
    assert_eq!(parse_bitrate("6000000").unwrap(), 6_000_000);
    assert_eq!(parse_bitrate("1G").unwrap(), 1_000_000_000);
    assert_eq!(parse_bitrate("  8M  ").unwrap(), 8_000_000);
}

#[test]
fn bitrate_fractions() {
    assert_eq!(parse_bitrate("4.5M").unwrap(), 4_500_000);
    assert_eq!(parse_bitrate("0.5M").unwrap(), 500_000);
}

#[test]
fn bitrate_rejects_junk() {
    for bad in [
        "", "   ", "abc", "8MB", "8 M", "-5M", "0", "0k", "M", "8.5.5M", "+8M", "8Mb",
    ] {
        assert!(parse_bitrate(bad).is_err(), "{bad:?} should not parse");
    }
}

#[test]
fn preset_parsing() {
    assert_eq!(parse_preset("p5"), Ok(Preset(5)));
    assert_eq!(parse_preset("P1"), Ok(Preset(1)));
    assert_eq!(parse_preset("7"), Ok(Preset(7)));
    assert!(parse_preset("p0").is_err());
    assert!(parse_preset("p8").is_err());
    assert!(parse_preset("slow").is_err());
}

#[test]
fn two_jobs_by_default_and_patterns_are_optional() {
    let cli = Cli::try_parse_from(["squish"]).unwrap();
    let (patterns, cfg) = cli.resolve().unwrap();
    assert!(patterns.is_empty());
    assert_eq!(cfg.jobs, DEFAULT_JOBS as usize);
}

#[test]
fn a_plain_file_gets_plain_h264() {
    let plan = plan(&[], &plain());
    assert_eq!(plan.codec, Codec::H264);
    assert_eq!(plan.rate, RateControl::Quality(DEFAULT_QUALITY));
    assert_eq!(plan.preset, DEFAULT_PRESET);
    assert!(!plan.ten_bit);
    assert_eq!(plan.profile, Profile::Web);
}

#[test]
fn auto_sends_phone_footage_to_hevc() {
    let plan = plan(&[], &phone_clip());
    assert_eq!(plan.codec, Codec::Hevc);
    assert_eq!(plan.rate, RateControl::Quality(26));
    assert!(plan.ten_bit);
    assert_eq!(plan.profile, Profile::Phone);
}

#[test]
fn auto_sends_screen_recordings_to_the_screencast_profile() {
    let plan = plan(&[], &screen_capture());
    assert_eq!(plan.codec, Codec::Hevc);
    assert_eq!(plan.rate, RateControl::Quality(22));
    assert_eq!(plan.preset, Preset(6));
    assert!(!plan.ten_bit);
    assert_eq!(plan.profile, Profile::Screencast);
}

#[test]
fn a_ten_bit_source_without_camera_tags_still_avoids_h264() {
    let source = Source {
        pix_fmt: Some("yuv420p10le".into()),
        bit_depth: Some(10),
        ..Source::default()
    };
    assert_eq!(Profile::for_source(&source), Profile::Phone);
}

#[test]
fn a_named_profile_stops_the_guessing() {
    let plan = plan(&["-p", "archive"], &plain());
    assert_eq!(plan.codec, Codec::Hevc);
    assert_eq!(plan.rate, RateControl::Quality(18));
    assert_eq!(plan.preset, Preset(7));
    assert_eq!(plan.profile, Profile::Archive);
}

#[test]
fn explicit_flags_win_over_any_profile() {
    let plan = plan(&["-p", "archive", "-Q", "30", "--preset", "p1"], &plain());
    assert_eq!(plan.rate, RateControl::Quality(30));
    assert_eq!(plan.preset, Preset(1));
    assert_eq!(plan.codec, Codec::Hevc);
}

#[test]
fn an_explicit_eight_bit_codec_turns_off_the_profile_ten_bit() {
    let plan = plan(&["-c", "h264"], &phone_clip());
    assert_eq!(plan.codec, Codec::H264);
    assert!(!plan.ten_bit);
}

#[test]
fn ten_bit_with_h264_is_refused_outright() {
    assert!(config(&["--ten-bit", "-c", "h264"]).is_err());
    assert!(config(&["--ten-bit", "-c", "hevc"]).is_ok());
}

#[test]
fn bitrate_flag_switches_rate_control() {
    let plan = plan(&["-b", "8M"], &phone_clip());
    assert_eq!(plan.rate, RateControl::Bitrate(8_000_000));
}

#[test]
fn quality_and_bitrate_conflict() {
    assert!(config(&["-Q", "20", "-b", "8M"]).is_err());
}

#[test]
fn quality_uses_uppercase_short_flag() {
    let plan = plan(&["-Q", "30"], &plain());
    assert_eq!(plan.rate, RateControl::Quality(30));
}

#[test]
fn quiet_uses_lowercase_short_flag() {
    assert!(config(&["-q"]).unwrap().quiet);
    assert!(config(&["--quiet"]).unwrap().quiet);
}

#[test]
fn output_and_out_dir_conflict() {
    assert!(config(&["-o", "x.mp4", "--out-dir", "d"]).is_err());
}

#[test]
fn raw_and_quiet_conflict() {
    assert!(config(&["--raw", "--quiet"]).is_err());
}

#[test]
fn cpu_backend_is_opt_in() {
    assert_eq!(config(&["--cpu"]).unwrap().backend, Backend::Cpu);
    let native = config(&[]).unwrap().backend;
    if cfg!(target_os = "macos") {
        assert_eq!(native, Backend::VideoToolbox);
    } else {
        assert_eq!(native, Backend::Nvenc);
    }
}

#[test]
fn videotoolbox_has_no_av1_encoder() {
    let refused = config(&["-c", "av1"]).is_err();
    assert_eq!(refused, cfg!(target_os = "macos"));
    assert!(config(&["-c", "av1", "--cpu"]).is_ok());
}

#[test]
fn raw_output_falls_back_to_one_job() {
    assert_eq!(config(&["--raw", "-j", "4"]).unwrap().jobs, 1);
}

#[test]
fn trashing_originals_is_on_unless_they_are_kept() {
    assert!(config(&[]).unwrap().trash_originals);
    assert!(!config(&["--keep-originals"]).unwrap().trash_originals);
    assert!(!config(&["-k"]).unwrap().trash_originals);
}

fn already_small(codec: &str, bit_rate: u64) -> Source {
    Source {
        video_codec: Some(codec.into()),
        width: Some(1920),
        height: Some(1080),
        fps: Some(30.0),
        bit_rate: Some(bit_rate),
        ..plain()
    }
}

#[test]
fn a_lean_file_in_the_same_codec_is_not_worth_redoing() {
    // 1080p30 at 2 Mbit/s is 0.032 bits per pixel.
    let plan = plan(&["-c", "hevc"], &plain());
    let reason = plan
        .pointless_for(&already_small("hevc", 2_000_000), 0)
        .unwrap();
    assert!(reason.contains("already hevc"), "{reason}");
    assert!(reason.contains("0.032"), "{reason}");
}

#[test]
fn a_nearly_empty_file_does_not_read_as_zero() {
    let plan = plan(&["-c", "h264"], &plain());
    let reason = plan
        .pointless_for(&already_small("h264", 20_000), 0)
        .unwrap();
    assert!(reason.contains("under 0.001"), "{reason}");
}

#[test]
fn a_fat_file_is_always_worth_redoing() {
    let plan = plan(&["-c", "hevc"], &plain());
    assert_eq!(
        plan.pointless_for(&already_small("hevc", 20_000_000), 0),
        None
    );
}

#[test]
fn a_lean_file_in_a_weaker_codec_still_gets_encoded() {
    let to_hevc = plan(&["-c", "hevc"], &plain());
    assert_eq!(
        to_hevc.pointless_for(&already_small("h264", 2_000_000), 0),
        None
    );

    let to_h264 = plan(&["-c", "h264"], &plain());
    assert!(
        to_h264
            .pointless_for(&already_small("hevc", 2_000_000), 0)
            .is_some()
    );
}

#[test]
fn a_codec_squish_cannot_produce_is_never_left_alone() {
    let plan = plan(&["-c", "hevc"], &plain());
    assert_eq!(plan.pointless_for(&already_small("prores", 1), 0), None);
    assert_eq!(plan.pointless_for(&plain(), 0), None);
}

#[test]
fn verification_is_on_unless_waived() {
    assert!(config(&[]).unwrap().verify);
    assert!(!config(&["--no-verify"]).unwrap().verify);
}

#[test]
fn recursion_is_opt_in() {
    assert!(!config(&[]).unwrap().recursive);
    assert!(config(&["-r"]).unwrap().recursive);
    assert!(config(&["--recursive"]).unwrap().recursive);
}

#[test]
fn jobs_must_be_positive() {
    assert_eq!(config(&["-j", "4"]).unwrap().jobs, 4);
    assert!(config(&["-j", "0"]).is_err());
}

#[test]
fn cli_definition_is_valid() {
    use clap::CommandFactory as _;
    Cli::command().debug_assert();
}
