//! Reads the recorded outputs of ua-parser-js 2.0.11 in `docs/spec/golden`.
#![allow(dead_code)]

use flate2::read::GzDecoder;
use serde_json::{json, Map, Value};
use std::io::{BufRead, BufReader};
use uasift::{Extension, Text, UserAgent};

pub fn lines(name: &str) -> impl Iterator<Item = Value> {
    let path = format!(
        "{}/../../docs/spec/golden/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let file = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    BufReader::new(GzDecoder::new(file))
        .lines()
        .map(|l| serde_json::from_str(&l.expect("a line")).expect("JSON"))
}

/// The result in the golden files' form: absent values left out.
pub fn to_json(ua: &UserAgent) -> Value {
    let object = |fields: &[(&str, &Text)]| -> Value {
        let map: Map<String, Value> = fields
            .iter()
            .filter_map(|(k, v)| v.as_ref().map(|v| (k.to_string(), json!(v))))
            .collect();
        Value::Object(map)
    };
    let (b, d, e, o) = (&ua.browser, &ua.device, &ua.engine, &ua.os);
    json!({
        "browser": object(&[("name", &b.name), ("version", &b.version), ("major", &b.major), ("type", &b.kind)]),
        "cpu": object(&[("architecture", &ua.cpu.architecture)]),
        "device": object(&[("type", &d.kind), ("vendor", &d.vendor), ("model", &d.model)]),
        "engine": object(&[("name", &e.name), ("version", &e.version)]),
        "os": object(&[("name", &o.name), ("version", &o.version)]),
    })
}

/// The extensions of a golden `ext` value, first in precedence first: JavaScript gives the last
/// element of an array precedence.
pub fn extensions(ext: &str) -> Vec<Extension> {
    use Extension::*;
    let all = [
        ("Bots", Bots),
        ("CLIs", Clis),
        ("Crawlers", Crawlers),
        ("ExtraDevices", ExtraDevices),
        ("Emails", Emails),
        ("Fetchers", Fetchers),
        ("InApps", InApps),
        ("Libraries", Libraries),
        ("MediaPlayers", MediaPlayers),
        ("Vehicles", Vehicles),
    ];
    match ext {
        "cli" => vec![Vehicles, InApps, ExtraDevices, Emails, Bots],
        "all" => all.iter().rev().map(|(_, e)| *e).collect(),
        one => vec![all.iter().find(|(n, _)| *n == one).expect("an extension").1],
    }
}
