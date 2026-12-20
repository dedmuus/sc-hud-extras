//! Checks whether the telemetry passphrase can be read from the game profile.
//! Prints where it was found, never the passphrase itself. Reads files only.
//!
//!     cargo run -p hud-core --example find_passphrase [-- <Star Citizen folder>]

use std::path::PathBuf;

fn main() {
    let folder = std::env::args().nth(1).map(PathBuf::from);
    match hud_core::passphrase::lookup(folder.as_deref()) {
        Ok(found) => println!("Found a passphrase in the {} game profile.", found.channel),
        Err(miss) => println!("Not found: {}", miss.describe()),
    }
}
