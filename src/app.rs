use std::path::PathBuf;
use structopt::StructOpt;

#[derive(StructOpt)]
#[structopt(name = "rt", about = "A simple raytracer.")]
pub struct Opts {
    /// Display progress indicator
    #[structopt(short, long)]
    pub progress: bool,

    /// Output file
    #[structopt(short, long, parse(from_os_str))]
    pub output: PathBuf
}
