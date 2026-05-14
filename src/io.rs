pub trait LlamaIoWriteI {
    fn write(&mut self, src: &[u8]) -> std::io::Result<usize>;
    fn write_tensor(&mut self, _tensor: &dyn std::any::Any, _offset: usize, _size: usize) -> std::io::Result<usize> {
        Ok(0)
    }
    fn n_bytes(&self) -> usize;
    fn write_string(&mut self, s: &str) -> std::io::Result<()> {
        let len = s.len() as u32;
        self.write(&len.to_le_bytes())?;
        self.write(s.as_bytes())?;
        Ok(())
    }
}

pub trait LlamaIoReadI {
    fn read(&mut self, size: usize) -> std::io::Result<Vec<u8>>;
    fn read_to(&mut self, dst: &mut [u8]) -> std::io::Result<()>;
    fn n_bytes(&self) -> usize;
    fn read_string(&mut self) -> std::io::Result<String> {
        let mut len_bytes = [0u8; 4];
        self.read_to(&mut len_bytes)?;
        let len = u32::from_le_bytes(len_bytes) as usize;
        let data = self.read(len)?;
        Ok(String::from_utf8_lossy(&data).to_string())
    }
}

pub struct LlamaIoWriteVec {
    data: Vec<u8>,
}

impl LlamaIoWriteVec {
    pub fn new() -> Self {
        Self { data: Vec::new() }
    }
}

impl LlamaIoWriteI for LlamaIoWriteVec {
    fn write(&mut self, src: &[u8]) -> std::io::Result<usize> {
        self.data.extend_from_slice(src);
        Ok(src.len())
    }

    fn n_bytes(&self) -> usize {
        self.data.len()
    }
}

impl Default for LlamaIoWriteVec {
    fn default() -> Self {
        Self::new()
    }
}