use std::borrow::Cow;
use std::io;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

#[derive(Clone, Copy, Debug)]
pub struct LangFiles {
    directory: &'static str,
    embedded: Option<&'static [(&'static str, &'static [u8])]>,
}

pub(crate) type Fingerprint = Vec<(PathBuf, Option<SystemTime>, u64)>;

impl LangFiles {
    #[doc(hidden)]
    #[must_use]
    pub const fn __directory(directory: &'static str) -> Self {
        Self {
            directory,
            embedded: None,
        }
    }

    #[doc(hidden)]
    #[must_use]
    pub const fn __embedded(directory: &'static str, files: &'static [(&'static str, &'static [u8])]) -> Self {
        Self {
            directory,
            embedded: Some(files),
        }
    }

    pub(crate) const fn on_disk(self) -> Self {
        Self {
            directory: self.directory,
            embedded: None,
        }
    }

    pub(crate) fn directory(&self) -> &Path {
        Path::new(self.directory)
    }

    pub(crate) const fn reloads(&self) -> bool {
        self.embedded.is_none()
    }

    pub(crate) fn read(&self) -> io::Result<Vec<(String, Cow<'static, [u8]>)>> {
        if let Some(files) = self.embedded {
            return Ok(files
                .iter()
                .map(|(path, bytes)| ((*path).to_owned(), Cow::Borrowed(*bytes)))
                .collect());
        }

        let mut paths = Vec::new();
        collect(self.directory(), "", &mut paths)?;
        paths.sort();
        paths
            .into_iter()
            .map(|relative| {
                let bytes = std::fs::read(self.directory().join(&relative))?;
                Ok((relative, Cow::Owned(bytes)))
            })
            .collect()
    }

    pub(crate) fn fingerprint(&self) -> Fingerprint {
        let mut paths = Vec::new();
        if collect(self.directory(), "", &mut paths).is_err() {
            return Vec::new();
        }
        paths.sort();
        paths
            .into_iter()
            .map(|relative| {
                let path = self.directory().join(relative);
                let metadata = std::fs::metadata(&path).ok();
                let modified = metadata.as_ref().and_then(|metadata| metadata.modified().ok());
                let length = metadata.map_or(0, |metadata| metadata.len());
                (path, modified, length)
            })
            .collect()
    }
}

fn collect(directory: &Path, prefix: &str, paths: &mut Vec<String>) -> io::Result<()> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if name.starts_with('.') {
            continue;
        }

        let relative = if prefix.is_empty() {
            name
        } else {
            format!("{prefix}/{name}")
        };
        if entry.file_type()?.is_dir() {
            collect(&entry.path(), &relative, paths)?;
        } else if relative.ends_with(".json") {
            paths.push(relative);
        }
    }
    Ok(())
}
