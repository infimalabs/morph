use serde_json::Value;
use std::cell::RefCell;

pub const FULL_BYTES: usize = 100_000;

#[derive(Default, Debug)]
struct Bill {
    reads: Vec<u64>,
    validated: Vec<usize>,
    redactions: usize,
    projected: Vec<String>,
    offered: Vec<String>,
    citations: Vec<u64>,
    payload: usize,
    staged: usize,
}

thread_local! { static BILL: RefCell<Bill> = RefCell::default(); }

pub fn stage(bytes: usize) {
    BILL.with_borrow_mut(|b| b.staged += bytes);
}
pub fn read(bytes: u64) {
    BILL.with_borrow_mut(|b| b.reads.push(bytes));
}
pub fn validate(bytes: usize) {
    BILL.with_borrow_mut(|b| b.validated.push(bytes));
}
pub fn redact() {
    BILL.with_borrow_mut(|b| b.redactions += 1);
}
pub fn project(key: &str, payload: usize) {
    BILL.with_borrow_mut(|b| {
        b.projected.push(key.to_owned());
        b.payload += payload;
    });
}
pub fn offer(key: &str) {
    BILL.with_borrow_mut(|b| b.offered.push(key.to_owned()));
}
pub fn cite(seq: u64) {
    BILL.with_borrow_mut(|b| b.citations.push(seq));
}

fn take() -> (Bill, Vec<usize>) {
    (BILL.take(), wire::output::PROJECTION_WIDTHS.take())
}

pub fn compare(label: &str, words: &[String], run: impl Fn(bool) -> Value) -> Value {
    let path = option(words, "--export");
    let observe = |lazy| {
        take();
        let answer = run(lazy);
        let (bill, widths) = take();
        let export = path.map(|file| {
            let bytes = std::fs::read(file).unwrap();
            std::fs::remove_file(file).unwrap();
            bytes
        });
        (answer, export, bill, widths)
    };
    let (eager, original, old, charges) = observe(false);
    let (lazy, exported, new, widths) = observe(true);
    assert_eq!(eager, lazy, "{label}");
    assert_eq!(original, exported);
    assert_eq!(old.reads, new.reads);
    assert_eq!(old.validated, new.validated);
    assert_eq!(old.offered, new.offered);
    assert_eq!(charges, widths);
    assert_eq!(new.offered.len(), widths.len());
    assert_eq!(new.projected, new.offered, "no speculative transformation");
    assert!(old.citations.starts_with(&new.citations));
    assert!(new.payload <= old.payload);
    assert_eq!(new.staged, 0);
    if !new.projected.is_empty() {
        assert!(old.staged > 0);
    }
    if words[0] == "session" {
        assert_eq!(new.redactions, new.projected.len());
        assert!(new.redactions <= old.redactions);
    }
    if label == "deep" || label == "byte stop" {
        assert!(old.projected.len() > new.projected.len());
        if label == "byte stop" {
            assert!(old.citations.len() > new.citations.len());
        }
    }
    if label == "full" || label == "tiny" {
        assert_eq!(old.projected, new.projected);
    }
    println!(
        "projection bill: {} {label} | tape reads {} ({} B) | validation {} | redactions {}->{} | clips or projections {}->{} | citations {}->{} | sanitized bytes {}->{} | staged row slots {}->{} B | encodings {}",
        words[0],
        new.reads.len(),
        new.reads.iter().sum::<u64>(),
        new.validated.iter().sum::<usize>(),
        old.redactions,
        new.redactions,
        old.projected.len(),
        new.projected.len(),
        old.citations.len(),
        new.citations.len(),
        old.payload,
        new.payload,
        old.staged,
        new.staged,
        widths.len()
    );
    let result = if let Some(bytes) = exported {
        serde_json::from_slice(&bytes).unwrap()
    } else {
        lazy
    };
    let page = result.get("page").unwrap_or(&result);
    if let Some(rows) = page["rows"].as_array() {
        let stop = &page["omission"];
        let population = stop["population"]
            .as_u64()
            .map_or(rows.len(), |n| n as usize);
        assert_eq!(widths.len(), rows.len() + usize::from(!stop.is_null()));
        if !stop.is_null() {
            assert_eq!(
                stop["shown_bytes"],
                widths[..rows.len()].iter().sum::<usize>()
            );
            assert_eq!(stop["next_bytes"], widths[rows.len()]);
            assert_eq!(stop["withheld"], population - rows.len());
            assert_eq!(
                option(&resume(&result), "--after"),
                new.offered.last().map(String::as_str)
            );
        }
        print!("paid widths: {population}");
        for width in widths {
            print!(" {width}");
        }
        println!();
    }
    result
}

pub fn resume(answer: &Value) -> Vec<String> {
    let page = answer.get("page").unwrap_or(answer);
    serde_json::from_value(page["omission"]["continuation"].clone()).unwrap()
}

pub fn option<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    args.windows(2)
        .find(|p| p[0] == flag)
        .map(|p| p[1].as_str())
}

pub fn set(args: &mut Vec<String>, flag: &str, value: impl ToString) {
    if let Some(index) = args.iter().position(|s| s == flag) {
        args[index + 1] = value.to_string();
    } else {
        args.extend([flag.to_owned(), value.to_string()]);
    }
}

pub fn parse(words: &[String]) -> clap::ArgMatches {
    crate::cli::command()
        .try_get_matches_from(std::iter::once("spice").chain(words.iter().map(String::as_str)))
        .unwrap()
}
