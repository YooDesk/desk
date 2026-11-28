//! Host-only conservative H.264 classification. Never belongs in Connector.
//! Unknown framing, parameter sets, SEI and reference pictures remain required.

const MAX_BYTES: usize = 32 * 1024 * 1024;
const MAX_NALS: usize = 4096;

fn prefix(bytes: &[u8], at: usize) -> usize {
    if bytes.get(at..at.saturating_add(4)) == Some(&[0, 0, 0, 1]) {
        4
    } else if bytes.get(at..at.saturating_add(3)) == Some(&[0, 0, 1]) {
        3
    } else {
        0
    }
}

fn avcc(bytes: &[u8]) -> Option<Vec<&[u8]>> {
    let mut result = Vec::new();
    let mut at = 0usize;
    while at < bytes.len() {
        let len = u32::from_be_bytes(bytes.get(at..at.checked_add(4)?)?.try_into().ok()?) as usize;
        at += 4;
        let end = at.checked_add(len)?;
        if len == 0 || result.len() == MAX_NALS {
            return None;
        }
        result.push(bytes.get(at..end)?);
        at = end;
    }
    Some(result)
}

fn p_slice(nal: &[u8]) -> bool {
    // nal_ref_idc=0, non-IDR VCL. Configuration and metadata are not disposable.
    if nal.len() < 2 || nal[0] != 1 {
        return false;
    }
    let mut rbsp = [0u8; 64];
    let mut len = 0;
    let mut zeros = 0;
    for (at, &byte) in nal.iter().enumerate().take(65).skip(1) {
        if zeros >= 2 && byte == 3 {
            if nal.get(at + 1).is_none_or(|&next| next > 3) {
                return false;
            }
            zeros = 0;
            continue;
        }
        rbsp[len] = byte;
        len += 1;
        zeros = if byte == 0 { zeros + 1 } else { 0 };
    }
    let mut bit = 0;
    let mut take = || -> Option<u32> {
        if bit >= len * 8 {
            return None;
        }
        let value = (rbsp[bit / 8] >> (7 - bit % 8)) & 1;
        bit += 1;
        Some(u32::from(value))
    };
    let mut ue = || -> Option<u32> {
        let mut zeros = 0;
        while take()? == 0 {
            zeros += 1;
            if zeros > 31 {
                return None;
            }
        }
        let mut value = 1u32;
        for _ in 0..zeros {
            value = value.checked_mul(2)?.checked_add(take()?)?;
        }
        value.checked_sub(1)
    };
    if ue().is_none() {
        return false;
    }
    matches!(ue(), Some(0 | 5))
}

/// True only for a bounded, unambiguously framed access unit containing P slices
/// with nal_ref_idc=0. This does not assert SDK fetch ownership or authorize a
/// receipt. Callers must also retain bootstrap pictures and verify frame/PTS scope.
pub(super) fn proven_non_reference_p(bytes: &[u8]) -> bool {
    if bytes.is_empty() || bytes.len() > MAX_BYTES {
        return false;
    }
    let avcc = avcc(bytes);
    let nals = if prefix(bytes, 0) != 0 {
        if avcc.is_some() {
            return false;
        }
        let mut nals = Vec::new();
        let mut at = 0;
        while at < bytes.len() {
            let size = prefix(bytes, at);
            if size == 0 || nals.len() == MAX_NALS {
                return false;
            }
            let begin = at + size;
            let mut end = begin;
            while end < bytes.len() && prefix(bytes, end) == 0 {
                end += 1;
            }
            if end == begin {
                return false;
            }
            nals.push(&bytes[begin..end]);
            at = end;
        }
        nals
    } else {
        let Some(nals) = avcc else {
            return false;
        };
        nals
    };
    let mut pictures = 0;
    for nal in nals {
        if nal.len() >= 2 && matches!(nal[0], 9 | 12) {
            continue;
        }
        if !p_slice(nal) {
            return false;
        }
        pictures += 1;
    }
    pictures > 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_unambiguous_nonreference_p_slices() {
        for bytes in [
            &[0, 0, 1, 1, 0xc0][..],
            &[0, 0, 0, 2, 1, 0xc0],
            &[0, 0, 1, 1, 0x98],
            &[0, 0, 1, 1, 0xc0, 0, 0, 1, 1, 0xc0],
        ] {
            assert!(proven_non_reference_p(bytes), "{bytes:?}");
        }
    }

    #[test]
    fn reference_key_configuration_sei_unknown_and_non_p_are_retained() {
        for bytes in [
            &[][..],
            &[0, 0, 1],
            &[0, 0, 1, 0x41, 0xc0],
            &[0, 0, 1, 0x65, 0xc0],
            &[0, 0, 1, 0x67, 0xc0],
            &[0, 0, 1, 6, 0xc0],
            &[0, 0, 1, 1, 0xa0],
            &[0, 0, 1, 1, 0xb0],
            &[0, 0, 1, 1, 0],
            &[0, 0, 1, 1, 0xc0, 0, 0, 1, 6, 0x80],
            &[0, 0, 1, 0x81, 0xc0],
            &[0, 0, 0, 4, 1, 0xc0],
            &[0, 0, 1, 1, 0, 0, 3, 4],
            &[0, 0, 1, 1, 0, 0, 3],
        ] {
            assert!(!proven_non_reference_p(bytes), "{bytes:?}");
        }
    }

    #[test]
    fn ambiguous_length_and_excessive_nal_count_are_retained() {
        let mut ambiguous = vec![0, 0, 1, 2, 1, 0xc0];
        ambiguous.resize(262, 0xff);
        assert!(!proven_non_reference_p(&ambiguous));
        let too_many = [0, 0, 1, 1, 0xc0].repeat(MAX_NALS + 1);
        assert!(!proven_non_reference_p(&too_many));
    }

    #[test]
    fn aud_and_filler_alone_never_prove_a_picture_disposable() {
        assert!(proven_non_reference_p(&[
            0, 0, 1, 9, 0xf0, 0, 0, 1, 1, 0xc0, 0, 0, 1, 12, 0x80
        ]));
        assert!(!proven_non_reference_p(&[
            0, 0, 1, 9, 0xf0, 0, 0, 1, 12, 0x80
        ]));
        assert!(!proven_non_reference_p(&[
            0, 0, 1, 0x69, 0xf0, 0, 0, 1, 1, 0xc0
        ]));
    }
}
