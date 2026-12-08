//! Pure-Rust validation of the static zero-libc ELF64 contract.
//!
//! The editor uses this module instead of parsing locale-dependent `readelf`
//! text. It reads only the ELF64 header and program-header table, which is
//! enough to prove that a generated executable has no `PT_INTERP` and no
//! `PT_DYNAMIC` segment.

use std::fmt;
use std::fs;
use std::io;
use std::path::Path;

const ELF_HEADER_SIZE: usize = 64;
const ELF_PROGRAM_HEADER_SIZE: u16 = 56;
const EI_CLASS: usize = 4;
const EI_DATA: usize = 5;
const EI_VERSION: usize = 6;
const E_PHOFF: usize = 32;
const E_EHSIZE: usize = 52;
const E_PHENTSIZE: usize = 54;
const E_PHNUM: usize = 56;
const ELFCLASS64: u8 = 2;
const ELFDATA2LSB: u8 = 1;
const EV_CURRENT: u8 = 1;
const PT_DYNAMIC: u32 = 2;
const PT_INTERP: u32 = 3;

/// The ELF64 header fields used by the static-executable verifier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElfHeader {
    /// EI_CLASS; always `ELFCLASS64` for an accepted file.
    pub class: u8,
    /// True when EI_DATA declares little-endian byte order.
    pub little_endian: bool,
    /// `e_phoff`, the byte offset of the program-header table.
    pub program_header_offset: u64,
    /// `e_phentsize`, the size of one program-header entry.
    pub program_header_entry_size: u16,
    /// `e_phnum`, the number of program headers.
    pub program_header_count: u16,
}

/// The verifier-relevant contents of an ELF64 executable.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ElfInspection {
    /// Parsed ELF64 header fields.
    pub header: ElfHeader,
    /// Number of program headers read from the file.
    pub program_header_count: usize,
    /// Number of `PT_INTERP` program headers.
    pub interp_segments: usize,
    /// Number of `PT_DYNAMIC` program headers.
    pub dynamic_segments: usize,
}

impl ElfInspection {
    /// Returns true when the file is an ELF64 little-endian executable with
    /// at least one program header and no `PT_INTERP` or `PT_DYNAMIC` segment.
    #[must_use]
    pub fn is_static_executable(&self) -> bool {
        self.header.class == ELFCLASS64
            && self.header.little_endian
            && self.program_header_count > 0
            && self.interp_segments == 0
            && self.dynamic_segments == 0
    }

    /// Returns a compact human-readable summary for the editor output pane.
    #[must_use]
    pub fn summary(&self) -> String {
        let kind = if self.is_static_executable() {
            "static"
        } else {
            "not static"
        };
        format!(
            "ELF64 {kind}: {} PT_INTERP, {} PT_DYNAMIC, {} program headers",
            self.interp_segments, self.dynamic_segments, self.program_header_count
        )
    }
}

/// A malformed or unsupported ELF file.
#[derive(Debug)]
pub enum ElfError {
    /// The file could not be read.
    Io(io::Error),
    /// The file is shorter than a 64-bit ELF header.
    TooShort,
    /// The first four bytes are not `\x7fELF`.
    BadMagic,
    /// EI_CLASS is not `ELFCLASS64`.
    NotElf64,
    /// EI_DATA is not little-endian.
    NotLittleEndian,
    /// EI_VERSION or `e_ehsize` is not the current ELF64 value.
    UnsupportedHeader,
    /// `e_phentsize` is not the ELF64 program-header size.
    BadProgramHeaderEntrySize(u16),
    /// The program-header table extends past the end of the file.
    ProgramHeaderTableOutOfBounds,
}

impl fmt::Display for ElfError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "cannot read ELF file: {error}"),
            Self::TooShort => formatter.write_str("file is shorter than an ELF64 header"),
            Self::BadMagic => formatter.write_str("file does not start with the ELF magic"),
            Self::NotElf64 => formatter.write_str("file is not ELFCLASS64"),
            Self::NotLittleEndian => formatter.write_str("file is not little-endian ELF64"),
            Self::UnsupportedHeader => formatter.write_str("file has an unsupported ELF header"),
            Self::BadProgramHeaderEntrySize(size) => {
                write!(formatter, "unexpected ELF64 program-header size {size}")
            }
            Self::ProgramHeaderTableOutOfBounds => {
                formatter.write_str("ELF64 program-header table is out of bounds")
            }
        }
    }
}

impl std::error::Error for ElfError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}

impl From<io::Error> for ElfError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// Reads and inspects an ELF64 file at `path`.
///
/// # Errors
///
/// Returns [`ElfError`] when the file cannot be read or is not a well-formed
/// ELF64 image whose program-header table lies inside the file.
pub fn inspect_path(path: &Path) -> Result<ElfInspection, ElfError> {
    let bytes = fs::read(path)?;
    inspect_bytes(&bytes)
}

/// Inspects in-memory ELF64 bytes.
///
/// # Errors
///
/// Returns [`ElfError`] when the header magic, class, byte order, header
/// version, program-header entry size, or program-header bounds are invalid.
pub fn inspect_bytes(bytes: &[u8]) -> Result<ElfInspection, ElfError> {
    if bytes.len() < ELF_HEADER_SIZE {
        return Err(ElfError::TooShort);
    }
    if bytes.get(..4) != Some(b"\x7fELF") {
        return Err(ElfError::BadMagic);
    }
    let class = *bytes.get(EI_CLASS).ok_or(ElfError::TooShort)?;
    if class != ELFCLASS64 {
        return Err(ElfError::NotElf64);
    }
    let data = *bytes.get(EI_DATA).ok_or(ElfError::TooShort)?;
    let little_endian = data == ELFDATA2LSB;
    if !little_endian {
        return Err(ElfError::NotLittleEndian);
    }
    let version = *bytes.get(EI_VERSION).ok_or(ElfError::TooShort)?;
    let header_size = read_u16(bytes, E_EHSIZE).ok_or(ElfError::TooShort)?;
    if version != EV_CURRENT || header_size != ELF_HEADER_SIZE as u16 {
        return Err(ElfError::UnsupportedHeader);
    }
    let program_header_offset = read_u64(bytes, E_PHOFF).ok_or(ElfError::TooShort)?;
    let program_header_entry_size = read_u16(bytes, E_PHENTSIZE).ok_or(ElfError::TooShort)?;
    let program_header_count = read_u16(bytes, E_PHNUM).ok_or(ElfError::TooShort)?;
    if program_header_entry_size != ELF_PROGRAM_HEADER_SIZE {
        return Err(ElfError::BadProgramHeaderEntrySize(
            program_header_entry_size,
        ));
    }
    let table_start = usize::try_from(program_header_offset)
        .map_err(|_| ElfError::ProgramHeaderTableOutOfBounds)?;
    if table_start < ELF_HEADER_SIZE {
        return Err(ElfError::ProgramHeaderTableOutOfBounds);
    }
    let table_size = usize::from(program_header_count)
        .checked_mul(usize::from(program_header_entry_size))
        .ok_or(ElfError::ProgramHeaderTableOutOfBounds)?;
    let table_end = table_start
        .checked_add(table_size)
        .ok_or(ElfError::ProgramHeaderTableOutOfBounds)?;
    if table_end > bytes.len() {
        return Err(ElfError::ProgramHeaderTableOutOfBounds);
    }

    let mut interp_segments = 0;
    let mut dynamic_segments = 0;
    for index in 0..usize::from(program_header_count) {
        let entry = table_start + index * usize::from(program_header_entry_size);
        match read_u32(bytes, entry).ok_or(ElfError::ProgramHeaderTableOutOfBounds)? {
            PT_INTERP => interp_segments += 1,
            PT_DYNAMIC => dynamic_segments += 1,
            _ => {}
        }
    }

    Ok(ElfInspection {
        header: ElfHeader {
            class,
            little_endian,
            program_header_offset,
            program_header_entry_size,
            program_header_count,
        },
        program_header_count: usize::from(program_header_count),
        interp_segments,
        dynamic_segments,
    })
}

fn read_u16(bytes: &[u8], offset: usize) -> Option<u16> {
    let end = offset.checked_add(2)?;
    let slice: [u8; 2] = bytes.get(offset..end)?.try_into().ok()?;
    Some(u16::from_le_bytes(slice))
}

fn read_u32(bytes: &[u8], offset: usize) -> Option<u32> {
    let end = offset.checked_add(4)?;
    let slice: [u8; 4] = bytes.get(offset..end)?.try_into().ok()?;
    Some(u32::from_le_bytes(slice))
}

fn read_u64(bytes: &[u8], offset: usize) -> Option<u64> {
    let end = offset.checked_add(8)?;
    let slice: [u8; 8] = bytes.get(offset..end)?.try_into().ok()?;
    Some(u64::from_le_bytes(slice))
}

#[cfg(test)]
mod tests {
    use super::{
        E_EHSIZE, E_PHENTSIZE, E_PHNUM, E_PHOFF, ELF_HEADER_SIZE, ELF_PROGRAM_HEADER_SIZE,
        ElfError, inspect_bytes,
    };

    fn synthetic_elf(program_types: &[u32]) -> Vec<u8> {
        let table_size = program_types.len() * usize::from(ELF_PROGRAM_HEADER_SIZE);
        let mut bytes = vec![0_u8; ELF_HEADER_SIZE + table_size];
        bytes[..4].copy_from_slice(b"\x7fELF");
        bytes[4] = 2;
        bytes[5] = 1;
        bytes[6] = 1;
        bytes[E_PHOFF..E_PHOFF + 8].copy_from_slice(&(ELF_HEADER_SIZE as u64).to_le_bytes());
        bytes[E_EHSIZE..E_EHSIZE + 2].copy_from_slice(&(ELF_HEADER_SIZE as u16).to_le_bytes());
        bytes[E_PHENTSIZE..E_PHENTSIZE + 2].copy_from_slice(&ELF_PROGRAM_HEADER_SIZE.to_le_bytes());
        bytes[E_PHNUM..E_PHNUM + 2].copy_from_slice(&(program_types.len() as u16).to_le_bytes());
        for (index, program_type) in program_types.iter().enumerate() {
            let offset = ELF_HEADER_SIZE + index * usize::from(ELF_PROGRAM_HEADER_SIZE);
            bytes[offset..offset + 4].copy_from_slice(&program_type.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn accepts_static_elf64_with_no_dynamic_segments() {
        let inspection = inspect_bytes(&synthetic_elf(&[1])).expect("static ELF64");
        assert!(inspection.is_static_executable());
        assert_eq!(inspection.program_header_count, 1);
        assert_eq!(inspection.interp_segments, 0);
        assert_eq!(inspection.dynamic_segments, 0);
        assert!(inspection.summary().contains("0 PT_INTERP"));
        assert!(inspection.summary().contains("0 PT_DYNAMIC"));
    }

    #[test]
    fn rejects_dynamic_and_interp_segments() {
        let dynamic = inspect_bytes(&synthetic_elf(&[1, 2])).expect("ELF64 image");
        assert!(!dynamic.is_static_executable());
        assert_eq!(dynamic.dynamic_segments, 1);

        let interp = inspect_bytes(&synthetic_elf(&[1, 3])).expect("ELF64 image");
        assert!(!interp.is_static_executable());
        assert_eq!(interp.interp_segments, 1);
        assert!(interp.summary().contains("not static"));
    }

    #[test]
    fn rejects_malformed_headers() {
        assert!(matches!(inspect_bytes(b"not elf"), Err(ElfError::TooShort)));
        let mut bad_magic = synthetic_elf(&[1]);
        bad_magic[0] = 0;
        assert!(matches!(inspect_bytes(&bad_magic), Err(ElfError::BadMagic)));

        let mut wrong_class = synthetic_elf(&[1]);
        wrong_class[4] = 1;
        assert!(matches!(
            inspect_bytes(&wrong_class),
            Err(ElfError::NotElf64)
        ));

        let mut big_endian = synthetic_elf(&[1]);
        big_endian[5] = 2;
        assert!(matches!(
            inspect_bytes(&big_endian),
            Err(ElfError::NotLittleEndian)
        ));

        let mut bad_entry_size = synthetic_elf(&[1]);
        bad_entry_size[E_PHENTSIZE..E_PHENTSIZE + 2].copy_from_slice(&4_u16.to_le_bytes());
        assert!(matches!(
            inspect_bytes(&bad_entry_size),
            Err(ElfError::BadProgramHeaderEntrySize(4))
        ));

        let mut truncated = synthetic_elf(&[1]);
        truncated.truncate(ELF_HEADER_SIZE + 8);
        assert!(matches!(
            inspect_bytes(&truncated),
            Err(ElfError::ProgramHeaderTableOutOfBounds)
        ));
    }
}
