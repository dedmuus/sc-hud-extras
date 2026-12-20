//! Reads the star map from a Data.p4k (read-only) and prints a summary.
//! `cargo run -p gamedata --example extract --release -- "<path to Data.p4k>"`

fn main() {
    let path = std::env::args().nth(1).expect("pass the path to Data.p4k");
    let start = std::time::Instant::now();
    match gamedata::extract(std::path::Path::new(&path)) {
        Ok(map) => {
            let services = map.places.iter().filter(|p| p.services).count();
            println!("{} places ({services} with services) in {:.1}s, build {}", map.places.len(), start.elapsed().as_secs_f64(), map.build);
            for p in map.places.iter().filter(|p| p.services).take(40) {
                println!("  {:<12} {:<40} {:>16.0} {:>16.0} {:>12.0}", p.system, p.name, p.pos[0], p.pos[1], p.pos[2]);
            }
        }
        Err(e) => eprintln!("failed: {e}"),
    }
}
