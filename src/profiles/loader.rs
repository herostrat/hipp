use super::catalog::Catalog;
use cap_fs_ext::{DirExt, FollowSymlinks, OpenOptionsFollowExt};
#[cfg(unix)]
use cap_std::fs::OpenOptionsExt;
use cap_std::fs::{Dir, OpenOptions};
use cap_std::{ambient_authority, fs::DirEntry};
use std::io::{self, Read};
use std::path::{Path, PathBuf};

const MAX_LAYER_BYTES: u64 = 1024 * 1024;
const MAX_CATALOG_BYTES: u64 = 8 * MAX_LAYER_BYTES;
const MAX_LAYERS: usize = 256;
const MAX_ENTRIES: usize = 4096;

mod bundled {
    include!(concat!(env!("OUT_DIR"), "/bundled_layers.rs"));
}

pub(super) fn load(path: &Path) -> Result<Catalog, String> {
    let dir = open_root(path).map_err(|error| at(path, error))?;
    let mut files = CatalogFiles {
        documents: Vec::new(),
        remaining_bytes: MAX_CATALOG_BYTES,
        remaining_entries: MAX_ENTRIES,
    };
    files.collect(&dir, path, true)?;
    Catalog::parse_named(files.documents).map_err(|error| at(path, error))
}

pub(super) fn load_bundled() -> Result<Catalog, String> {
    Catalog::parse_named(
        bundled::LAYERS
            .iter()
            .map(|(source, document)| ((*source).to_owned(), *document)),
    )
}

fn open_root(path: &Path) -> io::Result<Dir> {
    let Some(name) = path.file_name() else {
        return Dir::open_ambient_dir(path, ambient_authority());
    };
    let parent = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    Dir::open_ambient_dir(parent, ambient_authority())?.open_dir_nofollow(name)
}

struct CatalogFiles {
    documents: Vec<(String, String)>,
    remaining_bytes: u64,
    remaining_entries: usize,
}

impl CatalogFiles {
    fn collect(&mut self, dir: &Dir, path: &Path, allow_subdirs: bool) -> Result<(), String> {
        for (name, entry) in self.entries(dir, path)? {
            let entry_path = path.join(&name);
            let kind = entry.file_type().map_err(|error| at(&entry_path, error))?;
            if kind.is_symlink() {
                return Err(at(
                    &entry_path,
                    "symbolic links are not allowed in a catalog",
                ));
            }
            if name.extension().is_some_and(|ext| ext == "json") {
                if !kind.is_file() {
                    return Err(at(&entry_path, "layer must be a regular file"));
                }
                self.read_layer(dir, &name, &entry_path)?;
            } else if allow_subdirs && kind.is_dir() {
                let subdir = dir
                    .open_dir_nofollow(&name)
                    .map_err(|error| at(&entry_path, error))?;
                self.collect(&subdir, &entry_path, false)?;
            }
        }
        Ok(())
    }

    fn entries(&mut self, dir: &Dir, path: &Path) -> Result<Vec<(PathBuf, DirEntry)>, String> {
        let entries = dir.entries().map_err(|error| at(path, error))?;
        let mut sorted = Vec::new();
        for entry in entries {
            if self.remaining_entries == 0 {
                return Err(at(
                    path,
                    format!("more than {MAX_ENTRIES} directory entries"),
                ));
            }
            self.remaining_entries -= 1;
            let entry = entry.map_err(|error| at(path, error))?;
            sorted.push((PathBuf::from(entry.file_name()), entry));
        }
        sorted.sort_unstable_by(|(left, _), (right, _)| left.cmp(right));
        Ok(sorted)
    }

    fn read_layer(&mut self, dir: &Dir, name: &Path, path: &Path) -> Result<(), String> {
        if self.documents.len() == MAX_LAYERS {
            return Err(at(path, format!("more than {MAX_LAYERS} catalog layers")));
        }
        let mut options = OpenOptions::new();
        options.read(true).follow(FollowSymlinks::No);
        // A FIFO swapped in before open must not block while we recheck the file type.
        #[cfg(unix)]
        options.custom_flags(libc::O_NONBLOCK);
        let file = dir
            .open_with(name, &options)
            .map_err(|error| at(path, error))?;
        let metadata = file.metadata().map_err(|error| at(path, error))?;
        if !metadata.is_file() {
            return Err(at(path, "layer must be a regular file"));
        }
        let limit = MAX_LAYER_BYTES.min(self.remaining_bytes);
        let too_large = || at(path, format!("layer exceeds the {limit}-byte limit"));
        if metadata.len() > limit {
            return Err(too_large());
        }
        let mut contents = String::new();
        file.take(limit + 1)
            .read_to_string(&mut contents)
            .map_err(|error| at(path, error))?;
        let length = contents.len() as u64;
        if length > limit {
            return Err(too_large());
        }
        self.remaining_bytes -= length;
        self.documents.push((path.display().to_string(), contents));
        Ok(())
    }
}

fn at(path: &Path, error: impl std::fmt::Display) -> String {
    format!("{}: {error}", path.display())
}
