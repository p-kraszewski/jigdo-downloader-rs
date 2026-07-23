use jigdo_downloader_rs::jigdo;
use std::{fs, io};

#[test]
fn load_parse() -> anyhow::Result<()> {
    let data = fs::read_to_string("debian-13.6.0-amd64-STICK16GB-1.jigdo.unpacked")?;

    let parsed = jigdo::JigdoFile::try_from(data.as_str())?;

    println!("{parsed:?}");

    Ok(())
}
