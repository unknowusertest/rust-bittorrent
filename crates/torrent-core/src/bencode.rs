//! Bencode encoder and decoder.
//!
//! The decoder accepts dictionaries with arbitrary key order, because real
//! torrent files are not always canonical, but it rejects duplicate keys.
//! Encoding always sorts dictionary keys, as required by the BitTorrent
//! specification.
//!
//! The exact bytes of a dictionary value can be extracted with
//! [`top_level_raw_value`]. This is what the metainfo parser uses for the
//! info-hash: re-encoding the `info` dictionary is not guaranteed to reproduce
//! the original byte sequence.

use std::collections::BTreeMap;
use std::fmt;

/// Maximum nesting depth accepted by the decoder.
///
/// This protects the process from stack exhaustion on hostile input.
pub const MAX_DEPTH: usize = 128;

/// A decoded bencode value.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Int(i64),
    Bytes(Vec<u8>),
    List(Vec<Value>),
    Dict(BTreeMap<Vec<u8>, Value>),
}

impl Value {
    pub fn as_int(&self) -> Option<i64> {
        match self {
            Self::Int(value) => Some(*value),
            _ => None,
        }
    }

    pub fn as_bytes(&self) -> Option<&[u8]> {
        match self {
            Self::Bytes(bytes) => Some(bytes),
            _ => None,
        }
    }

    pub fn as_list(&self) -> Option<&[Value]> {
        match self {
            Self::List(values) => Some(values),
            _ => None,
        }
    }

    pub fn as_dict(&self) -> Option<&BTreeMap<Vec<u8>, Value>> {
        match self {
            Self::Dict(dict) => Some(dict),
            _ => None,
        }
    }

    /// Looks up a key if this value is a dictionary.
    pub fn get(&self, key: &[u8]) -> Option<&Value> {
        self.as_dict()?.get(key)
    }

    /// Encodes this value with sorted dictionary keys.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::new();
        self.encode_into(&mut out);
        out
    }

    fn encode_into(&self, out: &mut Vec<u8>) {
        match self {
            Self::Int(value) => {
                out.push(b'i');
                out.extend_from_slice(value.to_string().as_bytes());
                out.push(b'e');
            }
            Self::Bytes(bytes) => encode_bytes(bytes, out),
            Self::List(values) => {
                out.push(b'l');
                for value in values {
                    value.encode_into(out);
                }
                out.push(b'e');
            }
            Self::Dict(dict) => {
                out.push(b'd');
                for (key, value) in dict {
                    encode_bytes(key, out);
                    value.encode_into(out);
                }
                out.push(b'e');
            }
        }
    }
}

fn encode_bytes(bytes: &[u8], out: &mut Vec<u8>) {
    out.extend_from_slice(bytes.len().to_string().as_bytes());
    out.push(b':');
    out.extend_from_slice(bytes);
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int(value) => write!(f, "{value}"),
            Self::Bytes(_) => f.write_str("<bytes>"),
            Self::List(_) => f.write_str("<list>"),
            Self::Dict(_) => f.write_str("<dict>"),
        }
    }
}

/// A bencode parsing error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    UnexpectedEof {
        offset: usize,
    },
    Invalid {
        offset: usize,
        message: &'static str,
    },
    TrailingData {
        offset: usize,
    },
    DepthLimit {
        offset: usize,
        limit: usize,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnexpectedEof { offset } => {
                write!(f, "unexpected end of input at byte {offset}")
            }
            Self::Invalid { offset, message } => {
                write!(f, "invalid bencode at byte {offset}: {message}")
            }
            Self::TrailingData { offset } => write!(f, "trailing data at byte {offset}"),
            Self::DepthLimit { offset, limit } => {
                write!(f, "nesting depth exceeds {limit} at byte {offset}")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Decodes exactly one bencode value and rejects trailing bytes.
pub fn decode(input: &[u8]) -> Result<Value, Error> {
    let mut decoder = Decoder::new(input);
    let value = decoder.next_value(0)?;
    if decoder.pos != input.len() {
        return Err(Error::TrailingData {
            offset: decoder.pos,
        });
    }
    Ok(value)
}

/// Returns the original encoded bytes of a value inside a top-level dictionary.
///
/// The returned slice points into `input` and is not re-encoded. Returns
/// `Ok(None)` if the key is absent. Non-dictionary top-level values and trailing
/// data are rejected.
pub fn top_level_raw_value<'a>(input: &'a [u8], key: &[u8]) -> Result<Option<&'a [u8]>, Error> {
    let mut decoder = Decoder::new(input);
    match decoder.peek() {
        Some(b'd') => decoder.pos += 1,
        Some(_) => {
            return Err(Error::Invalid {
                offset: 0,
                message: "expected a top-level dictionary",
            });
        }
        None => return Err(Error::UnexpectedEof { offset: 0 }),
    }

    let mut found = None;
    loop {
        match decoder.peek() {
            Some(b'e') => {
                decoder.pos += 1;
                break;
            }
            Some(_) => {
                let key_offset = decoder.pos;
                let entry_key = decoder.read_bytes()?;
                let value_start = decoder.pos;
                decoder.skip_value(1)?;
                let value_end = decoder.pos;

                if entry_key.as_slice() == key {
                    if found.is_some() {
                        return Err(Error::Invalid {
                            offset: key_offset,
                            message: "duplicate dictionary key",
                        });
                    }
                    found = Some(&input[value_start..value_end]);
                }
            }
            None => {
                return Err(Error::UnexpectedEof {
                    offset: input.len(),
                });
            }
        }
    }

    if decoder.pos != input.len() {
        return Err(Error::TrailingData {
            offset: decoder.pos,
        });
    }

    Ok(found)
}

struct Decoder<'a> {
    input: &'a [u8],
    pos: usize,
}

impl<'a> Decoder<'a> {
    fn new(input: &'a [u8]) -> Self {
        Self { input, pos: 0 }
    }

    fn peek(&self) -> Option<u8> {
        self.input.get(self.pos).copied()
    }

    fn next_value(&mut self, depth: usize) -> Result<Value, Error> {
        if depth > MAX_DEPTH {
            return Err(Error::DepthLimit {
                offset: self.pos,
                limit: MAX_DEPTH,
            });
        }

        let offset = self.pos;
        match self.peek() {
            Some(b'i') => self.read_integer().map(Value::Int),
            Some(b'l') => {
                self.pos += 1;
                let mut values = Vec::new();
                loop {
                    match self.peek() {
                        Some(b'e') => {
                            self.pos += 1;
                            break;
                        }
                        Some(_) => values.push(self.next_value(depth + 1)?),
                        None => {
                            return Err(Error::UnexpectedEof {
                                offset: self.input.len(),
                            });
                        }
                    }
                }
                Ok(Value::List(values))
            }
            Some(b'd') => {
                self.pos += 1;
                let mut dict = BTreeMap::new();
                loop {
                    match self.peek() {
                        Some(b'e') => {
                            self.pos += 1;
                            break;
                        }
                        Some(_) => {
                            let key_offset = self.pos;
                            let key = self.read_bytes()?;
                            let value = self.next_value(depth + 1)?;
                            if dict.insert(key, value).is_some() {
                                return Err(Error::Invalid {
                                    offset: key_offset,
                                    message: "duplicate dictionary key",
                                });
                            }
                        }
                        None => {
                            return Err(Error::UnexpectedEof {
                                offset: self.input.len(),
                            });
                        }
                    }
                }
                Ok(Value::Dict(dict))
            }
            Some(b'0'..=b'9') => self.read_bytes().map(Value::Bytes),
            Some(_) => Err(Error::Invalid {
                offset,
                message: "unexpected token",
            }),
            None => Err(Error::UnexpectedEof { offset }),
        }
    }

    fn skip_value(&mut self, depth: usize) -> Result<(), Error> {
        if depth > MAX_DEPTH {
            return Err(Error::DepthLimit {
                offset: self.pos,
                limit: MAX_DEPTH,
            });
        }

        match self.peek() {
            Some(b'i') => {
                self.read_integer()?;
                Ok(())
            }
            Some(b'l') => {
                self.pos += 1;
                loop {
                    match self.peek() {
                        Some(b'e') => {
                            self.pos += 1;
                            return Ok(());
                        }
                        Some(_) => self.skip_value(depth + 1)?,
                        None => {
                            return Err(Error::UnexpectedEof {
                                offset: self.input.len(),
                            });
                        }
                    }
                }
            }
            Some(b'd') => {
                self.pos += 1;
                loop {
                    match self.peek() {
                        Some(b'e') => {
                            self.pos += 1;
                            return Ok(());
                        }
                        Some(_) => {
                            self.skip_bytes()?;
                            self.skip_value(depth + 1)?;
                        }
                        None => {
                            return Err(Error::UnexpectedEof {
                                offset: self.input.len(),
                            });
                        }
                    }
                }
            }
            Some(b'0'..=b'9') => self.skip_bytes(),
            Some(_) => Err(Error::Invalid {
                offset: self.pos,
                message: "unexpected token",
            }),
            None => Err(Error::UnexpectedEof {
                offset: self.input.len(),
            }),
        }
    }

    fn read_integer(&mut self) -> Result<i64, Error> {
        let start = self.pos;
        self.pos += 1;

        let body_start = self.pos;
        let Some(relative_end) = self.input[self.pos..].iter().position(|&b| b == b'e') else {
            return Err(Error::UnexpectedEof {
                offset: self.input.len(),
            });
        };
        let body_end = self.pos + relative_end;
        let body = &self.input[body_start..body_end];
        self.pos = body_end + 1;

        let (negative, digits) = match body.first() {
            Some(b'-') => (true, &body[1..]),
            _ => (false, body),
        };

        if digits.is_empty() {
            return Err(Error::Invalid {
                offset: start,
                message: "empty integer",
            });
        }
        if !digits.iter().all(|byte| byte.is_ascii_digit()) {
            return Err(Error::Invalid {
                offset: start,
                message: "integer contains a non-digit",
            });
        }
        if digits.len() > 1 && digits[0] == b'0' {
            return Err(Error::Invalid {
                offset: start,
                message: "integer has a leading zero",
            });
        }
        if negative && digits == b"0" {
            return Err(Error::Invalid {
                offset: start,
                message: "negative zero",
            });
        }

        let text = std::str::from_utf8(body).map_err(|_| Error::Invalid {
            offset: start,
            message: "invalid integer encoding",
        })?;
        text.parse::<i64>().map_err(|_| Error::Invalid {
            offset: start,
            message: "integer is out of range",
        })
    }

    fn read_bytes(&mut self) -> Result<Vec<u8>, Error> {
        let length = self.read_bytes_length()?;
        let end = self.checked_end(length)?;
        let bytes = self.input[self.pos..end].to_vec();
        self.pos = end;
        Ok(bytes)
    }

    fn skip_bytes(&mut self) -> Result<(), Error> {
        let length = self.read_bytes_length()?;
        let end = self.checked_end(length)?;
        self.pos = end;
        Ok(())
    }

    fn checked_end(&self, length: usize) -> Result<usize, Error> {
        self.pos
            .checked_add(length)
            .filter(|&end| end <= self.input.len())
            .ok_or(Error::UnexpectedEof {
                offset: self.input.len(),
            })
    }

    /// Reads `<decimal length>:` and advances to the first data byte.
    fn read_bytes_length(&mut self) -> Result<usize, Error> {
        let start = self.pos;
        let rest = &self.input[start..];

        match rest.first() {
            Some(byte) if byte.is_ascii_digit() => {}
            Some(_) => {
                return Err(Error::Invalid {
                    offset: start,
                    message: "expected a byte-string length",
                });
            }
            None => {
                return Err(Error::UnexpectedEof {
                    offset: self.input.len(),
                });
            }
        }

        let Some(relative_colon) = rest.iter().position(|&b| b == b':') else {
            return Err(Error::UnexpectedEof {
                offset: self.input.len(),
            });
        };
        let digits = &rest[..relative_colon];
        if !digits.iter().all(|byte| byte.is_ascii_digit()) {
            return Err(Error::Invalid {
                offset: start,
                message: "byte-string length contains a non-digit",
            });
        }
        if digits.len() > 1 && digits[0] == b'0' {
            return Err(Error::Invalid {
                offset: start,
                message: "byte-string length has a leading zero",
            });
        }

        let length = std::str::from_utf8(digits)
            .ok()
            .and_then(|text| text.parse::<usize>().ok())
            .ok_or(Error::Invalid {
                offset: start,
                message: "byte-string length is out of range",
            })?;

        self.pos = start + relative_colon + 1;
        Ok(length)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_scalars_and_collections() {
        assert_eq!(decode(b"i42e").unwrap(), Value::Int(42));
        assert_eq!(decode(b"i-42e").unwrap(), Value::Int(-42));
        assert_eq!(decode(b"4:spam").unwrap(), Value::Bytes(b"spam".to_vec()));
        assert_eq!(
            decode(b"l4:spam4:eggse").unwrap(),
            Value::List(vec![
                Value::Bytes(b"spam".to_vec()),
                Value::Bytes(b"eggs".to_vec()),
            ])
        );

        let dict = decode(b"d3:cow3:moo4:spam4:eggse").unwrap();
        assert_eq!(
            dict.get(b"cow").and_then(Value::as_bytes),
            Some(&b"moo"[..])
        );
        assert_eq!(
            dict.get(b"spam").and_then(Value::as_bytes),
            Some(&b"eggs"[..])
        );
    }

    #[test]
    fn round_trips_canonical_value() {
        let input = b"d3:cow3:moo4:spam4:eggse";
        let value = decode(input).unwrap();
        assert_eq!(value.encode(), input);
    }

    #[test]
    fn encodes_dictionary_keys_in_sorted_order() {
        let value = decode(b"d4:spam4:eggs1:bi2e1:ai1ee").unwrap();
        assert_eq!(value.encode(), b"d1:ai1e1:bi2e4:spam4:eggse");
    }

    #[test]
    fn rejects_invalid_input() {
        assert!(matches!(decode(b""), Err(Error::UnexpectedEof { .. })));
        assert!(matches!(decode(b"i-0e"), Err(Error::Invalid { .. })));
        assert!(matches!(decode(b"i01e"), Err(Error::Invalid { .. })));
        assert!(matches!(decode(b"i+1e"), Err(Error::Invalid { .. })));
        assert!(matches!(decode(b"i1"), Err(Error::UnexpectedEof { .. })));
        assert!(matches!(decode(b"3:ab"), Err(Error::UnexpectedEof { .. })));
        assert!(matches!(
            decode(b"4:abcdx"),
            Err(Error::TrailingData { .. })
        ));
        assert!(matches!(
            decode(b"i9223372036854775808e"),
            Err(Error::Invalid { .. })
        ));
        assert!(matches!(
            decode(b"d1:ai1e1:ai2ee"),
            Err(Error::Invalid { .. })
        ));
    }

    #[test]
    fn rejects_excessive_nesting() {
        let depth = MAX_DEPTH + 2;
        let mut input = vec![b'l'; depth];
        input.extend_from_slice(b"i1e");
        input.extend(std::iter::repeat_n(b'e', depth));

        assert!(matches!(decode(&input), Err(Error::DepthLimit { .. })));
    }

    #[test]
    fn extracts_raw_top_level_value_without_reencoding() {
        let info = b"d4:name4:test6:lengthi4e12:piece lengthi4e6:pieces20:aaaaaaaaaaaaaaaaaaaae";
        let mut input = Vec::new();
        input.extend_from_slice(b"d8:announce4:test4:info");
        input.extend_from_slice(info);
        input.extend_from_slice(b"5:otheri7ee");

        let raw = top_level_raw_value(&input, b"info").unwrap().unwrap();
        assert_eq!(raw, info);
        assert!(top_level_raw_value(&input, b"missing").unwrap().is_none());
    }

    #[test]
    fn raw_lookup_rejects_bad_input() {
        assert!(top_level_raw_value(b"i1e", b"info").is_err());
        assert!(top_level_raw_value(b"d4:infoi1ee4:x", b"info").is_err());
        assert!(matches!(
            top_level_raw_value(b"d4:infoi1e4:infoi2ee", b"info"),
            Err(Error::Invalid { .. })
        ));
    }
}
