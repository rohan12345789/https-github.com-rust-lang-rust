//! Generates lookup tables (LUTs) for mapping a `char` to its uppercase or
//! lowercase equivalent(s).
//!
//! The LUT is split into two levels:
//!
//! The 1st level LUT is simply a slice of `PlaneLut`s. The correct `PlaneLut`
//! is found by decomposing the input character into its plane and position
//! (upper 16 bits and lower 16 bits, respectively), and using the plane as the
//! index.
//!
//! The 2nd level LUT is a sorted slice of (position, mapping) pairs.
//! The correct mapping is found by binary search.
//!
//! Splitting the LUT into two levels allows us to cut the size of the LUT in
//! half, since we do not need to store the upper 16 bits of every element in
//! the LUT.
//!
//! We further save space by using separate 2nd-level tables for characters that
//! map to a single codepoint and characters that map to multiple codepoints, so
//! we only pay the extra storage cost for characters that actually need it.

use std::collections::BTreeMap;
use std::fmt::Write;

use crate::fmt_helpers::Hex;
use crate::{UnicodeData, fmt_list};

pub(crate) fn generate_case_mapping(data: &UnicodeData) -> (String, [usize; 2]) {
    let mut file = String::new();

    file.push_str("\n\n");
    file.push_str(HEADER.trim_start());
    file.push('\n');
    let (lower_tables, lower_size) = generate_tables("LOWER", &data.to_lower);
    file.push_str(&lower_tables);
    file.push_str("\n\n");
    let (upper_tables, upper_size) = generate_tables("UPPER", &data.to_upper);
    file.push_str(&upper_tables);
    (file, [lower_size, upper_size])
}

fn decompose(c: u32) -> (u16, u16) {
    let plane = (c >> 16) as u16;
    let pos = c as u16;
    (plane, pos)
}

#[derive(Debug, Default, Clone)]
struct Plane {
    singles: Vec<(Hex<u16>, Hex<u16>)>,
    multis: Vec<(Hex<u16>, [Hex<u16>; 3])>,
}
impl Plane {
    fn size(&self) -> usize {
        size_of_val(self.singles.as_slice()) + size_of_val(self.multis.as_slice())
    }

    fn print(&self) -> String {
        let mut out = String::new();
        _ = writeln!(out, "    Plane {{");

        _ = writeln!(
            out,
            "        // {} entries, {} bytes",
            self.singles.len(),
            size_of_val(self.singles.as_slice())
        );
        _ = writeln!(out, "        singles: &[");
        for line in fmt_list(&self.singles).trim().lines() {
            _ = writeln!(out, "            {}", line.trim());
        }
        _ = writeln!(out, "        ],");

        _ = writeln!(
            out,
            "        // {} entries, {} bytes",
            self.multis.len(),
            size_of_val(self.multis.as_slice())
        );
        _ = writeln!(out, "        multis: &[");
        for line in fmt_list(&self.multis).trim().lines() {
            _ = writeln!(out, "            {}", line.trim());
        }
        _ = writeln!(out, "        ],");

        _ = write!(out, "    }}");
        out
    }
}

fn generate_tables(case: &str, data: &BTreeMap<u32, [u32; 3]>) -> (String, usize) {
    let mut planes = vec![Plane::default(); 17];

    for (&key, &mapped) in data.iter() {
        if key < 0x80 {
            continue;
        }

        let (key_plane, key_pos) = decompose(key);
        let plane = &mut planes[key_plane as usize];

        match mapped {
            [c, 0, 0] => {
                let (mapped_plane, mapped_pos) = decompose(c);
                assert_eq!(
                    mapped_plane, key_plane,
                    "Case-mapping a character should not change its plane"
                );
                plane.singles.push((Hex(key_pos), Hex(mapped_pos)));
            }
            _ => {
                let mapped_multis = mapped.map(|c| {
                    let (mapped_plane, mapped_pos) = decompose(c);
                    assert_eq!(
                        mapped_plane, key_plane,
                        "Case-mapping a character should not change its plane"
                    );
                    Hex(mapped_pos)
                });
                plane.multis.push((Hex(key_pos), mapped_multis));
            }
        }
    }

    for plane in &planes {
        assert!(plane.singles.is_sorted_by_key(|&(p, _)| p));
        assert!(plane.multis.is_sorted_by_key(|&(p, _)| p));
    }

    let planes = planes.into_iter().filter(|plane| plane.size() > 0).collect::<Vec<_>>();

    let size = planes.iter().map(|plane| plane.size()).sum();
    let mut tables = String::new();
    _ = writeln!(tables, "static {case}CASE_PLANES: [Plane; {}] = [", planes.len());
    for plane in planes {
        _ = writeln!(tables, "{},", plane.print());
    }
    _ = writeln!(tables, "];");

    (tables, size)
}

static HEADER: &str = r"
struct Plane {
    singles: &'static [(u16, u16)],
    multis: &'static [(u16, [u16; 3])],
}

fn decompose(c: char) -> (u16, u16) {
    let c = c as u32;
    let plane = (c >> 16) as u16;
    let pos = c as u16;
    (plane, pos)
}

unsafe fn compose(plane: u16, pos: u16) -> char {
    // SAFETY: The caller must ensure that the resulting code point is a valid Unicode scalar value.
    unsafe { char::from_u32_unchecked(((plane as u32) << 16) | (pos as u32)) }
}

fn lookup(key: char, ascii: char, planes: &[Plane]) -> [char; 3] {
    if key.is_ascii() {
        return [ascii, '\0', '\0'];
    }

    let (key_plane, key_pos) = decompose(key);
    let Some(plane) = planes.get(key_plane as usize) else {
        return [key, '\0', '\0'];
    };

    if let Ok(idx) = plane.singles.binary_search_by_key(&key_pos, |&(p, _)| p) {
        // SAFETY: binary search guarantees that the index is in bounds.
        let &(_, mapped_pos) = unsafe { plane.singles.get_unchecked(idx) };
        // SAFETY: Table data are guaranteed to be valid Unicode.
        let mapped_char = unsafe { compose(key_plane, mapped_pos) };
        return [mapped_char, '\0', '\0'];
    };

    if let Ok(idx) = plane.multis.binary_search_by_key(&key_pos, |&(p, _)| p) {
        // SAFETY: binary search guarantees that the index is in bounds.
        let &(_, mapped_multis) = unsafe { plane.multis.get_unchecked(idx) };
        // SAFETY: Table data are guaranteed to be valid Unicode.
        let mapped_chars = mapped_multis.map(|c| unsafe { compose(key_plane, c) });
        return mapped_chars;
    };

    [key, '\0', '\0']
}

pub fn to_lower(c: char) -> [char; 3] {
    lookup(c, c.to_ascii_lowercase(), &LOWERCASE_PLANES)
}

pub fn to_upper(c: char) -> [char; 3] {
    lookup(c, c.to_ascii_uppercase(), &UPPERCASE_PLANES)
}
";
