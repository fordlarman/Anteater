use std::fs::File;
use std::io::{self};
use std::io::{BufReader, Read, Seek};

//Create SHA256 Hash //
pub fn get_hash(path: &str) {
    let bytes = std::fs::read(path).unwrap(); // Vec<u8>
    let hash = sha256::digest(&bytes);
    println!("\n  [✔] SHA256 hash created: {}", hash);
}

/* Identify file type
* CF FA ED FE or FE ED FA CF -> Mach-O (macOS Executable / Dylib)
* 63 61 66 65 62 61 62 65 -> Fat/Universal Binary (Contains multiple architectures)
* 3c 3f 78 6d 6c -> (<?xml) or Binary (bplist)  Property List (.plist)
* 78 61 72 21 (xar!) -> macOS Installer Package (.pkg)
* */

pub fn identify_file_type(path: &str) -> io::Result<()> {
    //Try match first 8 bytes of file.
    let f = File::open(path)?;

    let mut reader = BufReader::new(f);

    let mut buffer = vec![0; 8]; // Make buffer for first 8 bytes
    //reader.seek(std::io::SeekFrom::Start(16384))?; // Look for Mach-O

    // Read the 8 bytes from file
    reader.read_exact(&mut buffer)?;

    print!("  [+] File Header: ");
    // Convert bytes to hex and print
    for byte in &buffer {
        print!("  {:02X}", byte);
    }

    Ok(())

    // check if they match Fat (8 bytes).

    // if not check the first 5 match <?xml or bplist.

    // if not Fat check xar!, Mach-O or dylib (4 bytes).
}
