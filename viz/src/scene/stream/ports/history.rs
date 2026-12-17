//! Hourly aggregation and delay recovery on generated events.
use morph::experimental::ports::{Limits, read};
use std::collections::BTreeMap;
use std::io::BufRead;

const LIMITS: Limits = Limits {
    order: 4,
    delay: 2,
    stride: 24,
    readmit: false,
};

// Each directory has two ports: commits and added text lines. One header
// opens a commit; multiple files in that commit still give just one touch.
fn history(lines: impl BufRead) -> BTreeMap<String, [Vec<i64>; 2]> {
    type Row = BTreeMap<String, (usize, [i64; 2])>;
    let mut rows = BTreeMap::<usize, Row>::new();
    let mut row = None;
    let mut commit = 0;
    for line in lines.lines() {
        let line = line.unwrap();
        if let Some(time) = line.strip_prefix('@') {
            let hour = time.parse::<usize>().unwrap() / 3600;
            row = Some(rows.entry(hour).or_default());
            commit += 1;
        } else if !line.is_empty() {
            let mut fields = line.splitn(3, '\t');
            let added = fields.next().unwrap();
            if let Some((dir, _)) = fields.nth(1).unwrap().split_once('/') {
                let row = row.as_deref_mut().unwrap();
                let (last, counts) = row.entry(dir.into()).or_default();
                counts[0] += i64::from(*last != commit);
                *last = commit;
                if added != "-" {
                    counts[1] += added.parse::<i64>().unwrap();
                }
            }
        }
    }
    let first = *rows.keys().next().unwrap();
    let len = rows.keys().next_back().unwrap() - first + 1;
    let mut ports = BTreeMap::new();
    for (hour, row) in rows {
        for (dir, (_, [touches, lines])) in row {
            let [counts, added] = ports
                .entry(dir)
                .or_insert_with(|| [vec![0; len], vec![0; len]]);
            counts[hour - first] = touches;
            added[hour - first] = lines;
        }
    }
    ports
}

#[test]
fn commit_hours_recover_a_documentation_delay() {
    use std::fmt::Write;
    let mut log = String::new();
    for i in [21, 11, 10, 7, 4, 3, 1] {
        writeln!(log, "@{}\n2\t0\tsrc/a\n3\t2\tsrc/b\n-\t-\tlogo", i * 3600).unwrap();
        writeln!(log, "@{}\n1\t0\tdocs/a", (i + 2) * 3600).unwrap();
    }
    let ports = history(log.as_bytes());
    let [src, lines] = &ports["src"];
    assert_eq!(&src[..3], &[1, 0, 1]);
    assert_eq!(&lines[..3], &[5, 0, 5]);
    let report = read(&[src, &ports["docs"][0]], LIMITS).unwrap();
    let [link] = report.relations[0].as_deref().unwrap() else {
        panic!("expected a unique delay")
    };
    assert_eq!(
        link.terms
            .iter()
            .map(|t| (t.port, t.offset))
            .collect::<Vec<_>>(),
        [(0, 0), (1, 2)]
    );
}
