//! Puzzle input loading from the shared AoC input tree.

use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Resolves the default AoC root directory based on OS.
pub fn default_aoc_root() -> PathBuf {
    if cfg!(target_os = "linux") {
        let home = env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        home.join("Devs").join("AoC")
    } else {
        PathBuf::from(r"d:\YandexDisk\Devs\AoC")
    }
}

/// Loads Advent of Code input files from disk.
#[derive(Debug, Clone)]
pub struct FileLoader {
    /// Root directory containing `AoCInput/`.
    root: PathBuf,
}

impl Default for FileLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl FileLoader {
    /// Creates a loader using the OS-specific default root.
    pub fn new() -> Self {
        Self {
            root: default_aoc_root(),
        }
    }

    /// Creates a loader with a custom root path.
    pub fn with_root(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    /// Returns the configured root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Builds the absolute path to a day input file.
    pub fn input_path(&self, year: u32, day: u32) -> PathBuf {
        self.root
            .join("AoCInput")
            .join(year.to_string())
            .join(format!("day{day:02}.txt"))
    }

    /// Reads and trims the puzzle input for the given year/day.
    ///
    /// Normalizes Windows CRLF to `\n` so `aoc-parse` line patterns match cleanly.
    pub fn load_input(&self, year: u32, day: u32) -> io::Result<String> {
        let path = self.input_path(year, day);
        let text = fs::read_to_string(&path).map_err(|err| {
            io::Error::new(
                err.kind(),
                format!("Input file not found: {} ({err})", path.display()),
            )
        })?;
        Ok(text
            .replace("\r\n", "\n")
            .replace('\r', "\n")
            .trim()
            .to_string())
    }
}
