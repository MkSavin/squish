use anyhow::{Context, Result, bail};

/// Accepts plain bits per second plus k/M/G suffixes, e.g. `8M`, `4500k`, `4.5M`.
pub fn parse_bitrate(raw: &str) -> Result<u64> {
    let trimmed = raw.trim();
    let last = trimmed.chars().next_back().context("empty bitrate")?;
    let (number, multiplier) = match last {
        'k' | 'K' => (&trimmed[..trimmed.len() - 1], 1_000f64),
        'm' | 'M' => (&trimmed[..trimmed.len() - 1], 1_000_000f64),
        'g' | 'G' => (&trimmed[..trimmed.len() - 1], 1_000_000_000f64),
        '0'..='9' => (trimmed, 1f64),
        _ => bail!("expected digits with an optional k, M or G suffix"),
    };

    if !number.chars().all(|c| c.is_ascii_digit() || c == '.') {
        bail!("expected digits with an optional k, M or G suffix");
    }
    let value: f64 = number
        .parse()
        .map_err(|_| anyhow::anyhow!("{number:?} is not a number"))?;
    if !value.is_finite() || value <= 0.0 {
        bail!("bitrate must be positive");
    }
    let bits = value * multiplier;
    if bits >= u64::MAX as f64 {
        bail!("bitrate is absurdly large");
    }
    Ok(bits.round() as u64)
}
