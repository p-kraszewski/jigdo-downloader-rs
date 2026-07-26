use super::*;
use anyhow::{Error, Result, anyhow as err, bail};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as b64};
use log::{debug, error, info, trace, warn};
use std::{collections::BTreeMap, io::BufRead};

#[derive(Debug, Default)]
pub enum Checksum {
    #[default]
    None,
    Sha256(Sha256),
    Sha512(Sha512),
}

#[derive(Debug, Default)]
pub struct JigdoFile {
    pub version: String,
    pub generator: String,
    pub filename: String,
    pub file_length: usize,
    pub file_checksum: Checksum,
    pub template: String,
    pub template_length: usize,
    pub template_checksum: Checksum,
    pub parts: BTreeMap<Sha256, (String, String)>,
    pub servers: BTreeMap<String, Vec<String>>,
    pub servers_last: BTreeMap<String, Vec<String>>,
}

impl JigdoFile {
    pub fn parse<C: BufRead>(stream: C) -> Result<Self> {
        let mut result = JigdoFile::default();

        result.parse_stream(stream)?;
        Ok(result)
    }

    fn dispatch<C: BufRead>(&mut self, lines: C, section: &str) -> Result<()> {
        let section = &section
            .to_lowercase()
            .trim_end_matches("]")
            .trim_start_matches("[")
            .to_string();
        debug!("Got section {section}");
        match section.as_str() {
            "jigdo" => self.parse_sect_jigdo(lines)?,
            "image" => self.parse_sect_image(lines)?,
            "parts" => self.parse_sect_parts(lines)?,
            "servers" => self.parse_sect_servers(lines)?,
            s => bail!("Unknown section {s}"),
        }
        Ok(())
    }

    fn parse_sect_jigdo<C: BufRead>(&mut self, mut lines: C) -> Result<()> {
        let mut buf = String::new();

        while lines.read_line(&mut buf)? != 0 {
            let line = buf.trim();
            match line.chars().next() {
                None => continue,
                Some('[') => {
                    return self.dispatch(lines, line);
                }
                Some('#') => continue,
                Some(_) => {
                    if let Some((k, v)) = line.split_once("=") {
                        match k {
                            "Version" => self.version = v.to_string(),
                            "Generator" => self.generator = v.to_string(),
                            _ => (),
                        }
                    }
                }
            }

            buf.clear();
        }

        Ok(())
    }

    fn parse_sect_image<C: BufRead>(&mut self, mut lines: C) -> Result<()> {
        let mut buf = String::new();

        while lines.read_line(&mut buf)? != 0 {
            let line = buf.trim();
            match line.chars().next() {
                None => continue,
                Some('[') => {
                    return self.dispatch(lines, line);
                }
                Some('#') => {
                    let parts = line.split(" ").collect::<Vec<_>>();
                    match line {
                        l if l.starts_with("# Template size") => {
                            self.template_length = parts[3].parse()?;
                        }
                        l if l.starts_with("# Image size") => {
                            self.file_length = parts[3].parse()?;
                        }
                        l if l.starts_with("# Image Hex SHA512Sum") => {
                            self.file_checksum = Checksum::try_from(parts[4])?;
                        }
                        _ => (),
                    };
                }
                Some(_) => {
                    if let Some((k, v)) = line.split_once("=") {
                        match k {
                            "Filename" => self.filename = v.to_string(),
                            "Template" => self.template = v.to_string(),
                            "Template-SHA256Sum" => self.template_checksum = Checksum::try_from(v)?,
                            _ => (),
                        }
                    }
                }
            }

            buf.clear();
        }

        Ok(())
    }

    fn parse_sect_parts<C: BufRead>(&mut self, mut lines: C) -> Result<()> {
        let mut buf = String::new();

        while lines.read_line(&mut buf)? != 0 {
            let line = buf.trim();
            match line.chars().next() {
                None => continue,
                Some('[') => {
                    return self.dispatch(lines, line);
                }

                Some(_) => {
                    if let Some((k, v)) = line.split_once("=")
                        && let Some((repo, file)) = v.split_once(":")
                    {
                        let checksum = parse_b64(k)?;
                        self.parts
                            .insert(checksum, (repo.to_string(), file.to_string()));
                    }
                }
            }

            buf.clear();
        }

        Ok(())
    }

    fn parse_sect_servers<C: BufRead>(&mut self, mut lines: C) -> Result<()> {
        let mut buf = String::new();

        while lines.read_line(&mut buf)? != 0 {
            let line = buf.trim();
            match line.chars().next() {
                None => continue,
                Some('[') => {
                    return self.dispatch(lines, line);
                }

                Some(_) => {
                    if let Some((pool, server)) = line.split_once("=") {
                        match server.split_once(" ") {
                            Some((url, "--try-last")) => self
                                .servers_last
                                .entry(pool.to_string())
                                .or_insert_with(|| Vec::new())
                                .push(url.to_string()),
                            Some((url, _)) => self
                                .servers
                                .entry(pool.to_string())
                                .or_insert_with(|| Vec::new())
                                .push(url.to_string()),
                            None => self
                                .servers
                                .entry(pool.to_string())
                                .or_insert_with(|| Vec::new())
                                .push(server.to_string()),
                        }
                    }
                }
            }

            buf.clear();
        }

        Ok(())
    }

    fn parse_stream<C: BufRead>(&mut self, mut lines: C) -> Result<()> {
        let mut buf = String::new();

        while lines.read_line(&mut buf)? != 0 {
            let line = buf.trim();
            match line.chars().next() {
                None => continue,
                Some('[') => {
                    return self.dispatch(lines, line);
                }

                Some(_) => (),
            }

            buf.clear();
        }

        Ok(())
    }
}

impl TryFrom<&str> for Checksum {
    type Error = Error;

    fn try_from(value: &str) -> std::result::Result<Self, Self::Error> {
        match value.len() {
            64 => {
                let data = hex::decode(value)?;
                let mut res = [0u8; 32];
                res.copy_from_slice(&data);
                Ok(Self::Sha256(res))
            }
            128 => {
                let data = hex::decode(value)?;
                let mut res = [0u8; 64];
                res.copy_from_slice(&data);
                Ok(Self::Sha512(res))
            }
            _ => {
                let data = b64.decode(value)?;
                match data.len() {
                    32 => {
                        let mut res = [0u8; 32];
                        res.copy_from_slice(&data);
                        Ok(Self::Sha256(res))
                    }
                    64 => {
                        let mut res = [0u8; 64];
                        res.copy_from_slice(&data);
                        Ok(Self::Sha512(res))
                    }
                    _ => bail!("Invalid length {len}", len = data.len()),
                }
            }
        }
    }
}

fn parse_b64<const C: usize>(value: &str) -> Result<[u8; C]> {
    let decoded = b64.decode(value)?;
    decoded
        .as_array::<C>()
        .map(|a| *a)
        .ok_or_else(|| err!("Invalid length"))
}
