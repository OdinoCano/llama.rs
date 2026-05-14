use std::path::PathBuf;

#[allow(dead_code)]
pub struct LlamaFile {
    path: PathBuf,
    size: usize,
    file_id: i32,
    use_direct_io: bool,
}

impl LlamaFile {
    pub fn new(path: &str, _mode: &str, use_direct_io: bool) -> Self {
        let path = PathBuf::from(path);
        let size = std::fs::metadata(&path).map(|m| m.len() as usize).unwrap_or(0);
        
        Self {
            path,
            size,
            file_id: 0,
            use_direct_io,
        }
    }

    pub fn from_stdin() -> Self {
        Self {
            path: PathBuf::from("<stdin>"),
            size: 0,
            file_id: 0,
            use_direct_io: false,
        }
    }

    pub fn tell(&self) -> usize {
        0
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn file_id(&self) -> i32 {
        self.file_id
    }

    pub fn seek(&mut self, _offset: usize, _whence: i32) {}

    pub fn read_raw(&mut self, len: usize) -> Vec<u8> {
        vec![0; len]
    }

    pub fn read_raw_unsafe(&mut self, len: usize) -> Vec<u8> {
        vec![0; len]
    }

    pub fn read_aligned_chunk(&mut self, size: usize) -> Vec<u8> {
        vec![0; size]
    }

    pub fn read_u32(&mut self) -> u32 {
        0
    }

    pub fn write_raw(&self, _data: &[u8]) {}

    pub fn write_u32(&self, _val: u32) {}

    pub fn read_alignment(&self) -> usize {
        4096
    }

    pub fn has_direct_io(&self) -> bool {
        self.use_direct_io
    }
}

pub struct LlamaMmap {
    size: usize,
    addr: usize,
}

impl LlamaMmap {
    pub fn new(file: &LlamaFile, _prefetch: usize, _numa: bool) -> Self {
        Self {
            size: file.size(),
            addr: 0,
        }
    }

    pub fn size(&self) -> usize {
        self.size
    }

    pub fn addr(&self) -> *mut std::ffi::c_void {
        self.addr as *mut std::ffi::c_void
    }

    pub fn unmap_fragment(&mut self, _first: usize, _last: usize) {}

    pub const SUPPORTED: bool = true;
}

#[allow(dead_code)]
pub struct LlamaMlock {
    addr: usize,
    size: usize,
}

impl LlamaMlock {
    pub fn new() -> Self {
        Self { addr: 0, size: 0 }
    }

    pub fn grow_to(&mut self, _size: usize) {}
    pub fn init(&mut self, _ptr: *mut std::ffi::c_void, _size: usize) {}
}

impl Default for LlamaMlock {
    fn default() -> Self {
        Self::new()
    }
}

pub type LlamaFiles = Vec<LlamaFile>;
pub type LlamaMmaps = Vec<LlamaMmap>;
pub type LlamaMlocks = Vec<LlamaMlock>;