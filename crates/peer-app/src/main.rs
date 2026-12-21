fn main() {
    match peer_app::plan(&peer_app::demo_packet()) {
        Ok(result) => println!(
            "{}",
            serde_json::to_string_pretty(&result).expect("serialize plan")
        ),
        Err(error) => {
            eprintln!("PeerFold failed: {error}");
            std::process::exit(2)
        }
    }
}
