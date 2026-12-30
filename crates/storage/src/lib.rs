//! Keeps Matches in JSON files, one per Match. See `docs/adr/0001-matches-as-json-files.md`.

mod envelope;
mod match_file;
mod match_folder;

pub use match_folder::MatchFolder;
