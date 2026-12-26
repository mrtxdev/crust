use crate::header::Header;
use std::io::{self, Read, Write};
use zstd;

pub const BLOCK_SIZE: usize = 512;

pub struct EntryInfo {
    pub file_name: String,
    pub compressed_size: u64,
}

pub fn archive<W: Write>(header: &mut Header, writer: &mut W) -> io::Result<()> {
    let mut buffer = [0u8; BLOCK_SIZE];

    let file_name = &mut buffer[0..100];
    file_name.copy_from_slice(&header.get_file_name());

    let size = &mut buffer[100..108];
    let size_bytes: [u8; 8] = header.get_size().to_le_bytes();
    size.copy_from_slice(&size_bytes);

    writer.write_all(&buffer)
}

fn read_block<R: Read>(reader: &mut R, buffer: &mut [u8; BLOCK_SIZE]) -> io::Result<usize> {
    let mut read_total = 0;

    while read_total < BLOCK_SIZE {
        let n = reader.read(&mut buffer[read_total..])?;
        if n == 0 {
            break;
        }
        read_total += n;
    }

    Ok(read_total)
}

pub fn write_entry<W: Write, R: Read>(
    header: &mut Header,
    writer: &mut W,
    reader: &mut R,
) -> io::Result<()> {
    let compress = zstd::encode_all(reader, 5)?;
    let compressed_size = compress.len();
    header.set_size(compressed_size as u64);
    archive(header, writer)?;
    let mut buffer = [0u8; BLOCK_SIZE];

    let mut remaining: &[u8] = &compress;
    loop {
        let n = read_block(&mut remaining, &mut buffer)?;
        if n == 0 {
            break;
        }
        if n < BLOCK_SIZE {
            buffer[n..BLOCK_SIZE].fill(0);
        }
        writer.write_all(&buffer)?;
    }

    Ok(())
}
