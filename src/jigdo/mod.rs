use anyhow::{Error, Result};
use serde::{
    Deserialize, Deserializer,
    de::{MapAccess, Visitor},
};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, io,
    marker::PhantomData,
};

#[derive(Debug, Deserialize)]
pub struct JigdoHeader {
    #[serde(rename = "Version")]
    version: String,

    #[serde(rename = "Generator")]
    generator: String,
}

#[derive(Debug, Deserialize)]
pub struct JigdoImage {
    #[serde(rename = "Filename")]
    filename: String,

    #[serde(rename = "Template")]
    template: String,

    #[serde(rename = "Template-SHA256Sum")]
    template_sha256sum: String,
}

#[derive(Debug)]
pub struct JigdoServer {
    pub url_base: String,
    pub try_last: bool,
}

#[derive(Debug)]
pub struct JigdoServers(BTreeMap<String, JigdoServer>);

#[derive(Debug, Deserialize)]
pub struct JigdoFile {
    #[serde(rename = "Jigdo")]
    jigdo: JigdoHeader,

    #[serde(rename = "Image")]
    image: JigdoImage,

    #[serde(rename = "Parts")]
    parts: BTreeMap<String, String>,

    #[serde(rename = "Servers")]
    servers: JigdoServers,
}

impl TryFrom<&str> for JigdoFile {
    type Error = Error;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        serini::from_str::<Self>(value).map_err(|e| e.into())
    }
}

struct JigdoServersVisitor {
    marker: PhantomData<fn() -> JigdoServers>,
}

impl JigdoServersVisitor {
    fn new() -> Self {
        JigdoServersVisitor {
            marker: PhantomData,
        }
    }
}

impl<'de> Visitor<'de> for JigdoServersVisitor {
    // The type that our Visitor is going to produce.
    type Value = JigdoServers;

    // Format a message stating what data this Visitor expects to receive.
    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("jigdo server map")
    }

    // Deserialize MyMap from an abstract "map" provided by the
    // Deserializer. The MapAccess input is a callback provided by
    // the Deserializer to let us see each entry in the map.
    fn visit_map<M>(self, mut access: M) -> Result<Self::Value, M::Error>
    where
        M: MapAccess<'de>,
    {
        let mut map = JigdoServers(BTreeMap::new());

        // While there are entries remaining in the input, add them
        // into our map.
        while let Some((key, value)) = access.next_entry::<String, String>()? {
            println!("{key}<-{value}");
            // map.insert(key, value);
        }

        Ok(map)
    }
}

impl<'de> Deserialize<'de> for JigdoServers {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        // Instantiate our Visitor and ask the Deserializer to drive
        // it over the input data, resulting in an instance of MyMap.
        deserializer.deserialize_map(JigdoServersVisitor::new())
    }
}
