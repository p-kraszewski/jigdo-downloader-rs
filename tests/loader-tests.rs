use jigdo_downloader_rs::jigdo;
use std::{fs, io::BufReader};
use zenflate::StreamDecompressor;
use zenflate::{BufReadSource, DEFAULT_CAPACITY};

#[test]
fn load_parse() -> anyhow::Result<()> {
    pretty_env_logger::env_logger::Builder::from_default_env()
        .filter(None, log::LevelFilter::Trace)
        .init();

    let f = fs::File::open("tests/debian-13.6.0-amd64-netinst.jigdo")?;

    let stream = BufReader::new(f);
    let stream = StreamDecompressor::gzip(BufReadSource(stream), DEFAULT_CAPACITY);

    let parsed = jigdo::JigdoFile::parse(stream)?;

    println!("{parsed:?}");

    Ok(())
}
