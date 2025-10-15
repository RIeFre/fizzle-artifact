use std::path::PathBuf;

use clap::{
    Parser,
};
use netfuzzbench_common::*;

/// The commandline args this fuzzer accepts
#[derive(Debug, Parser)]
#[command(
    name = "libAFL Seed Reformatter for individual testing",
    author = "Nathaniel Bennett <me[at]nathanielbennett[dotcom]>"
)]
struct Opt {
    #[arg(
        help = "The directory to read initial inputs from",
        short = 'i',
        required = true,
    )]
    in_dir: PathBuf,
    #[arg(
        help = "The directory to save reformatted seeds to",
        short = 'o',
        required = true,
    )]
    out_dir: PathBuf,
    #[arg(
        help = "The application protocol the seeds are for",
        short = 'P',
        long = "protocol",
        required = true,
    )]
    protocol: String,
}

pub fn main() {

    let opt = Opt::parse();

    match opt.protocol.as_str() {
        "FTP" => run_conversion::<CrlfDelim>(opt),
        "DAAP" | "RTSP" | "SIP" => run_conversion::<HttpDelim>(opt),
        "DICOM" => run_conversion::<DicomDelim>(opt),
        "DTLS" => run_conversion::<Dtls12Delim>(opt),
        "SMTP" => run_conversion::<EximDelim>(opt),
        "SSH" => run_conversion::<SshDelim>(opt),
        "TLS" => run_conversion::<SslDelim>(opt),
        "DNS" => run_conversion::<DnsDelim>(opt),
        "REDIS" => run_conversion::<RedisDelim>(opt),
        "MYSQL" => run_conversion::<MysqlDelim>(opt),
        _ => panic!("unrecognized protocol {}", opt.protocol),
    }
}

fn run_conversion<D: Delimited>(opt: Opt) {
    for entry in std::fs::read_dir(opt.in_dir.clone()).expect("could not open input directory") {
        let file = entry.expect("Could not read entry in input directory").file_name().into_string().expect("input file contained non-UTF8 bytes");
        let filepath = opt.in_dir.join(file.clone());
        let data = std::fs::read(filepath).expect("could not read file");

        let pkts = Packets::<OpaquePacket<D>>::from_bytes(data.as_slice()).expect("Could not read in seed data to packet format");

        std::fs::write(opt.out_dir.join(format!("{file}.pkt")), pkts.to_bytes()).expect("Could not output formatted seed file to destination");
    }

}
