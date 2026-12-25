use std::io::{Read, Write};

pub fn unarchive<R: Read, W: Write>(reader: &mut R, writer: &mut W) -> std::io::Result<String> {
    let mut header_buf = [0u8; 512];
    reader.read_exact(&mut header_buf)?;

    let name_slice = &header_buf[0..100];
    let name_end = name_slice.iter().position(|&b| b == 0).unwrap_or(100);
    let file_name = String::from_utf8_lossy(&name_slice[..name_end]).into_owned();

    let mut size_bytes = [0u8; 8];
    size_bytes.copy_from_slice(&header_buf[100..108]);
    let mut remaining: u64 = u64::from_le_bytes(size_bytes);

    let mut block_buf = [0u8; 512];
    while remaining > 0 {
        reader.read_exact(&mut block_buf)?;
        let to_write = remaining.min(512) as usize;
        writer.write_all(&block_buf[..to_write])?;
        remaining -= to_write as u64;
    }

    Ok(file_name)
}
