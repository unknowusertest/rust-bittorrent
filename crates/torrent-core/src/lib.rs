//! Core BitTorrent v1 engine for the `rust-torrent` client.

pub mod bencode;
pub mod metainfo;
mod sha1;
pub mod types;

pub use metainfo::{FileEntry, Metainfo};
pub use types::InfoHash;
