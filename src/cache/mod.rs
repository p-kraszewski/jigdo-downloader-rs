use super::*;
use anyhow::Result;
use std::collections::BTreeSet;
use std::io::{ErrorKind, Read};
use std::{collections::BTreeMap, fs, io::Write};
use zstd::stream::read::Decoder;
use zstd::stream::write::Encoder;

#[derive(Debug, Default)]
pub struct Cache(BTreeMap<Sha256, String>, BTreeSet<String>);

impl Cache {
    pub fn load(file: &str) -> Result<Self> {
        let mut result = Self::default();
        let of = fs::File::open(file)?;
        let mut comp = Decoder::new(of)?;
        loop {
            let mut checksum = [0u8; 32];
            if let Err(e) = comp.read_exact(checksum.as_mut_slice()) {
                if e.kind() == ErrorKind::UnexpectedEof {
                    return Ok(result);
                } else {
                    return Err(e.into());
                }
            }
            let mut len = [0u8; 2];
            comp.read_exact(len.as_mut_slice())?;
            let len = u16::from_be_bytes(len) as usize;
            let mut filename = vec![0u8; len];
            comp.read_exact(filename.as_mut_slice())?;
            let filename = String::from_utf8(filename)?;
            result.0.insert(checksum, filename.clone());
            result.1.insert(filename);
        }
    }
    pub fn save(&self, file: &str) -> Result<usize> {
        let mut count = 0_usize;
        let of = fs::File::create(file)?;
        let mut comp = Encoder::new(of, 0)?.auto_finish();

        for (k, v) in &self.0 {
            comp.write_all(k.as_slice())?;
            let name = v.as_bytes();
            let len = (name.len() as u16).to_be_bytes();
            comp.write_all(len.as_slice())?;
            comp.write_all(name)?;
            count += 1;
        }
        Ok(count)
    }

    pub fn prune(&mut self) -> Result<bool> {
        unimplemented!()
    }

    pub fn update(&mut self, directory: &str) -> Result<bool> {
        unimplemented!()
    }

    pub fn get(&self, key: Sha256) -> Result<fs::File> {
        unimplemented!()
    }

    fn insert_file(&mut self, path: &str) -> Result<bool> {
        if self.1.contains(path) {
            return Ok(false);
        }
        unimplemented!()
    }
}
