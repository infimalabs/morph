//! Compare exact hits on the same receipts. A larger allowance does not
//! change the hit count. No reader crosses a file boundary.
use morph::experimental::stream::{Growing, OrderLimit, Reader};

#[derive(Default)]
struct Scores {
    issued: usize,
    exact: usize,
    within: usize,
    loss: u128,
}

impl Scores {
    fn settle(&mut self, error: Option<u64>, allowance: u64) {
        if let Some(e) = error {
            self.issued += 1;
            self.exact += usize::from(e == 0);
            self.within += usize::from(e <= allowance);
            self.loss += u128::from(e);
        }
    }
}

fn compare<T: Copy, const N: usize>(name: &str, rows: &[[T; N]], count: impl Fn(T) -> i64) {
    for port in 0..N {
        // One test beyond the fixed reader's sixteen training counts.
        let mut growing = Growing::new(17).unwrap();
        let mut fixed = Reader::new(8, 0).unwrap();
        let (mut a, mut b) = (Scores::default(), Scores::default());
        let (mut full, mut largest, mut widest) = (0, 0, 0);
        for row in rows {
            let y = count(row[port]);
            let limits = growing.limits();
            assert!(limits.retained <= 17);
            full += usize::from(limits.order_limit == OrderLimit::Capacity);
            if limits.order_limit == OrderLimit::Held {
                largest = largest.max(limits.order);
                widest = widest.max(limits.error);
            }
            let expected = growing.forecast().map(|v| v.abs_diff(y));
            let score = growing.push(y);
            assert_eq!(score, expected);
            a.settle(score, limits.error);
            b.settle(fixed.forecast().map(|v| v.abs_diff(y)), 0);
            fixed.push(y);
        }
        println!(
            "{name} channel {}, {} ticks: growing exact/within/issued/loss {}/{}/{}/{}, fixed exact/issued/loss {}/{}/{}, max held {largest}, allowance {widest}, capacity {full}",
            port + 1,
            rows.len(),
            a.exact,
            a.within,
            a.issued,
            a.loss,
            b.exact,
            b.issued,
            b.loss
        );
    }
}

#[test]
#[ignore = "pipe verified Rennes CSV on stdin"]
fn growing_rennes() {
    let rows = super::super::rennes::recording();
    assert_eq!(rows.len(), 5000);
    compare("Rennes", &rows, |y| y);
}

#[test]
#[ignore = "pipe verified datatraining.txt then datatest2.txt on stdin"]
fn growing_office() {
    let (first, later) = super::office_rows();
    for (name, rows) in [("first", first), ("later", later)] {
        compare(name, &rows, |x| (x * 1000.).round() as i64);
    }
}
