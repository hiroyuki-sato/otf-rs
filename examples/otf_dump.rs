use std::env;
use std::path::Path;

use otf_rs::open_type::error::OpenTypeError;
use otf_rs::open_type::font_source::FileSource;
use otf_rs::open_type::font_source::FontSource;
use otf_rs::open_type::header::Header;
use otf_rs::wire;

fn main() -> Result<(), OpenTypeError> {
    let mut args = env::args();
    let program = args.next().unwrap();
    let arg1 = match args.next() {
        Some(v) => v,
        None => {
            eprintln!("Usage: {} <input-file>", program);
            std::process::exit(1);
        }
    };

    let mut source = FileSource::open(Path::new(&arg1))?;
    // Read only the 12-byte offset table first.

    let mut header_buf = [0u8; 12];
    source.read_at(0, &mut header_buf)?;
    let mut reader = wire::Reader::new(&header_buf);
    let version = reader.read_u32_be()?;
    let num_tables = reader.read_u16_be()?;
    println!("version: 0x{:08X}", version);
    println!("num_tables: {}", num_tables);

    // The full table directory is:
    // 12-byte header + 16 bytes per table record.
    let directory_len = 12 + usize::from(num_tables) * 16;
    let mut directory_buf = vec![0u8; directory_len];
    source.read_at(0, &mut directory_buf)?;
    let mut reader = wire::Reader::new(&directory_buf);
    let header = Header::decode(&mut reader)?;
    for table in &header.tables {
        println!(
            "{} offset={} length={}",
            table.tag_str().unwrap_or("????"),
            table.offset,
            table.length
        );
    }
    Ok(())
}
