fn main() {
    // The app's UEX token (one for all players) is built in from a local file that git ignores,
    // or from the UEX_TOKEN environment variable. Without one, UEX prices are unavailable.
    println!("cargo:rerun-if-changed=uex-token.txt");
    println!("cargo:rerun-if-env-changed=UEX_TOKEN");
    let token = std::env::var("UEX_TOKEN")
        .ok()
        .or_else(|| std::fs::read_to_string("uex-token.txt").ok())
        .map(|t| t.trim().to_owned())
        .unwrap_or_default();
    println!("cargo:rustc-env=UEX_APP_TOKEN={token}");
    tauri_build::build();
}
