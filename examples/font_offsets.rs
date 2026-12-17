//! Compare Morph's addresses with native TrueType glyph ranges in a local font.
use morph::partition::Partition;
use std::error::Error;
use std::num::NonZeroU16;
use ttf_parser::{Face, GlyphId, Tag, loca::Table};

fn probe(path: &std::path::Path) -> Result<(), Box<dyn Error>> {
    let bytes = std::fs::read(path)?;
    let face = Face::parse(&bytes, 0)?;
    let count = NonZeroU16::new(face.number_of_glyphs()).ok_or("no glyphs")?;
    let raw = face.raw_face();
    let table = |name| raw.table(Tag::from_bytes(name)).ok_or("missing table");
    let loca = Table::parse(
        count,
        face.tables().head.index_to_location_format,
        table(b"loca")?,
    )
    .ok_or("unreadable offsets")?;
    if usize::from(loca.len()) != usize::from(count.get()) + 1 {
        return Err("incomplete glyph offset table".into());
    }
    let (format, offsets): (_, Vec<u64>) = match loca {
        Table::Short(a) => ("short", a.into_iter().map(|x| 2 * u64::from(x)).collect()),
        Table::Long(a) => ("long", a.into_iter().map(u64::from).collect()),
    };
    let Some((&0, ends)) = offsets.split_first() else {
        return Err("expected zero-origin glyph table".into());
    };
    let view = Partition::from_ends(ends).ok_or("unordered glyph offsets")?;
    if view.total() > table(b"glyf")?.len() as u64 {
        return Err("glyph address exceeds the table".into());
    }
    let mut empty = 0;
    for id in 0..count.get() {
        let index = usize::from(id);
        let range = view.range(index).unwrap();
        match loca.glyph_range(GlyphId(id)) {
            None => {
                assert!(range.is_empty());
                assert_eq!(view.rank((index, 0)), None);
                empty += 1;
            }
            Some(native) => {
                assert_eq!(range, native.start as u64..native.end as u64);
                for (offset, p) in native.enumerate() {
                    assert_eq!(view.locate(p as u64), Some((index, offset as u64)));
                    assert_eq!(view.rank((index, offset as u64)), Some(p as u64));
                }
            }
        }
    }
    assert_eq!(view.prefix_len(view.total()), usize::from(count.get()));
    assert_eq!(view.locate(view.total()), None);
    println!(
        "{}: {format}, {count} glyphs, {empty} empty, {} addressed bytes",
        path.display(),
        view.total()
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut inputs = std::env::args_os().skip(1).peekable();
    if inputs.peek().is_none() {
        return Err("expected one or more TrueType font paths".into());
    }
    for path in inputs {
        probe(path.as_ref())?;
    }
    Ok(())
}
