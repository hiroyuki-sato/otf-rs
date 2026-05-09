use std::env;
use std::path::Path;

use otf_rs::open_type::cmap::{Cmap, CmapFormat12, read_subtable_format};
use otf_rs::open_type::error::OpenTypeError;
use otf_rs::open_type::font_source::FileSource;
use otf_rs::open_type::font_source::FontSource;
use otf_rs::open_type::glyf::{Glyf, GlyphDescription, SimpleGlyphDescription};
use otf_rs::open_type::head::Head;
use otf_rs::open_type::header::Header;
use otf_rs::open_type::hhea::Hhea;
use otf_rs::open_type::hmtx::Hmtx;
use otf_rs::open_type::loca::Loca;
use otf_rs::open_type::maxp::Maxp;
use otf_rs::open_type::name::Name;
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

    //--------------------------------------------
    // search cmap
    //--------------------------------------------

    let cmap_table = header
        .tables
        .iter()
        .find(|table| table.tag == *b"cmap")
        .ok_or(OpenTypeError::InvalidFormat)?;

    let mut cmap_buf = vec![0u8; cmap_table.length as usize];
    source.read_at(cmap_table.offset as u64, &mut cmap_buf)?;

    let mut cmap_reader = wire::Reader::new(&cmap_buf);
    let cmap = Cmap::decode(&mut cmap_reader)?;

    println!("cmap version: {}", cmap.version);
    println!("cmap records: {}", cmap.records.len());

    for record in &cmap.records {
        let format = read_subtable_format(&cmap_buf, record)?;

        println!(
            "cmap platform={:?} platform_id={} encoding_id={} offset={} format={} unicode_candidate={}",
            record.platform(),
            record.platform_id,
            record.encoding_id,
            record.subtable_offset,
            format,
            record.is_unicode_candidate(),
        );
    }

    let mut glyph_id: Option<u32> = None;
    if let Some(record) = cmap.find_best_unicode_record() {
        let format = read_subtable_format(&cmap_buf, record)?;

        println!(
            "best cmap: platform={:?} encoding_id={} format={}",
            record.platform(),
            record.encoding_id,
            format,
        );

        if format == 12 {
            let mut reader = wire::Reader::at(&cmap_buf, record.subtable_offset as usize);
            let cmap12 = CmapFormat12::decode(&mut reader)?;

            let codepoint = 'ぷ' as u32;

            glyph_id = cmap12.glyph_id_for_char(codepoint);

            match glyph_id {
                Some(id) => println!("U+{:04X} -> glyph_id={}", codepoint, id),
                None => println!("U+{:04X} not found in cmap format 12", codepoint),
            }
        }
    }
    //--------------------------------------------
    // name table
    //--------------------------------------------
    let name_table = header
        .tables
        .iter()
        .find(|table| table.tag == *b"name")
        .ok_or(OpenTypeError::InvalidFormat)?;

    let mut name_buf = vec![0u8; name_table.length as usize];
    source.read_at(name_table.offset as u64, &mut name_buf)?;

    let mut name_reader = wire::Reader::new(&name_buf);
    let name = Name::decode(&mut name_reader)?;

    println!("name version: 0x{:08X}", name.version);
    println!("name count: {}", name.count);

    //--------------------------------------------
    // head table
    //--------------------------------------------

    let head_table = header
        .tables
        .iter()
        .find(|table| table.tag == *b"head")
        .ok_or(OpenTypeError::InvalidFormat)?;

    let mut head_buf = vec![0u8; head_table.length as usize];
    source.read_at(head_table.offset as u64, &mut head_buf)?;

    let mut head_reader = wire::Reader::new(&head_buf);
    let head = Head::decode(&mut head_reader)?;

    println!("head version: {}", head.units_per_em);
    println!("head x_min: {}", head.x_min);
    println!("head y_min: {}", head.y_min);
    println!("head x_max: {}", head.x_max);
    println!("head y_max: {}", head.y_max);
    println!("head index_to_loc_format: {}", head.index_to_loc_format);

    //--------------------------------------------
    // maxp table
    //--------------------------------------------
    let maxp_table = header
        .tables
        .iter()
        .find(|table| table.tag == *b"maxp")
        .ok_or(OpenTypeError::InvalidFormat)?;

    let mut maxp_buf = vec![0u8; maxp_table.length as usize];
    source.read_at(maxp_table.offset as u64, &mut maxp_buf)?;

    let mut maxp_reader = wire::Reader::new(&maxp_buf);
    let maxp = Maxp::decode(&mut maxp_reader)?;

    println!("maxp major ver: {}", maxp.version.major);
    println!("maxp mnior ver: {}", maxp.version.minor);
    println!("maxp num_glyphs: {}", maxp.num_glyphs);

    //--------------------------------------------
    // hhea table
    //--------------------------------------------
    let hhea_table = header
        .tables
        .iter()
        .find(|table| table.tag == *b"hhea")
        .ok_or(OpenTypeError::InvalidFormat)?;

    let mut hhea_buf = vec![0u8; hhea_table.length as usize];
    source.read_at(hhea_table.offset as u64, &mut hhea_buf)?;

    let mut hhea_reader = wire::Reader::new(&hhea_buf);
    let hhea = Hhea::decode(&mut hhea_reader)?;

    println!("hhea major version: {}", hhea.major_version);
    println!("hhea minor version: {}", hhea.minor_version);

    //--------------------------------------------
    // hmtx table
    //--------------------------------------------
    let hmtx_table = header
        .tables
        .iter()
        .find(|table| table.tag == *b"hmtx")
        .ok_or(OpenTypeError::InvalidFormat)?;

    let mut hmtx_buf = vec![0u8; hmtx_table.length as usize];
    source.read_at(hmtx_table.offset as u64, &mut hmtx_buf)?;

    let mut hmtx_reader = wire::Reader::new(&hmtx_buf);
    let hmtx = Hmtx::decode(&mut hmtx_reader, maxp.num_glyphs, hhea.number_of_h_metrics)?;

    println!("hmtx h_metrics length: {}", hmtx.h_metrics.len());

    //--------------------------------------------
    // loca table
    //--------------------------------------------
    let loca_table = header
        .tables
        .iter()
        .find(|table| table.tag == *b"loca")
        .ok_or(OpenTypeError::InvalidFormat)?;

    let mut loca_buf = vec![0u8; loca_table.length as usize];
    source.read_at(loca_table.offset as u64, &mut loca_buf)?;

    let mut loca_reader = wire::Reader::new(&loca_buf);
    let loca = Loca::decode(&mut loca_reader, maxp.num_glyphs, head.index_to_loc_format)?;

    let glyph_id = glyph_id.ok_or(OpenTypeError::InvalidFormat)?;
    let glyph_offset = loca.glyph_offset(glyph_id as usize);
    let glyph_length = loca.glyph_length(glyph_id as usize);
    println!("loca glyph_length: {}", glyph_length);
    println!("loca glyph_offset: {}", glyph_offset);

    //--------------------------------------------
    // glyf table
    //--------------------------------------------
    let glyf_table = header
        .tables
        .iter()
        .find(|table| table.tag == *b"glyf")
        .ok_or(OpenTypeError::InvalidFormat)?;

    let glyph_absolute_offset = glyf_table.offset as u64 + glyph_offset as u64;

    let mut glyph_buf = vec![0u8; glyph_length as usize];
    source.read_at(glyph_absolute_offset, &mut glyph_buf)?;
    let mut glyph_reader = wire::Reader::new(&glyph_buf);
    let glyf = Glyf::decode(&mut glyph_reader)?;
    println!("glyph_id: {}", glyph_id);
    println!("glyf number_of_contours: {}", glyf.number_of_contours);
    println!("glyf x_min: {}", glyf.x_min);
    println!("glyf y_min: {}", glyf.y_min);
    println!("glyf x_max: {}", glyf.x_max);
    println!("glyf y_max: {}", glyf.y_max);

    match &glyf.desc {
        GlyphDescription::Simple(simple) => dump_svg(simple),
    }
    Ok(())
}

pub fn dump_svg(simple: &SimpleGlyphDescription) {
    println!(r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 -2000 2000 2000">"#);

    let mut contour_start = 0usize;

    for end in &simple.end_pts_of_contours {
        let contour_end = usize::from(*end);

        print!("<path d=\"");

        for i in contour_start..=contour_end {
            let x = simple.x[i];
            let y = -simple.y[i]; // flip Y for SVG

            if i == contour_start {
                print!("M {} {}", x, y);
            } else {
                print!(" L {} {}", x, y);
            }
        }

        println!(" Z\" fill=\"none\" stroke=\"black\"/>");

        contour_start = contour_end + 1;
    }

    println!("</svg>");
}
