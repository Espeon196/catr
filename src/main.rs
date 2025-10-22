use clap::Parser;


fn main() {
    let matches = catr::Args::parse();

    if let Err(e) = catr::run(matches) {
        eprintln!("{}", e);
        std::process::exit(1);
    }
}
