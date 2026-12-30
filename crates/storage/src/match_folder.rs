use std::{
    fs::{self, File},
    io::{self, Write},
    path::{Path, PathBuf},
};

use domain::{Listing, Match, MatchStorage, StorageError, Unreadable, UnreadableReason};

use crate::match_file;

/// A folder with one file per Match, named after its ID.
pub struct MatchFolder(PathBuf);

impl MatchFolder {
    /// The folder is created when first used.
    pub fn new(path: PathBuf) -> Self {
        Self(path)
    }

    fn list_files(&self) -> io::Result<Listing> {
        fs::create_dir_all(&self.0)?;
        let mut listing = Listing::default();
        for file in fs::read_dir(&self.0)? {
            let path = file?.path();
            // Anything else is a write that was interrupted
            if path.extension().is_none_or(|extension| extension != "json") {
                continue;
            }
            let name = path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into_owned();
            match read(&path, &name) {
                Ok(found) => listing.matches.push(found),
                Err(reason) => listing.unreadable.push(Unreadable { name, reason }),
            }
        }
        Ok(listing)
    }

    /// Writes beside the file, then renames: the file is always the old or the new version.
    fn write_file(&self, name: &str, content: &[u8]) -> io::Result<()> {
        fs::create_dir_all(&self.0)?;
        let temporary = self.0.join(format!("{name}.tmp"));
        let mut file = File::create(&temporary)?;
        file.write_all(content)?;
        file.sync_all()?;
        fs::rename(&temporary, self.0.join(format!("{name}.json")))?;
        // So that the new name survives a power cut too
        File::open(&self.0)?.sync_all()
    }
}

fn read(path: &Path, name: &str) -> Result<Match, UnreadableReason> {
    let file = fs::read(path).map_err(|_| UnreadableReason::Damaged)?;
    let found = match_file::read(&file)?;
    // Otherwise the next save would create a second file
    if found.id().to_string() == name {
        Ok(found)
    } else {
        Err(UnreadableReason::Damaged)
    }
}

impl MatchStorage for MatchFolder {
    fn delete(&self, name: &str) -> Result<(), StorageError> {
        match fs::remove_file(self.0.join(format!("{name}.json"))) {
            // Never saved, or already deleted
            Err(error) if error.kind() != io::ErrorKind::NotFound => {
                Err(StorageError(error.to_string()))
            }
            _ => Ok(()),
        }
    }

    fn list(&self) -> Result<Listing, StorageError> {
        self.list_files()
            .map_err(|error| StorageError(error.to_string()))
    }

    fn save(&self, saved: &Match) -> Result<(), StorageError> {
        let content = match_file::write(saved).map_err(|error| StorageError(error.to_string()))?;
        let written = self.write_file(&saved.id().to_string(), &content);
        written.map_err(|error| StorageError(error.to_string()))
    }
}
