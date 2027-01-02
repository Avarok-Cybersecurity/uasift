//! Golden replay: reads a `docs/spec/golden` file and compares uasift with 2.0.11 field for field.

use flate2::read::GzDecoder;
use serde_json::{Map, Value as Json};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use uasift_rules::{normalize_ua, parse, Component, ExtId, Key, Parsed};

fn component_name(c: Component) -> &'static str {
    match c {
        Component::Browser => "browser",
        Component::Cpu => "cpu",
        Component::Device => "device",
        Component::Engine => "engine",
        Component::Os => "os",
    }
}

pub fn lines(name: &str) -> Vec<Map<String, Json>> {
    let path = format!(
        "{}/../../docs/spec/golden/{name}",
        env!("CARGO_MANIFEST_DIR")
    );
    let file = std::fs::File::open(&path).unwrap_or_else(|e| panic!("{path}: {e}"));
    BufReader::new(GzDecoder::new(file))
        .lines()
        .map(
            |l| match serde_json::from_str(&l.expect("readable golden line")) {
                Ok(Json::Object(m)) => m,
                other => panic!("golden line is not an object: {other:?}"),
            },
        )
        .collect()
}

#[derive(Default)]
pub struct Report {
    pub lines: usize,
    pub bad_lines: usize,
    pub bad_uas: Vec<String>,
    /// (group, field) -> (disagreements, up to 3 examples)
    pub fields: BTreeMap<(String, String), (usize, Vec<String>)>,
    pub checked: BTreeMap<String, usize>,
}

impl Report {
    pub fn check(&mut self, group: &str, line: &Map<String, Json>, exts: &[ExtId]) {
        let raw = line["ua"].as_str().expect("golden ua is a string");
        let ua = normalize_ua(raw);
        let got: Parsed = parse(ua, exts);
        let out = line["out"].as_object().expect("golden out is an object");
        self.lines += 1;
        *self.checked.entry(group.to_string()).or_default() += 1;
        let mut bad = false;
        let fields = Component::ALL
            .into_iter()
            .flat_map(|c| Key::ALL.into_iter().map(move |k| (c, k)));
        for (component, key) in fields {
            let cname = component_name(component);
            let want = out
                .get(cname)
                .and_then(|c| c.get(key.as_str()))
                .map(|v| v.as_str().expect("string field"));
            let have = got.get(component).text(key, ua);
            if want != have {
                bad = true;
                let slot = self
                    .fields
                    .entry((group.to_string(), format!("{cname}.{}", key.as_str())))
                    .or_default();
                slot.0 += 1;
                if slot.1.len() < 3 {
                    slot.1.push(format!("{raw:?}: want {want:?} have {have:?}"));
                }
            }
        }
        if bad {
            self.bad_lines += 1;
            self.bad_uas.push(raw.to_string());
        }
    }

    pub fn table(&self) -> String {
        let mut s = format!(
            "{} lines, {} disagree\n| group | field | disagreements | examples |\n",
            self.lines, self.bad_lines
        );
        for ((g, f), (n, ex)) in &self.fields {
            s += &format!(
                "| {g} | {f} | {n} of {} | {} |\n",
                self.checked[g],
                ex.join(" ;; ")
            );
        }
        s
    }
}
