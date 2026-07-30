use std::{path::Path, process::exit};

// Check file exists at location
pub fn file_exists(trim_path: &str) {
    let path = Path::new(&trim_path);
    if path.exists() {
        println!("  [✔] The file exists.");
    } else {
        println!("  [x] The file does not exist! Start again.");
        exit(0);
    }
}

// Checks size of file is less than 20GB.
pub fn filesize(filepath: &str) {
    let path = Path::new(&filepath);
    let realsize = filesize::file_real_size(path);
    match realsize {
        Ok(v) => {
            let humanreadable = v / 1000;
            if humanreadable < 21474836480 {
                // less than 20GB
                println!("  [✔] The file size is ok ~{}KB.\n", humanreadable);
            } else {
                println!("  [x] The file size is to big! ~{}KB.\n", humanreadable);
                exit(0);
            }
        }
        Err(e) => {
            println!("error parsing file size: {e:?}");
            exit(0); // Couldnt get file size
        }
    }
}
