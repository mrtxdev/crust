use std::io::ErrorKind::InvalidInput;
use std::path::Path;
pub struct Header {
    pub file_name: [u8; 100],
    pub size: u64,
}

impl Header {
    pub fn new(path: &Path) -> Result<Header, std::io::Error> {
        let size = path.metadata()?.len();
        let mut metadata = [0u8; 100];
        let path_to_str = path
            .to_str()
            .ok_or(std::io::Error::new(InvalidInput, "falha ao converter"))?;

        let path_size = path_to_str.len();

        if path_size > 100 {
            return Err(std::io::Error::new(InvalidInput, "Tamanho antecede"));
        }
        let path_to_byte = path_to_str.as_bytes();
        let mut target: &mut [u8] = &mut metadata[0..path_size];

        target.copy_from_slice(path_to_byte);
        Ok(Header {
            file_name: metadata,
            size,
        })
    }
    pub fn get_file_name(&self) -> [u8; 100] {
        self.file_name
    }

    pub fn get_size(&self) -> u64 {
        self.size
    }

    pub fn set_file_name(&mut self, path: &Path) -> Result<(), std::io::Error> {
        let mut metadata = [0u8; 100];
        let path_to_str = path
            .to_str()
            .ok_or(std::io::Error::new(InvalidInput, "falha ao converter"))?;

        let path_size = path_to_str.len();

        if path_size > 100 {
            return Err(std::io::Error::new(InvalidInput, "Tamanho antecede"));
        }

        let path_to_byte = path_to_str.as_bytes();
        metadata[0..path_size].copy_from_slice(path_to_byte);
        self.file_name = metadata;
        Ok(())
    }

    pub fn set_size(&mut self, size: u64) {
        self.size = size;
    }
}
