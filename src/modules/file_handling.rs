use std::fs::File;
use std::io::{BufReader, Read};

pub enum FileType {
    FatUniversal,
    XmlPlistBplist,
    MachO,
    Pkg,
    Unknown,
}

//Create SHA256 Hash //
pub fn get_hash(path: &str) {
    let bytes = std::fs::read(path).unwrap(); // Vec<u8>
    let hash = sha256::digest(&bytes);
    println!("\n  [✔] SHA256 hash created: {}", hash);
}

// Check FileType is known
pub fn identify_file_type(path: &str) -> FileType {
    let f = match File::open(path) {
        Ok(f) => f,
        Err(_) => return FileType::Unknown,
    };

    let mut reader = BufReader::new(f);

    let mut buffer = [0u8; 8]; // Get first 8 bytes

    if reader.read_exact(&mut buffer).is_err() {
        return FileType::Unknown;
    }

    println!("  [-] Checking header matches known signatures.");

    match buffer {
        [0x63, 0x61, 0x66, 0x65, 0x62, 0x61, 0x62, 0x65] => FileType::FatUniversal,
        [0xCA, 0xFE, 0xBA, 0xBE, ..] => FileType::FatUniversal,
        [0x63, 0x61, 0x66, 0x65, 0x62, ..] => FileType::XmlPlistBplist,
        [0xCF, 0xFA, 0xED, 0xFE, ..] => FileType::MachO,
        [0xFE, 0xED, 0xFA, 0xCF, ..] => FileType::MachO,
        [0x78, 0x61, 0x72, 0x21, ..] => FileType::Pkg,
        _ => FileType::Unknown,
    }
}
