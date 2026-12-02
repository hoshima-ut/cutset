//! The `.prproj` container: one gzip member holding a UTF-8 XML document (IO-57 P1).
//!
//! Limits come from the IO-57 design: at most [`MAX_COMPRESSED`] bytes in and [`MAX_EXPANDED`]
//! bytes out, read to the limit plus one byte so an overrun is detected rather than truncated.
//! The gzip trailer (CRC-32 and length) is checked by the decoder; data after the first member
//! (a second member or trailing garbage) is refused until a sample shows Premiere writes it.

use std::io::Read;

use flate2::bufread::GzDecoder;

/// The gzip magic number: a `.prproj` starts with it.
pub(crate) const GZIP_MAGIC: [u8; 2] = [0x1f, 0x8b];
/// Largest compressed project accepted (IO-57 design). The one sample seen is 54 KB.
pub(crate) const MAX_COMPRESSED: usize = 64 * 1024 * 1024;
/// Largest expanded document accepted (IO-57 design). The one sample expands 13×.
pub(crate) const MAX_EXPANDED: usize = 512 * 1024 * 1024;

/// Why a container was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ContainerError {
    Empty,
    NotGzip,
    TooLarge { limit: usize },
    Corrupt(String),
    TrailingData,
    NotUtf8,
}

impl std::fmt::Display for ContainerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Empty => f.write_str("the file is empty"),
            Self::NotGzip => f.write_str("the file is not a compressed project (no gzip header)"),
            Self::TooLarge { limit } => write!(f, "the project is larger than {} MiB", limit / (1024 * 1024)),
            Self::Corrupt(why) => write!(f, "the compressed data is damaged ({why})"),
            Self::TrailingData => f.write_str("the file has data after the compressed project"),
            Self::NotUtf8 => f.write_str("the project text is not UTF-8"),
        }
    }
}

/// Expand `bytes` into the project's XML text.
pub(crate) fn expand(bytes: &[u8]) -> Result<String, ContainerError> {
    expand_with(bytes, MAX_COMPRESSED, MAX_EXPANDED)
}

/// [`expand`] with explicit limits (tests use small ones).
pub(crate) fn expand_with(bytes: &[u8], max_in: usize, max_out: usize) -> Result<String, ContainerError> {
    if bytes.is_empty() {
        return Err(ContainerError::Empty);
    }
    if !bytes.starts_with(&GZIP_MAGIC) {
        return Err(ContainerError::NotGzip);
    }
    if bytes.len() > max_in {
        return Err(ContainerError::TooLarge { limit: max_in });
    }
    let mut decoder = GzDecoder::new(bytes);
    let mut out = Vec::new();
    let cap = u64::try_from(max_out).unwrap_or(u64::MAX).saturating_add(1);
    decoder.by_ref().take(cap).read_to_end(&mut out).map_err(|e| ContainerError::Corrupt(e.to_string()))?;
    if out.len() > max_out {
        return Err(ContainerError::TooLarge { limit: max_out });
    }
    if !decoder.into_inner().is_empty() {
        return Err(ContainerError::TrailingData);
    }
    String::from_utf8(out).map_err(|_| ContainerError::NotUtf8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::io::Write;

    fn gzip(data: &[u8]) -> Vec<u8> {
        let mut e = GzEncoder::new(Vec::new(), Compression::default());
        e.write_all(data).unwrap();
        e.finish().unwrap()
    }

    #[test]
    fn exactly_at_the_limit_is_accepted_and_one_more_byte_is_not() {
        let text = "x".repeat(100);
        assert_eq!(expand_with(&gzip(text.as_bytes()), 1 << 20, 100).as_deref(), Ok(text.as_str()));
        let longer = "x".repeat(101);
        assert_eq!(expand_with(&gzip(longer.as_bytes()), 1 << 20, 100), Err(ContainerError::TooLarge { limit: 100 }));
    }

    #[test]
    fn damaged_or_extended_containers_are_refused() {
        let good = gzip(b"<PremiereData/>");
        let mut crc = good.clone();
        let at = crc.len() - 8;
        crc[at] ^= 0xff;
        assert!(matches!(expand(&crc), Err(ContainerError::Corrupt(_))), "CRC mismatch");
        assert!(matches!(expand(&good[..good.len() / 2]), Err(ContainerError::Corrupt(_))), "truncated");
        let two = [good.clone(), good.clone()].concat();
        assert_eq!(expand(&two), Err(ContainerError::TrailingData), "second member");
        assert_eq!(expand(b""), Err(ContainerError::Empty));
        assert_eq!(expand(b"<PremiereData/>"), Err(ContainerError::NotGzip));
        assert_eq!(expand(&gzip(&[0xff, 0xfe, 0x3c, 0x00])), Err(ContainerError::NotUtf8));
    }
}
