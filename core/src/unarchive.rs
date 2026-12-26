use std::io::{self, ErrorKind, Read};

pub struct ExtractedEntry {
    pub file_name: String,
    pub data: Vec<u8>,
}

fn read_header_block<R: Read>(reader: &mut R) -> io::Result<Option<[u8; 512]>> {
    let mut header_buf = [0u8; 512];
    let mut read_total = 0;

    while read_total < 512 {
        match reader.read(&mut header_buf[read_total..])? {
            0 if read_total == 0 => return Ok(None),
            0 => {
                return Err(io::Error::new(
                    ErrorKind::UnexpectedEof,
                    "Cabeçalho de 512 bytes incompleto no arquivo .cst.",
                ));
            }
            n => read_total += n,
        }
    }

    Ok(Some(header_buf))
}

pub fn unarchive_next<R: Read>(reader: &mut R) -> io::Result<Option<ExtractedEntry>> {
    let Some(header_buf) = read_header_block(reader)? else {
        return Ok(None);
    };

    let name_slice = &header_buf[0..100];
    let name_end = name_slice.iter().position(|&b| b == 0).unwrap_or(100);
    let file_name = String::from_utf8_lossy(&name_slice[..name_end]).into_owned();

    let mut size_bytes = [0u8; 8];
    size_bytes.copy_from_slice(&header_buf[100..108]);
    let mut remaining: u64 = u64::from_le_bytes(size_bytes);

    let mut data = Vec::with_capacity(remaining.min(1024 * 1024) as usize);
    let mut block_buf = [0u8; 512];

    while remaining > 0 {
        reader.read_exact(&mut block_buf)?;
        let to_take = remaining.min(512) as usize;
        data.extend_from_slice(&block_buf[..to_take]);
        remaining -= to_take as u64;
    }

    Ok(Some(ExtractedEntry { file_name, data }))
}

pub fn unarchive_all<R: Read>(reader: &mut R) -> io::Result<Vec<ExtractedEntry>> {
    let mut entries = Vec::new();

    while let Some(entry) = unarchive_next(reader)? {
        entries.push(entry);
    }

    Ok(entries)
}
