use std::{path::Path, process::exit};

//1. Check location exists
pub fn file_exists(trim_path: &str) {
    let path = Path::new(&trim_path);
    if path.exists() {
        println!("\n  [✔] The path exists.");
        //Check is file
        //isfile(path)
        //Check size
        filesize(trim_path);
    } else {
        println!("\n  [x] The path does not exist! Start again.");
        exit(0);
    }
}

//2.  Check it is a file not directory etc.
pub fn isfile(filepath: &str) {
    let path = Path::new(&filepath);
}

//3. Checks size of file is less than 20GB.
fn filesize(filepath: &str) {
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
