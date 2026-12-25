use crate::header::Header;

pub fn archive<W: std::io::Write>(header: &mut Header, writer: &mut W) -> std::io::Result<()> {
    let mut buffer = [0u8; 512];
    let mut file_name = &mut buffer[0..100];
    file_name.copy_from_slice(&header.get_file_name());

    let size = &mut buffer[100..108];
    let size_to_u8: [u8; 8] = header.get_size().to_le_bytes();
    size.copy_from_slice(&size_to_u8);
    writer.write_all(&buffer)?;
    Ok(())
}

pub fn write_entry<W: std::io::Write, R: std::io::Read>(
    header: &mut Header,
    writer: &mut W,
    read: &mut R,
) -> std::io::Result<()> {
    archive(header, &mut *writer)?;
    let mut buffer = [0u8; 512];
    loop {
        let n = read.read(&mut buffer[..])?;
        if n == 0 {
            break;
        } else if n < 512 {
            buffer[n..512].fill(0);
        }
        writer.write_all(&buffer)?;
    }
    Ok(())
}
