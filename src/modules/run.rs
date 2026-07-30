use crate::modules;
use cli_animate::loading_indicator::LoadingIndicator;
use cli_animate::utils::Color;

pub fn run(path: &str) {
    let loading_indicator = LoadingIndicator::new(Color::White);
    loading_indicator.start();

    // Do some work while the loading indicator is running.
    modules::file_handling::get_hash(path);
    modules::file_handling::identify_file_type(path);

    // Stop the loading indicator.
    loading_indicator.stop();
}
