use crate::modules;
use cli_animate::loading_indicator::LoadingIndicator;

pub fn run(path: &str) {
    let loading_indicator = LoadingIndicator::default();
    loading_indicator.start();

    // Do some work while the loading indicator is running.
    modules::file_handling::get_hash(path);
    let filetype = modules::file_handling::identify_file_type(path);
    match filetype {
        modules::file_handling::FileType::FatUniversal => {
            println!("  [✔] File type = FatUniversal ") // do the work
        }
        modules::file_handling::FileType::XmlPlistBplist => {
            println!("  [✔] File Type = PlistBplist") // do the work
        }
        modules::file_handling::FileType::MachO => println!("  [✔] File Type = Mach0"), //do the
        //work
        modules::file_handling::FileType::Pkg => println!("  [✔] File Type = Pkg Installer"), // do
        // the work
        modules::file_handling::FileType::Unknown => println!("  [x] File Type = Unknown "),
    }

    // Stop the loading indicator.
    loading_indicator.stop();
}
