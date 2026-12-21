//! The picture's address: the controls that are off their defaults, written
//! after the `#` of the page's address as `id=value&id=value`, so a link
//! reopens the same settings.

use core::fmt::Write;

mod controls;
mod stream;
#[cfg(target_arch = "wasm32")]
pub(crate) use controls::lab_field;
pub use controls::{Sample, lab};
pub use stream::stream;

/// A value longer than this many bytes is left out of an address.
pub const LONGEST: usize = 512;

/// The counts the Lab's Exactly box holds.
pub const DOTS: core::ops::RangeInclusive<u64> = 16..=4_194_304;

/// Both the address reader and the live Stop after box count individual
/// samples. A missing bound is a caller choice, never a parse failure.
pub(crate) fn stop(text: &str) -> Option<usize> {
    if text.len() > LONGEST || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok().filter(|&n| n <= crate::scene::LIMIT)
}

/// The fragment listing these `(id, value)` pairs, without its `#`. A value
/// keeps letters, digits and `-._~`, writes a space as `+` and every other
/// byte as `%` and two hex digits.
pub fn write<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let mut fragment = String::new();
    for (id, value) in pairs {
        if !fragment.is_empty() {
            fragment.push('&');
        }
        fragment.push_str(id);
        fragment.push('=');
        for byte in value.bytes() {
            match byte {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                    fragment.push(char::from(byte));
                }
                b' ' => fragment.push('+'),
                _ => {
                    let _ = write!(fragment, "%{byte:02X}");
                }
            }
        }
    }
    fragment
}

/// The `(id, value)` pairs a fragment lists, with or without its `#`.
/// Keep invalid view, feed and stop selections: dropping one could open a
/// different scene or recording, or remove a playback limit.
pub fn read(fragment: &str) -> impl Iterator<Item = (&str, String)> {
    fields(fragment).filter_map(|field| {
        let parsed = pair(field);
        // Only an omitted selection should pick the default.
        if parsed.is_err() {
            match field.split('=').next()? {
                "view" => return Some(("view", String::new())),
                "feed" => return Some(("feed", String::new())),
                "sweep-limit" => return Some(("sweep-limit", "invalid".into())),
                _ => {}
            }
        }
        // A text input strips newlines. Do not let a malformed bound
        // become a different number or the empty (no limit) control.
        if (field == "stop" || field.starts_with("stop="))
            && !matches!(&parsed, Ok((_, s)) if !s.is_empty() && valid_value(s))
        {
            return Some(("stop", "invalid".into()));
        }
        if let Ok(("sweep-limit", value)) = &parsed
            && !valid_value(value)
        {
            return Some(("sweep-limit", "invalid".into()));
        }
        parsed.ok()
    })
}

fn fields(fragment: &str) -> impl Iterator<Item = &str> {
    fragment.strip_prefix('#').unwrap_or(fragment).split('&')
}

fn pair(field: &str) -> Result<(&str, String), &'static str> {
    let (id, value) = field.split_once('=').ok_or("missing = in address")?;
    Ok((id, decode(value)?))
}

fn valid_value(value: &str) -> bool {
    value.len() <= LONGEST && !value.contains(['\r', '\n', '\0'])
}

// Batch callers must see the rejection instead of measuring a picture
// built from the remaining settings.
fn pairs(fragment: &str) -> impl Iterator<Item = Result<(&str, String), String>> {
    fields(fragment).map(|field| {
        let (id, value) = pair(field)?;
        if !valid_value(&value) {
            return Err(format!("invalid address value for {id}"));
        }
        Ok((id, value))
    })
}

const STAGED: &str =
    "Automatic stages were removed. Choose Straight or One sweep and add stops with Via.";

/// Check sampled and waypoint routes before the DOM can substitute defaults.
/// Ordinary addresses keep their existing permissive restoration.
#[cfg(any(target_arch = "wasm32", test))]
pub(crate) fn restore(fragment: &str) -> Result<Vec<(&str, String)>, String> {
    if !fields(fragment).any(|f| {
        matches!(
            f.split('=').next(),
            Some("elapsed_ms" | "direction" | "via")
        )
    }) {
        let listed: Vec<_> = read(fragment).collect();
        if setting(&listed, "compose") == Some("0") {
            return Err(STAGED.into());
        }
        return Ok(listed);
    }
    let mut listed = Vec::new();
    controls::open(fragment, &mut listed, true)?;
    Ok(listed)
}

/// A tree replay produces an ordered tape, not a dot scene. Ordinary Lab
/// addresses continue through `lab` with its own set of allowed fields.
pub fn tree(fragment: &str) -> Result<Option<crate::scene::tree::Tree>, String> {
    use crate::scene::tree::{DEFAULT, Tree};
    if !fields(fragment).any(|field| field.starts_with("experiment=")) {
        return Ok(None);
    }
    let mut word = None;
    let mut experiment = None;
    for pair in pairs(fragment) {
        let (id, value) = pair?;
        match id {
            "experiment" => {
                experiment.get_or_insert(value);
            }
            "tree" => {
                word.get_or_insert(value);
            }
            "view" if value == "lab" => {}
            "pose" if crate::camera::Pose::parse(&value).is_some() => {}
            "ortho" if matches!(value.as_str(), "0" | "1") => {}
            "tree-fold"
                if !value.starts_with('+') && matches!(value.parse::<u8>(), Ok(0..=100)) => {}
            _ => return Err(format!("unsupported or invalid experiment control: {id}")),
        }
    }
    if experiment.as_deref() != Some("tree") {
        return Err("expected experiment=tree".into());
    }
    Ok(Some(Tree::parse(word.as_deref().unwrap_or(DEFAULT))?))
}

/// The first setting wins; `chart=auto` takes the listed source's starting chart.
pub(crate) fn setting<'a>(listed: &'a [(&str, String)], id: &str) -> Option<&'a str> {
    let Some((_, value)) = listed.iter().find(|(key, _)| *key == id) else {
        // Ring and shell controls in saved links specify the shaped path.
        return (id == "compose" && listed.iter().any(|(k, _)| matches!(*k, "steady" | "hold")))
            .then_some("1");
    };
    if id == "chart" && value == "auto" {
        let source = setting(listed, "source")
            .and_then(|name| crate::scene::Source::parse(name, ""))
            .unwrap_or_default();
        return Some(source.chart().name());
    }
    Some(value)
}

fn decode(value: &str) -> Result<String, &'static str> {
    let mut bytes = Vec::with_capacity(value.len());
    let mut rest = value.bytes();
    while let Some(byte) = rest.next() {
        bytes.push(match byte {
            b'+' => b' ',
            b'%' => {
                let mut digit = || {
                    rest.next()
                        .and_then(|b| char::from(b).to_digit(16))
                        .ok_or("bad percent escape")
                };
                (digit()? * 16 + digit()?) as u8
            }
            _ => byte,
        });
    }
    String::from_utf8(bytes).map_err(|_| "address value is not UTF-8")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_written_address_reads_back_the_same_values() {
        let pairs = [
            ("view", "stream"),
            ("steps", "2 1r -1 2r"),
            ("laws", "-1 1; 1 -1 1; 1 0 1"),
            ("url", "http://127.0.0.1:8100/?a=b&c=d#e"),
            ("samples", "1+1 = 2, 50% − π\n\ttab"),
            ("empty", ""),
        ];
        let fragment = write(pairs);
        assert!(fragment.starts_with("view=stream&steps=2+1r+-1+2r&laws=-1+1%3B+1+-1+1%3B+1+0+1&"));
        // Nothing a value holds can split the list or close the fragment.
        assert_eq!(fragment.matches('&').count(), pairs.len() - 1);
        assert_eq!(fragment.matches('=').count(), pairs.len());
        assert!(fragment.is_ascii() && !fragment.contains(['#', ' ', '\n']));
        let read: Vec<_> = read(&fragment).collect();
        assert_eq!(read.len(), pairs.len());
        for ((id, value), (read_id, read_value)) in pairs.into_iter().zip(read) {
            assert_eq!((id, value), (read_id, read_value.as_str()));
        }
    }

    #[test]
    fn a_malformed_feed_never_selects_the_demo_or_a_later_feed() {
        for field in ["feed", "feed=", "feed=%FF", "feed=%", "feed=%zz"] {
            for suffix in ["", "&feed=ports"] {
                let address = format!("#view=stream&stop=8&{field}{suffix}");
                let listed: Vec<_> = read(&address).collect();
                let key = setting(&listed, "feed").unwrap_or("demo");
                assert!(crate::scene::Replay::open(key).is_none(), "{address}");
                let mut scene = crate::scene::Scene::default();
                assert!(stream(&address, &mut scene).is_err());
                assert!(scene.stream().is_none());
            }
        }
        let mut scene = crate::scene::Scene::default();
        stream("#view=stream&stop=8", &mut scene).unwrap();
        assert_eq!(scene.stream().unwrap().words().len(), 8);
    }

    #[test]
    fn invalid_stop_cannot_turn_into_an_omitted_or_larger_bound() {
        for bad in [
            "-1", "1.5", "1048577", "never", "1e2", "1%0A2", "%ff", "%", "",
        ] {
            let address = format!("view=stream&feed=ports&stop={bad}&stop=11");
            let listed: Vec<_> = read(&address).collect();
            assert_eq!(stop(setting(&listed, "stop").unwrap()), None, "{bad}");
            let mut scene = crate::scene::Scene::default();
            assert!(stream(&address, &mut scene).is_err(), "{bad}");
            assert!(scene.stream().is_none());
        }
        let mut scene = crate::scene::Scene::default();
        let ports = crate::scene::Stream::PORT_DEMO.as_flattened();
        for (suffix, count) in [
            ("", ports.len()),
            ("&stop=0", 0),
            ("&stop=11", 11),
            ("&stop=1048576", ports.len()),
        ] {
            let address = format!("view=stream&feed=ports{suffix}");
            stream(&address, &mut scene).unwrap();
            assert_eq!(scene.stream().unwrap().words(), &ports[..count]);
        }
    }

    #[test]
    fn a_hand_typed_address_reads_as_typed_and_passes_over_what_is_malformed() {
        // The leading `#` is optional, and unencoded text reads as itself.
        let read = |fragment| read(fragment).collect::<Vec<_>>();
        assert_eq!(
            read("#view=credit&weights=1 2&name=π"),
            [
                ("view", "credit".to_owned()),
                ("weights", "1 2".to_owned()),
                ("name", "π".to_owned())
            ]
        );
        assert_eq!(read(""), []);
        assert_eq!(read("#"), []);
        // No `=`, a cut escape, a non-hex escape, bytes that are not text.
        assert_eq!(read("bad&a=%4&b=%zz&c=%FF&d=%41"), [("d", "A".to_owned())]);
    }
}
