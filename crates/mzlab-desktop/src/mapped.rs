//! Read-only memory map of a file picked by the user. `unsafe` lives here and in `mapped_guard.rs` (the guard of a file that shrinks).

use std::fs::File;
use std::path::Path;

use memmap2::Mmap;

pub struct Mapped {
    // declared before `map`: the guard is released first, then the pages are unmapped
    #[cfg(unix)]
    guard: Option<crate::mapped_guard::Guard>,
    map: Option<Mmap>,
    name: String,
}

impl Mapped {
    /// Maps the file. An empty file has no map (mapping zero bytes fails on some systems).
    pub fn open(path: &Path) -> std::io::Result<Mapped> {
        let file = File::open(path)?;
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        if file.metadata()?.len() == 0 {
            return Ok(Mapped {
                #[cfg(unix)]
                guard: None,
                map: None,
                name,
            });
        }
        // SAFETY: the map is read-only and lives as long as the parse of one file. If another program truncates the file meanwhile, or its
        // disk goes away, the read faults: on Unix `mapped_guard` turns the fault into zero bytes and `check` into an error.
        let map = unsafe { Mmap::map(&file)? };
        Ok(Mapped {
            #[cfg(unix)]
            guard: crate::mapped_guard::watch(map.as_ptr(), map.len()),
            map: Some(map),
            name,
        })
    }

    pub fn bytes(&self) -> &[u8] {
        self.map.as_deref().unwrap_or(&[])
    }

    /// `err.file.gone` once a read of this map found the file shorter than when it was opened, or its disk gone: bytes read from it since
    /// may be zeros, so every result computed from them is refused. Call it AFTER the bytes were used.
    #[inline]
    pub fn check(&self) -> mzlab_core::Result<()> {
        #[cfg(unix)]
        if self.guard.as_ref().is_some_and(|g| g.gone()) {
            return Err(mzlab_core::Error::new("err.file.gone").with("name", &self.name));
        }
        Ok(())
    }
}

/// A reader of a maker's file (`Lettore`) kept between two requests of the page. The engine is behind one `Mutex`: the reader is only ever used by the
/// thread that holds it.
pub struct Held(pub Box<dyn mzlab_core::readers::Reader>);

// SAFETY: a `Lettore` is not `Send` only because the trait does not say so (the site's readers read through JavaScript). Here every member is a
// `MapAt` (an `Arc<Mapped>`, which is `Send + Sync`), the reader is created in this crate and never cloned or shared, and it is used only under the
// engine's `Mutex`: moving the whole value to another thread leaves no other handle to anything inside it.
unsafe impl Send for Held {}
