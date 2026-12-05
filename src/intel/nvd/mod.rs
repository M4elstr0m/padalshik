mod affected;
mod convert;
mod cpe;
mod details;
mod entry;
mod feed;
mod matching;
mod names;
mod platform;
mod prose;
mod select;
mod store;
mod vendor;
mod version;
mod windows_os;

pub use matching::scan;
pub use store::{default_directory, update};
pub use version::compare as compare_versions;
