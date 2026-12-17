//! Distinct addressed layouts at a common aggregate boundary.
use super::{Partition, within};

type Table = [[u64; 2]; 2];
const START: Table = [[1, 1], [1, 1]];
const GRANT: u64 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Margins {
    rows: [u64; 2],
    cols: [u64; 2],
}

fn margins(table: Table) -> Margins {
    Margins {
        rows: table.map(|row| row[0] + row[1]),
        cols: std::array::from_fn(|col| table[0][col] + table[1][col]),
    }
}

fn recover(read: Margins, first: u64) -> Table {
    let right = read.rows[0] - first;
    let below = read.cols[0] - first;
    [[first, right], [below, read.rows[1] - below]]
}

fn det([[a, b], [c, d]]: Table) -> i128 {
    i128::from(a) * i128::from(d) - i128::from(b) * i128::from(c)
}

fn change(base: Table, row: usize) -> [u64; 2] {
    let mut proposal = base[row];
    proposal[row] += 1;
    proposal[1 - row] -= 1;
    proposal
}

fn stage([first, second]: [usize; 2]) -> [Table; 2] {
    let mut private = START;
    private[first] = change(START, first);
    let intermediate = private;
    private[second] = change(START, second);
    // Atomic observers see only START and private at this boundary.
    [intermediate, private]
}

fn owners(table: Table) -> [(usize, usize); GRANT as usize] {
    let read = margins(table);
    let root_ends = [read.rows[0], read.rows[0] + read.rows[1]];
    let root = within(GRANT, &root_ends).unwrap();
    let child_ends = std::array::from_fn::<_, 2, _>(|row| [table[row][0], read.rows[row]]);
    let children =
        std::array::from_fn::<_, 2, _>(|i| Partition::from_ends(&child_ends[i]).unwrap());
    std::array::from_fn(|slot| {
        let (row, local) = root.locate(slot as u64).unwrap();
        let (col, offset) = children[row].locate(local).unwrap();
        let back = children[row].rank((col, offset)).unwrap();
        assert_eq!(root.rank((row, back)), Some(slot as u64));
        (row, col)
    })
}

pub(super) fn run() {
    let before = owners(START);
    println!(
        "No edits: {:?}; marked first cell={}; det={}; route={before:?}",
        margins(START),
        START[0][0],
        det(START)
    );
    for order in [[0, 1], [1, 0]] {
        let [private, commit] = stage(order);
        let read = margins(commit);
        let first = commit[0][0];
        let route = owners(commit);
        let moved = before.iter().zip(&route).filter(|(a, b)| a != b).count();
        println!(
            "Actors {order:?}; committed: {read:?}; marked first cell={first}; det={}; route={route:?}; {moved} of {GRANT} slots moved",
            det(commit)
        );
        println!("From the margins and that mark: {:?}", recover(read, first));
        println!(
            "If observers see the private intermediate: {:?}; marked first cell={}",
            margins(private),
            private[0][0]
        );
    }
    println!(
        "Kernel generator [[1,-1],[-1,1]]; zero extra reads leave ranks 1 and 2 aliased, one marked cell recovers the table."
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_joint_boundary_hides_the_edit_only_from_the_aggregate() {
        let initial = margins(START);
        assert_eq!(owners(START), [(0, 0), (0, 1), (1, 0), (1, 1)]);
        assert_eq!(det(START), 0); // nonzero table of rank one
        for (order, cols, mark) in [([0, 1], [3, 1], 2), ([1, 0], [1, 3], 1)] {
            let [private, commit] = stage(order);
            assert_eq!(
                margins(private),
                Margins {
                    rows: initial.rows,
                    cols
                }
            );
            assert_eq!(private[0][0], mark);
            assert_eq!(margins(commit), initial);
            assert_eq!(owners(commit), [(0, 0), (0, 0), (1, 1), (1, 1)]);
            assert_eq!(det(commit), 4);
            assert_eq!(commit[0][0], 2);
            for row in 0..2 {
                for col in 0..2 {
                    let relabel = |table: Table| {
                        std::array::from_fn(|r| std::array::from_fn(|c| table[r ^ row][c ^ col]))
                    };
                    assert_eq!(margins(relabel(START)), margins(relabel(commit)));
                }
            }
        }
    }

    #[test]
    fn a_single_mark_resolves_every_table_in_this_margin_fiber() {
        let read = margins(START);
        let candidates = (0..=2)
            .flat_map(|a| (0..=2).map(move |b| [a, b]))
            .flat_map(|row| (0..=2).flat_map(move |a| (0..=2).map(move |b| [row, [a, b]])));
        let mut count = 0;
        for table in candidates.filter(|&table| margins(table) == read) {
            assert_eq!(recover(read, table[0][0]), table);
            count += 1;
        }
        assert_eq!(count, 3);
    }
}
