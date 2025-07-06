//! Zero-copy binary protocol frame parser (`&'a [u8]` -> `Frame<'a>` with ZERO heap allocations).
//!
//! Frame Wire Format (Big-Endian):
//! - Bytes `0..2`: Magic `0xCAFE`
//! - Byte  `2`:    Version (`u8`)
//! - Byte  `3`:    Opcode (`u8`: 1=Ping, 2=Data, 3=Close)
//! - Bytes `4..8`: Payload length `N` (`u32` big-endian)
//! - Bytes `8..8+N`: Payload slice (borrowed directly from input buffer!)

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Opcode {
    Ping,
    Data,
    Close,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Frame<'a> {
    pub version: u8,
    pub opcode: Opcode,
    pub payload: &'a [u8],
}

#[derive(Debug, PartialEq, Eq)]
pub enum ParseError {
    TooShort,
    InvalidMagic(u16),
    UnknownOpcode(u8),
    UnsupportedPayloadLength(u32),
    IncompletePayload { expected: usize, actual: usize },
}

pub const MAGIC: u16 = 0xCAFE;
pub const HEADER_LEN: usize = 8;

/// Parses one frame from `buf`, returning `(Frame<'a>, remaining_bytes)` with zero allocations.
pub fn parse_frame(buf: &[u8]) -> Result<(Frame<'_>, &[u8]), ParseError> {
    if buf.len() < HEADER_LEN {
        return Err(ParseError::TooShort);
    }
    let magic = u16::from_be_bytes([buf[0], buf[1]]);
    if magic != MAGIC {
        return Err(ParseError::InvalidMagic(magic));
    }
    let version = buf[2];
    let opcode = match buf[3] {
        1 => Opcode::Ping,
        2 => Opcode::Data,
        3 => Opcode::Close,
        other => return Err(ParseError::UnknownOpcode(other)),
    };
    let declared = u32::from_be_bytes([buf[4], buf[5], buf[6], buf[7]]);
    let payload_len =
        usize::try_from(declared).map_err(|_| ParseError::UnsupportedPayloadLength(declared))?;
    let body = &buf[HEADER_LEN..];
    if body.len() < payload_len {
        return Err(ParseError::IncompletePayload {
            expected: payload_len,
            actual: body.len(),
        });
    }
    let (payload, rest) = body.split_at(payload_len);
    Ok((
        Frame {
            version,
            opcode,
            payload,
        },
        rest,
    ))
}

/// Encodes a frame into a byte vector (big-endian wire format).
///
/// Panics if the payload cannot fit in the 32-bit wire length field.
pub fn encode_frame(version: u8, opcode: Opcode, payload: &[u8]) -> Vec<u8> {
    let op_byte = match opcode {
        Opcode::Ping => 1,
        Opcode::Data => 2,
        Opcode::Close => 3,
    };
    let wire_length = u32::try_from(payload.len()).expect("payload exceeds the wire format");
    let mut out = Vec::with_capacity(HEADER_LEN + payload.len());
    out.extend_from_slice(&MAGIC.to_be_bytes());
    out.push(version);
    out.push(op_byte);
    out.extend_from_slice(&wire_length.to_be_bytes());
    out.extend_from_slice(payload);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_multiple_concatenated_frames_zero_copy() {
        let mut wire = encode_frame(1, Opcode::Data, b"hello-rust");
        wire.extend_from_slice(&encode_frame(1, Opcode::Ping, b""));

        let (f1, rest) = parse_frame(&wire).expect("frame 1");
        assert_eq!(f1.opcode, Opcode::Data);
        assert_eq!(f1.payload, b"hello-rust");
        // Verify zero-copy: payload pointer lies directly inside `wire`!
        assert_eq!(f1.payload.as_ptr(), wire[HEADER_LEN..].as_ptr());

        let (f2, tail) = parse_frame(rest).expect("frame 2");
        assert_eq!(f2.opcode, Opcode::Ping);
        assert!(f2.payload.is_empty());
        assert!(tail.is_empty());
    }

    #[test]
    fn rejects_truncated_or_corrupt_frames() {
        assert_eq!(parse_frame(&[0xCA, 0xFE]), Err(ParseError::TooShort));
        assert_eq!(
            parse_frame(&[0x00, 0x00, 1, 1, 0, 0, 0, 0]),
            Err(ParseError::InvalidMagic(0))
        );
        assert_eq!(
            parse_frame(&[0xCA, 0xFE, 1, 99, 0, 0, 0, 0]),
            Err(ParseError::UnknownOpcode(99))
        );
        assert_eq!(
            parse_frame(&[0xCA, 0xFE, 1, 2, 0, 0, 0, 10, b'a', b'b']),
            Err(ParseError::IncompletePayload {
                expected: 10,
                actual: 2
            })
        );
    }
}
