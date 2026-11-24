use std::time::SystemTime;

fn main() {
    println!("cargo::rerun-if-changed=always-rebuild");

    let timestamp = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    println!("cargo::rustc-env=BUILD_TIMESTAMP={timestamp}");
    println!("cargo:rustc-link-arg=-Tlinkall.x");
}
