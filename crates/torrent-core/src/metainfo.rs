//! Parsing of `.torrent` metainfo files (BitTorrent v1).

use std::collections::BTreeMap;
use std::fmt;

use crate::bencode::{self, Value};
use crate::sha1::sha1;
use crate::types::InfoHash;

/// Parsed BitTorrent v1 metainfo.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Metainfo {
    /// SHA-1 of the original bencoded `info` dictionary.
    pub info_hash: InfoHash,
    /// Raw `info.name`. Kept as bytes because torrents are not always UTF-8.
    pub name: Vec<u8>,
    pub piece_length: u64,
    /// SHA-1 hash of every piece.
    pub pieces: Vec<[u8; 20]>,
    /// Files in torrent order with their byte offsets in the piece stream.
    pub files: Vec<FileEntry>,
    pub total_length: u64,
    pub announce: Option<String>,
    pub announce_list: Vec<Vec<String>>,
    pub private: bool,
    pub comment: Option<Vec<u8>>,
    pub created_by: Option<Vec<u8>>,
    pub creation_date: Option<i64>,
    pub encoding: Option<Vec<u8>>,
}

/// One file inside a torrent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileEntry {
    pub length: u64,
    /// Offset of the file in the concatenated torrent byte stream.
    pub offset: u64,
    /// Full path relative to the download directory.
    ///
    /// Multi-file torrents include the root `info.name` as the first component;
    /// single-file torrents contain only the file name.
    pub path: Vec<Vec<u8>>,
}

/// Metainfo parsing error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    Bencode(bencode::Error),
    Invalid(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bencode(error) => write!(f, "invalid bencode: {error}"),
            Self::Invalid(message) => write!(f, "invalid metainfo: {message}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Bencode(error) => Some(error),
            Self::Invalid(_) => None,
        }
    }
}

impl From<bencode::Error> for Error {
    fn from(error: bencode::Error) -> Self {
        Self::Bencode(error)
    }
}

impl Metainfo {
    /// Parses a `.torrent` file and computes its v1 info-hash.
    pub fn parse(input: &[u8]) -> Result<Self, Error> {
        let root_value = bencode::decode(input)?;
        let root = root_value
            .as_dict()
            .ok_or_else(|| invalid("top-level value is not a dictionary"))?;

        let info = root
            .get(b"info".as_slice())
            .ok_or_else(|| invalid("missing `info` dictionary"))?
            .as_dict()
            .ok_or_else(|| invalid("`info` is not a dictionary"))?;

        if !info.contains_key(b"pieces".as_slice()) && info.contains_key(b"meta version".as_slice())
        {
            return Err(invalid("v2-only torrents are not supported yet"));
        }

        let info_raw = bencode::top_level_raw_value(input, b"info")?
            .ok_or_else(|| invalid("missing `info` dictionary"))?;
        let info_hash = InfoHash::from_bytes(sha1(info_raw));

        let name = required_bytes(info, b"name", "info.name")?.to_vec();
        validate_path_component(&name, "info.name")?;

        let piece_length = required_int(info, b"piece length", "info.piece length")?;
        if piece_length <= 0 {
            return Err(invalid("`info.piece length` must be positive"));
        }
        let piece_length = piece_length as u64;

        let pieces_bytes = required_bytes(info, b"pieces", "info.pieces")?;
        if pieces_bytes.len() % 20 != 0 {
            return Err(invalid("`info.pieces` length must be a multiple of 20"));
        }
        let pieces: Vec<[u8; 20]> = pieces_bytes.as_chunks::<20>().0.to_vec();

        let has_length = info.contains_key(b"length".as_slice());
        let has_files = info.contains_key(b"files".as_slice());
        let (files, total_length) = match (has_length, has_files) {
            (true, true) => {
                return Err(invalid(
                    "`info` must contain either `length` or `files`, not both",
                ));
            }
            (true, false) => {
                let length = required_non_negative_int(info, b"length", "info.length")?;
                let files = vec![FileEntry {
                    length,
                    offset: 0,
                    path: vec![name.clone()],
                }];
                (files, length)
            }
            (false, true) => parse_files(info, &name)?,
            (false, false) => {
                return Err(invalid("`info` must contain either `length` or `files`"));
            }
        };

        let expected_pieces = total_length.div_ceil(piece_length);
        if pieces.len() as u64 != expected_pieces {
            return Err(invalid(format!(
                "`info.pieces` contains {} hashes, but {total_length} bytes with piece length {piece_length} need {expected_pieces}",
                pieces.len()
            )));
        }

        let private = match info.get(b"private".as_slice()) {
            None => false,
            Some(value) => match value.as_int() {
                Some(0) => false,
                Some(1) => true,
                _ => return Err(invalid("`info.private` must be 0 or 1")),
            },
        };

        let announce = optional_utf8(root, b"announce", "announce")?;
        let announce_list = parse_announce_list(root)?;
        let comment = optional_bytes(root, b"comment", "comment")?;
        let created_by = optional_bytes(root, b"created by", "created by")?;
        let encoding = optional_bytes(root, b"encoding", "encoding")?;
        let creation_date = match root.get(b"creation date".as_slice()) {
            None => None,
            Some(value) => Some(
                value
                    .as_int()
                    .ok_or_else(|| invalid("`creation date` must be an integer"))?,
            ),
        };

        Ok(Self {
            info_hash,
            name,
            piece_length,
            pieces,
            files,
            total_length,
            announce,
            announce_list,
            private,
            comment,
            created_by,
            creation_date,
            encoding,
        })
    }
}

fn parse_files(
    info: &BTreeMap<Vec<u8>, Value>,
    root_name: &[u8],
) -> Result<(Vec<FileEntry>, u64), Error> {
    let files_value = required_value(info, b"files", "info.files")?;
    let list = files_value
        .as_list()
        .ok_or_else(|| invalid("`info.files` must be a list"))?;
    if list.is_empty() {
        return Err(invalid("`info.files` must not be empty"));
    }

    let mut files = Vec::with_capacity(list.len());
    let mut total_length = 0u64;

    for (index, value) in list.iter().enumerate() {
        let dict = value
            .as_dict()
            .ok_or_else(|| invalid(format!("`info.files[{index}]` must be a dictionary")))?;
        let length =
            required_non_negative_int(dict, b"length", &format!("info.files[{index}].length"))?;

        let path_value = required_value(dict, b"path", &format!("info.files[{index}].path"))?;
        let path_list = path_value
            .as_list()
            .ok_or_else(|| invalid(format!("`info.files[{index}].path` must be a list")))?;
        if path_list.is_empty() {
            return Err(invalid(format!(
                "`info.files[{index}].path` must not be empty"
            )));
        }

        let mut path = Vec::with_capacity(path_list.len() + 1);
        path.push(root_name.to_vec());
        for (part_index, part) in path_list.iter().enumerate() {
            let component = part.as_bytes().ok_or_else(|| {
                invalid(format!(
                    "`info.files[{index}].path[{part_index}]` must be a byte string"
                ))
            })?;
            validate_path_component(
                component,
                &format!("info.files[{index}].path[{part_index}]"),
            )?;
            path.push(component.to_vec());
        }

        let offset = total_length;
        total_length = total_length
            .checked_add(length)
            .ok_or_else(|| invalid("total torrent length overflows u64"))?;
        files.push(FileEntry {
            length,
            offset,
            path,
        });
    }

    Ok((files, total_length))
}

fn parse_announce_list(root: &BTreeMap<Vec<u8>, Value>) -> Result<Vec<Vec<String>>, Error> {
    let Some(value) = root.get(b"announce-list".as_slice()) else {
        return Ok(Vec::new());
    };
    let tiers_value = value
        .as_list()
        .ok_or_else(|| invalid("`announce-list` must be a list"))?;

    let mut tiers = Vec::with_capacity(tiers_value.len());
    for (tier_index, tier) in tiers_value.iter().enumerate() {
        let urls = tier
            .as_list()
            .ok_or_else(|| invalid(format!("`announce-list[{tier_index}]` must be a list")))?;
        let mut parsed_urls = Vec::with_capacity(urls.len());
        for (url_index, url) in urls.iter().enumerate() {
            let bytes = url.as_bytes().ok_or_else(|| {
                invalid(format!(
                    "`announce-list[{tier_index}][{url_index}]` must be a byte string"
                ))
            })?;
            let text = std::str::from_utf8(bytes).map_err(|_| {
                invalid(format!(
                    "`announce-list[{tier_index}][{url_index}]` must be valid UTF-8"
                ))
            })?;
            parsed_urls.push(text.to_owned());
        }
        tiers.push(parsed_urls);
    }
    Ok(tiers)
}

fn validate_path_component(component: &[u8], context: &str) -> Result<(), Error> {
    if component.is_empty() {
        return Err(invalid(format!(
            "`{context}` contains an empty path component"
        )));
    }
    if component == b"." || component == b".." {
        return Err(invalid(format!(
            "`{context}` contains a forbidden path component"
        )));
    }
    if component
        .iter()
        .any(|byte| matches!(byte, b'/' | b'\\' | 0))
    {
        return Err(invalid(format!(
            "`{context}` contains a path separator or NUL byte"
        )));
    }
    Ok(())
}

fn required_value<'a>(
    dict: &'a BTreeMap<Vec<u8>, Value>,
    key: &[u8],
    field: &str,
) -> Result<&'a Value, Error> {
    dict.get(key)
        .ok_or_else(|| invalid(format!("missing `{field}`")))
}

fn required_bytes<'a>(
    dict: &'a BTreeMap<Vec<u8>, Value>,
    key: &[u8],
    field: &str,
) -> Result<&'a [u8], Error> {
    required_value(dict, key, field)?
        .as_bytes()
        .ok_or_else(|| invalid(format!("`{field}` must be a byte string")))
}

fn required_int(dict: &BTreeMap<Vec<u8>, Value>, key: &[u8], field: &str) -> Result<i64, Error> {
    required_value(dict, key, field)?
        .as_int()
        .ok_or_else(|| invalid(format!("`{field}` must be an integer")))
}

fn required_non_negative_int(
    dict: &BTreeMap<Vec<u8>, Value>,
    key: &[u8],
    field: &str,
) -> Result<u64, Error> {
    let value = required_int(dict, key, field)?;
    u64::try_from(value).map_err(|_| invalid(format!("`{field}` must not be negative")))
}

fn optional_bytes(
    root: &BTreeMap<Vec<u8>, Value>,
    key: &[u8],
    field: &str,
) -> Result<Option<Vec<u8>>, Error> {
    match root.get(key) {
        None => Ok(None),
        Some(value) => value
            .as_bytes()
            .map(|bytes| Some(bytes.to_vec()))
            .ok_or_else(|| invalid(format!("`{field}` must be a byte string"))),
    }
}

fn optional_utf8(
    root: &BTreeMap<Vec<u8>, Value>,
    key: &[u8],
    field: &str,
) -> Result<Option<String>, Error> {
    match root.get(key) {
        None => Ok(None),
        Some(value) => {
            let bytes = value
                .as_bytes()
                .ok_or_else(|| invalid(format!("`{field}` must be a byte string")))?;
            let text = std::str::from_utf8(bytes)
                .map_err(|_| invalid(format!("`{field}` must be valid UTF-8")))?;
            Ok(Some(text.to_owned()))
        }
    }
}

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bytes(value: &[u8]) -> Value {
        Value::Bytes(value.to_vec())
    }

    fn dict(entries: Vec<(&str, Value)>) -> Value {
        let map = entries
            .into_iter()
            .map(|(key, value)| (key.as_bytes().to_vec(), value))
            .collect();
        Value::Dict(map)
    }

    fn single_file_info() -> Value {
        dict(vec![
            ("length", Value::Int(4)),
            ("name", bytes(b"test.bin")),
            ("piece length", Value::Int(4)),
            ("pieces", bytes(b"01234567890123456789")),
        ])
    }

    fn torrent(info: Value) -> Vec<u8> {
        dict(vec![("info", info)]).encode()
    }

    #[test]
    fn parses_single_file_torrent_and_metadata() {
        let root = dict(vec![
            ("announce", bytes(b"http://tracker.example/announce")),
            (
                "announce-list",
                Value::List(vec![Value::List(vec![
                    bytes(b"http://tracker.example/announce"),
                    bytes(b"udp://tracker.example:80/announce"),
                ])]),
            ),
            ("comment", bytes(b"test comment")),
            ("created by", bytes(b"rust-torrent tests")),
            ("creation date", Value::Int(1_700_000_000)),
            ("info", single_file_info()),
        ]);

        let meta = Metainfo::parse(&root.encode()).unwrap();

        assert_eq!(
            meta.info_hash.to_hex(),
            "08d51296303be3b076be0fb48a4f8e5886b26fb1"
        );
        assert_eq!(meta.name, b"test.bin");
        assert_eq!(meta.piece_length, 4);
        assert_eq!(meta.total_length, 4);
        assert_eq!(meta.pieces, vec![*b"01234567890123456789"]);
        assert_eq!(meta.files.len(), 1);
        assert_eq!(meta.files[0].length, 4);
        assert_eq!(meta.files[0].offset, 0);
        assert_eq!(meta.files[0].path, vec![b"test.bin".to_vec()]);
        assert_eq!(
            meta.announce.as_deref(),
            Some("http://tracker.example/announce")
        );
        assert_eq!(
            meta.announce_list,
            vec![vec![
                "http://tracker.example/announce".to_owned(),
                "udp://tracker.example:80/announce".to_owned(),
            ]]
        );
        assert!(!meta.private);
        assert_eq!(meta.comment, Some(b"test comment".to_vec()));
        assert_eq!(meta.created_by, Some(b"rust-torrent tests".to_vec()));
        assert_eq!(meta.creation_date, Some(1_700_000_000));
        assert_eq!(meta.encoding, None);
    }

    #[test]
    fn parses_multi_file_torrent() {
        let info = dict(vec![
            (
                "files",
                Value::List(vec![
                    dict(vec![
                        ("length", Value::Int(2)),
                        ("path", Value::List(vec![bytes(b"a.txt")])),
                    ]),
                    dict(vec![
                        ("length", Value::Int(3)),
                        ("path", Value::List(vec![bytes(b"dir"), bytes(b"b.bin")])),
                    ]),
                ]),
            ),
            ("name", bytes(b"album")),
            ("piece length", Value::Int(4)),
            (
                "pieces",
                Value::Bytes(b"aaaaaaaaaaaaaaaaaaaabbbbbbbbbbbbbbbbbbbb".to_vec()),
            ),
            ("private", Value::Int(1)),
        ]);

        let meta = Metainfo::parse(&torrent(info)).unwrap();

        assert_eq!(
            meta.info_hash.to_hex(),
            "7414553e067c689d49186955a602893d898f3647"
        );
        assert_eq!(meta.total_length, 5);
        assert_eq!(meta.files.len(), 2);
        assert_eq!(meta.files[0].offset, 0);
        assert_eq!(
            meta.files[0].path,
            vec![b"album".to_vec(), b"a.txt".to_vec()]
        );
        assert_eq!(meta.files[1].offset, 2);
        assert_eq!(
            meta.files[1].path,
            vec![b"album".to_vec(), b"dir".to_vec(), b"b.bin".to_vec()]
        );
        assert_eq!(meta.pieces.len(), 2);
        assert_eq!(meta.pieces[0], [b'a'; 20]);
        assert_eq!(meta.pieces[1], [b'b'; 20]);
        assert!(meta.private);
        assert_eq!(meta.announce, None);
        assert!(meta.announce_list.is_empty());
    }

    #[test]
    fn hashes_original_info_bytes_even_when_keys_are_unsorted() {
        let info_raw =
            b"d4:name8:test.bin6:lengthi4e12:piece lengthi4e6:pieces20:01234567890123456789e";
        let mut input = b"d4:info".to_vec();
        input.extend_from_slice(info_raw);
        input.push(b'e');

        let meta = Metainfo::parse(&input).unwrap();

        assert_eq!(
            meta.info_hash.to_hex(),
            "147c5fc5af1eafc9e1aa05cfd60ee2ed60ef1d77"
        );
        assert_eq!(meta.name, b"test.bin");
    }

    #[test]
    fn preserves_non_utf8_names() {
        let info = dict(vec![
            ("length", Value::Int(4)),
            ("name", Value::Bytes(vec![0xff, 0xfe, 0xfd])),
            ("piece length", Value::Int(4)),
            ("pieces", bytes(b"01234567890123456789")),
        ]);

        let meta = Metainfo::parse(&torrent(info)).unwrap();
        assert_eq!(meta.name, vec![0xff, 0xfe, 0xfd]);
    }

    #[test]
    fn rejects_v2_only_torrents() {
        let info = dict(vec![
            ("file tree", dict(vec![])),
            ("meta version", Value::Int(2)),
            ("name", bytes(b"v2")),
            ("piece length", Value::Int(4)),
        ]);

        let error = Metainfo::parse(&torrent(info)).unwrap_err();
        assert!(error.to_string().contains("v2"));
    }

    #[test]
    fn rejects_unsafe_paths() {
        let info = dict(vec![
            (
                "files",
                Value::List(vec![dict(vec![
                    ("length", Value::Int(1)),
                    ("path", Value::List(vec![bytes(b".."), bytes(b"evil")])),
                ])]),
            ),
            ("name", bytes(b"root")),
            ("piece length", Value::Int(1)),
            ("pieces", Value::Bytes(vec![0u8; 20])),
        ]);

        assert!(Metainfo::parse(&torrent(info)).is_err());
    }

    #[test]
    fn rejects_piece_count_mismatch() {
        let info = dict(vec![
            ("length", Value::Int(4)),
            ("name", bytes(b"test.bin")),
            ("piece length", Value::Int(4)),
            (
                "pieces",
                Value::Bytes(b"0123456789012345678901234567890123456789".to_vec()),
            ),
        ]);

        assert!(Metainfo::parse(&torrent(info)).is_err());
    }

    #[test]
    fn rejects_both_length_and_files() {
        let info = dict(vec![
            (
                "files",
                Value::List(vec![dict(vec![
                    ("length", Value::Int(4)),
                    ("path", Value::List(vec![bytes(b"a.bin")])),
                ])]),
            ),
            ("length", Value::Int(4)),
            ("name", bytes(b"root")),
            ("piece length", Value::Int(4)),
            ("pieces", bytes(b"01234567890123456789")),
        ]);

        assert!(Metainfo::parse(&torrent(info)).is_err());
    }
}
