# otf_rs

A minimal OpenType / TrueType decoder written in Rust.

This project is primarily for learning purposes.

### Goals:

- No external parsing libraries
- Mostly `std` only
- Sans I/O style design
- Incremental decoding from large font files
- Understand how OpenType fonts work internally

Current implementation status:

- OpenType header
- Table directory
- `cmap`
  - Format 12
- `head`
- `maxp`
- `loca`
- `glyf`
  - Simple glyph decoding
  - Contours
  - Flags
  - Delta coordinate reconstruction
- `hhea`
- `hmtx`
- `hdmx`

Current example utility:

```
cargo run --example otf_dump path/to/font.ttf
```

The current implementation can:

- Resolve Unicode code points to glyph IDs
- Locate glyph data
- Decode simple glyph outlines
- Extract contour points

Example:

```
U+3042 -> glyph_id=609
```

### Project structure:

```
src/
├── open_type/
│   ├── cmap.rs
│   ├── glyf.rs
│   ├── head.rs
│   ├── header.rs
│   ├── hhea.rs
│   ├── hmtx.rs
│   ├── loca.rs
│   ├── maxp.rs
│   ├── table.rs
│   └── types.rs
└── wire/
    └── reader.rs
```

### References:

- OpenType Specification
  https://learn.microsoft.com/en-us/typography/opentype/spec/

### License:

Apache 2.0
