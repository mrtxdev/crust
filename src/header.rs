use std::io::ErrorKind::InvalidInput;
use std::path::Path;
struct Header {
    file_name: [u8; 100],
    size: u64,
}

impl Header {
    fn new(path: &Path) -> Result<Header, std::io::Error> {
        let size = path.metadata()?.len();
        let mut metadata = [0u8; 100];
        let path_to_str = path
            .to_str()
            .ok_or(std::io::Error::new(InvalidInput, "falha ao converter"))?;

        unimplemented!()
    }
}
