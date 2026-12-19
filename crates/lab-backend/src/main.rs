fn main() {
    if let Err(error) = lab_backend::run() {
        eprintln!("lab-backend stopped: {error}");
        std::process::exit(1);
    }
}
