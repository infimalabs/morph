//! Decode a change script into file trees. `@label` opens a revision; each
//! following line is a raw diff row: old and new mode, old and new blob,
//! status (`A`, `M`, `D`, `T` or exact rename `R100`), then the path(s).
use std::{collections::BTreeMap, rc::Rc};

#[derive(Clone)]
pub(super) struct File {
    pub path: Rc<str>,
    pub bytes: i64,
}
pub(super) type Tree = BTreeMap<usize, File>;
pub(super) struct Frame {
    pub label: String,
    pub files: Rc<Tree>,
}

pub(super) fn eligible(mode: &str, path: &str) -> bool {
    matches!(mode, "100644" | "100755")
        && path.ends_with(".rs")
        && matches!(path.split('/').next(), Some("src" | "examples" | "tests"))
        && !path
            .split('/')
            .any(|part| matches!(part, "vendor" | "target" | "generated" | "fixtures"))
}
struct Change<'a> {
    old: Option<&'a str>,
    new: Option<(&'a str, &'a str)>,
}
fn change(line: &str) -> Option<Change<'_>> {
    let (meta, paths) = line.strip_prefix(':')?.split_once('\t')?;
    let mut m = meta.split_whitespace();
    let (before, after, _, oid, status) = (m.next()?, m.next()?, m.next()?, m.next()?, m.next()?);
    let (a, b) = if status == "R100" {
        paths.split_once('\t').unwrap()
    } else {
        assert!(
            matches!(status, "A" | "M" | "D" | "T"),
            "unexpected raw change {meta}"
        );
        (paths, paths)
    };
    Some(Change {
        old: eligible(before, a).then_some(a),
        new: eligible(after, b).then_some((b, oid)),
    })
}
/// An exact rename keeps the file's identity; any other move is a deletion
/// and a birth.
pub(super) fn decode(raw: &str, sizes: &BTreeMap<String, i64>) -> Vec<Frame> {
    let mut history = Vec::new();
    let mut ids = BTreeMap::<Rc<str>, usize>::new();
    let mut tree = Rc::new(Tree::new());
    let mut serial = 0;
    for chunk in raw.trim_start_matches('@').split("\n@") {
        let mut lines = chunk.lines();
        let label = lines.next().unwrap();
        let mut adds = Vec::new();
        for c in lines.filter_map(change) {
            let prior = c.old.map(|p| {
                let id = ids.remove(p).unwrap();
                (id, Rc::make_mut(&mut tree).remove(&id).unwrap().path)
            });
            if let Some((p, oid)) = c.new {
                let id = prior.as_ref().map(|(id, _)| *id).unwrap_or_else(|| {
                    serial += 1;
                    serial
                });
                let path = prior
                    .map(|(_, name)| name)
                    .filter(|s| s.as_ref() == p)
                    .unwrap_or_else(|| Rc::from(p));
                adds.push((
                    id,
                    File {
                        path,
                        bytes: sizes[oid],
                    },
                ));
            }
        }
        for (id, file) in adds {
            assert!(ids.insert(file.path.clone(), id).is_none());
            Rc::make_mut(&mut tree).insert(id, file);
        }
        history.push(Frame {
            label: label.into(),
            files: tree.clone(),
        });
    }
    history
}
