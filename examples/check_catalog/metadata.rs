//! Walk the JSON produced by `cargo metadata --format-version=1`. Skip unknown
//! values structurally; only materialize the strings belonging to example targets.
use super::Result;
use std::collections::BTreeMap;
use std::path::PathBuf;

pub struct Target {
    pub path: PathBuf,
    pub features: Vec<String>,
}
struct Cursor<'a>(&'a str);
impl<'a> Cursor<'a> {
    fn eat(&mut self, c: char) -> bool {
        self.0 = self.0.trim_start();
        if let Some(t) = self.0.strip_prefix(c) {
            self.0 = t;
            true
        } else {
            false
        }
    }
    fn require(&mut self, c: char) -> Result<()> {
        if self.eat(c) {
            Ok(())
        } else {
            Err(format!("expected {c} in Cargo metadata").into())
        }
    }
    fn string(&mut self) -> Result<String> {
        self.require('"')?;
        let mut out = String::new();
        loop {
            let i = self.0.find(['"', '\\']).ok_or("unterminated JSON string")?;
            out.push_str(&self.0[..i]);
            let (sep, tail) = self.0[i..].split_at(1);
            self.0 = tail;
            if sep == "\"" {
                return Ok(out);
            }
            let (escape, tail) = self.0.split_at_checked(1).ok_or("bad JSON escape")?;
            self.0 = tail;
            out.push(match escape {
                "\"" => '"',
                "\\" => '\\',
                "/" => '/',
                "n" => '\n',
                "r" => '\r',
                "t" => '\t',
                "f" => '\x0c',
                "b" => '\x08',
                "u" => {
                    let unit = self.code_unit()?;
                    let cp = if (0xd800..=0xdbff).contains(&unit) {
                        self.0 = self.0.strip_prefix("\\u").ok_or("missing low surrogate")?;
                        let low = self.code_unit()?;
                        if !(0xdc00..=0xdfff).contains(&low) {
                            return Err("bad low surrogate".into());
                        }
                        0x10000 + ((unit - 0xd800) << 10) + low - 0xdc00
                    } else {
                        unit
                    };
                    char::from_u32(cp).ok_or("invalid scalar")?
                }
                _ => return Err("bad JSON escape".into()),
            });
        }
    }
    fn code_unit(&mut self) -> Result<u32> {
        let (digits, tail) = self.0.split_at_checked(4).ok_or("short JSON escape")?;
        self.0 = tail;
        Ok(u32::from_str_radix(digits, 16)?)
    }
    fn elements(
        &mut self,
        open: char,
        close: char,
        mut f: impl FnMut(&mut Self) -> Result<()>,
    ) -> Result<()> {
        self.require(open)?;
        if self.eat(close) {
            return Ok(());
        }
        loop {
            f(self)?;
            if self.eat(close) {
                return Ok(());
            }
            self.require(',')?;
        }
    }
    fn fields(&mut self, mut f: impl FnMut(&mut Self, &str) -> Result<()>) -> Result<()> {
        self.elements('{', '}', |v| {
            let key = v.string()?;
            v.require(':')?;
            f(v, &key)
        })
    }
    fn skip(&mut self) -> Result<()> {
        self.0 = self.0.trim_start();
        match self.0.as_bytes().first() {
            Some(b'{') => self.fields(|v, _| v.skip()),
            Some(b'[') => self.elements('[', ']', Self::skip),
            Some(b'"') => self.string().map(drop),
            Some(_) => {
                let end = self.0.find([',', ']', '}']).unwrap_or(self.0.len());
                if end == 0 {
                    return Err("missing JSON value".into());
                }
                self.0 = &self.0[end..];
                Ok(())
            }
            None => Err("missing JSON value".into()),
        }
    }
    fn strings(&mut self) -> Result<Vec<String>> {
        let mut words = Vec::new();
        self.elements('[', ']', |v| {
            words.push(v.string()?);
            Ok(())
        })?;
        Ok(words)
    }
}

/// Only test-profile artifacts have a harness to query. A library may also
/// occur as an ordinary dependency in the same Cargo message stream.
pub(super) fn test_binary(json: &str) -> Result<Option<(String, String, PathBuf)>> {
    let (mut test, mut name, mut kind, mut executable) = (false, None, None, None);
    Cursor(json).fields(|v, key| match key {
        "target" => v.fields(|v, key| {
            match key {
                "name" => name = Some(v.string()?),
                "kind" => kind = v.strings()?.into_iter().next(),
                _ => v.skip()?,
            }
            Ok(())
        }),
        "profile" => v.fields(|v, key| {
            if key == "test" {
                test = v.0.trim_start().starts_with("true");
            }
            v.skip()
        }),
        "executable" if v.0.trim_start().starts_with('"') => {
            executable = Some(PathBuf::from(v.string()?));
            Ok(())
        }
        _ => v.skip(),
    })?;
    let (true, Some(kind), Some(name), Some(binary)) = (test, kind, name, executable) else {
        return Ok(None);
    };
    Ok(Some((kind, name, binary)))
}

pub fn targets(json: &str) -> Result<BTreeMap<String, Target>> {
    let mut targets = BTreeMap::new();
    let mut packages = false;
    Cursor(json).fields(|v, key| {
        if key == "packages" {
            packages = true;
            v.elements('[', ']', |v| {
                v.fields(|v, key| {
                    if key == "targets" {
                        v.elements('[', ']', |v| {
                            let (mut name, mut path, mut examples, mut features) =
                                (None, None, false, Vec::new());
                            v.fields(|v, k| {
                                match k {
                                    "name" => name = Some(v.string()?),
                                    "src_path" => path = Some(PathBuf::from(v.string()?)),
                                    "kind" => {
                                        examples = v.strings()?.iter().any(|s| s == "example")
                                    }
                                    "required-features" => features = v.strings()?,
                                    _ => v.skip()?,
                                };
                                Ok(())
                            })?;
                            if examples {
                                targets.insert(
                                    name.ok_or("missing example name")?,
                                    Target {
                                        path: path.ok_or("missing example source")?,
                                        features,
                                    },
                                );
                            }
                            Ok(())
                        })
                    } else {
                        v.skip()
                    }
                })
            })
        } else {
            v.skip()
        }
    })?;
    if !packages {
        return Err("missing metadata packages".into());
    }
    Ok(targets)
}
