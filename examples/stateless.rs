//! Set a size from an input with and without reading the size held now, and
//! count what each moves.
//!
//! ```sh
//! cargo run --locked --offline --release --example stateless
//! ```

#[path = "stateless/rules.rs"]
mod rules;
#[cfg(test)]
#[path = "stateless/tests.rs"]
mod tests;

use rules::Rule;
use std::{error::Error, fs, path::Path};

/// Lines of every file that arrive at each tick, and the bytes one worker
/// reads in a tick.
const BLOCK: usize = 8;
const RATE: u64 = 64;
/// The widths tried on caller-supplied file arrivals.
const WIDTHS: [u64; 6] = [1, 2, 4, 8, 16, 32];
/// The width of the made-up tables.
const WIDTH: u64 = 8;
/// What the made-up input gains each tick, and the most its wobble adds.
const DRIFTS: [u64; 4] = [0, 1, 2, 8];
const WOBBLES: [u64; 4] = [0, 2, 8, 32];
/// Ticks of each made-up input.
const TICKS: u64 = 256;
/// The positions a unit wobble is tried at, and the ticks it lasts.
const RANGE: u64 = 64;
const WOBBLE_TICKS: usize = 100;

/// The workers that would read each tick's arrivals within the tick, when
/// every text file directly inside the folder sends its next `BLOCK` lines.
fn files(folder: &Path) -> Result<Vec<u64>, Box<dyn Error>> {
    let mut bytes = Vec::<u64>::new();
    for entry in fs::read_dir(folder)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let path = entry.path();
        let text = fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        for (line, text) in text.split_inclusive('\n').enumerate() {
            let tick = line / BLOCK;
            if bytes.len() <= tick {
                bytes.push(0);
            }
            bytes[tick] += text.len() as u64;
        }
    }
    if bytes.is_empty() {
        return Err("directory has no nonempty text files".into());
    }
    for count in &mut bytes {
        *count = count.div_ceil(RATE);
    }
    Ok(bytes)
}

/// A made-up input: `drift` more each tick, plus a whole number from zero to
/// `wobble` drawn from a fixed sequence.
fn made_up(drift: u64, wobble: u64) -> Vec<u64> {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let value = |tick: u64| {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        drift * tick + (state >> 33) % (wobble + 1)
    };
    (0..=TICKS).map(value).collect()
}

/// The input standing at `at`, then stepping up one and back for `ticks`.
fn wobble(at: u64, ticks: usize) -> Vec<u64> {
    (0..=ticks).map(|tick| at + (tick % 2) as u64).collect()
}

fn moved(rule: Rule, path: &[u64]) -> u128 {
    let (&before, inputs) = path.split_first().expect("a first value");
    rules::moved(rule, before, inputs).expect("a rule that can be followed")
}

/// What the rules move over one path at one width.
struct Row {
    turns: usize,
    /// The longest one-way run.
    longest: u64,
    exact: u128,
    held: u128,
    bound: u128,
    /// The least and the most a grid moves among its offsets, each with the
    /// first offset that gives it.
    grids: [(u128, u64); 2],
    /// The tick by which holders begun anywhere agree, counting from one.
    agree: Option<usize>,
}

/// Panics if a row breaks either statement the note proves of it.
fn row(path: &[u64], width: u64) -> Row {
    let hold = Rule::Hold {
        under: 0,
        over: width,
    };
    let step = width + 1;
    let runs = rules::runs(path[0], &path[1..]);
    let turns = runs.len();
    let longest = runs.iter().copied().max().unwrap_or(0);
    let bound = rules::saving_bound(&runs, width);
    let agree = rules::spanned(path, width).map(|tick| tick + 1);
    let (exact, held) = (moved(Rule::Exact, path), moved(hold, path));
    let (mut least, mut most, mut every) = ((u128::MAX, 0), (0, 0), 0);
    for offset in 0..step {
        let grid = moved(Rule::Grid { step, offset }, path);
        if grid < least.0 {
            least = (grid, offset);
        }
        if grid > most.0 {
            most = (grid, offset);
        }
        every += grid;
    }
    assert!(held <= exact && exact - held <= bound);
    assert_eq!(every, u128::from(step) * exact);
    Row {
        turns,
        longest,
        exact,
        held,
        bound,
        grids: [least, most],
        agree,
    }
}

/// A grid's travel with the offset that gave it.
fn placed((travel, offset): (u128, u64)) -> String {
    format!("{} at {offset}", count(travel))
}

/// A whole number with its thousands marked.
fn count(value: u128) -> String {
    let digits = value.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            out.push(',');
        }
        out.push(digit);
    }
    out
}

fn agreed(agree: Option<usize>, ticks: usize) -> String {
    match agree {
        Some(tick) => format!("tick {tick}"),
        None => format!("not in {ticks}"),
    }
}

fn arrivals(path: &[u64]) {
    let ticks = path.len();
    let rows = WIDTHS.map(|width| (width, row(path, width)));
    let (_, first) = &rows[0];
    println!(
        "\nfile arrivals\n  {ticks} ticks; exact following travels {} in {} one-way runs, the longest {}",
        count(first.exact),
        first.turns,
        first.longest,
    );
    println!("  width    held   saved  at most   grid least    grid most  holders agree by");
    for (width, row) in rows {
        println!(
            "  {width:>5}  {:>6}  {:>6}  {:>7}  {:>11}  {:>11}  {}",
            count(row.held),
            count(row.exact - row.held),
            count(row.bound),
            placed(row.grids[0]),
            placed(row.grids[1]),
            agreed(row.agree, ticks),
        );
    }
}

fn drifting() {
    println!(
        "\nmade-up input, {TICKS} ticks: a drift each tick plus a wobble of zero to the stated \
         most, drawn\nfrom a fixed sequence; width {WIDTH}"
    );
    println!(
        "  drift  wobble  runs   exact    held  held/exact  at most saved   grid least    grid most"
    );
    for drift in DRIFTS {
        for most in WOBBLES {
            let path = made_up(drift, most);
            let row = row(&path, WIDTH);
            let share = match row.exact {
                0 => "-".to_owned(),
                exact => format!("{}%", row.held * 100 / exact),
            };
            println!(
                "  {drift:>5}  {most:>6}  {:>4}  {:>6}  {:>6}  {share:>10}  {:>13}  {:>11}  {:>11}",
                row.turns,
                count(row.exact),
                count(row.held),
                count(row.bound),
                placed(row.grids[0]),
                placed(row.grids[1]),
            );
        }
    }
}

/// A unit wobble at every position of the range, under each rule.
fn wobbling() {
    let step = WIDTH + 1;
    let grid = Rule::Grid { step, offset: 0 };
    let hold = Rule::Hold {
        under: 0,
        over: WIDTH,
    };
    let each = |rule| -> Vec<u128> {
        let at = |at| moved(rule, &wobble(at, WOBBLE_TICKS));
        (0..RANGE).map(at).collect()
    };
    let (exact, grids, held) = (each(Rule::Exact), each(grid), each(hold));
    let paying = grids.iter().filter(|&&moved| moved > 0).count();
    let dearest = grids.iter().copied().max().expect("a position");
    let floor = u128::from(RANGE - WIDTH) * WOBBLE_TICKS as u128;
    let total = |moved: &[u128]| count(moved.iter().sum());
    assert!(grids.iter().sum::<u128>() >= floor);
    println!(
        "\na wobble of one, {WOBBLE_TICKS} ticks, at each of {RANGE} positions; width {WIDTH}\n  \
         exact following moves {} at every position, {} in all\n  \
         a grid of step {step} moves {} at {paying} positions and nothing at {}, {} in all; \
         any rule reading\n    only the input and staying within the width moves at least {} \
         in all\n  holding moves at most {} at a position, {} in all",
        count(exact[0]),
        total(&exact),
        count(dearest),
        RANGE as usize - paying,
        total(&grids),
        count(floor),
        held.iter().max().expect("a position"),
        total(&held),
    );
}

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let paths = match args.next() {
        None => None,
        Some(flag) if flag == "--files" => {
            let Some(path) = args.next().filter(|_| args.next().is_none()) else {
                return Err("usage: stateless [--files DIRECTORY]".into());
            };
            Some(files(Path::new(&path))?)
        }
        Some(_) => return Err("usage: stateless [--files DIRECTORY]".into()),
    };

    println!(
        "A size follows an input. Exact: the size is the input. Grid: the least point of a \
         grid at or\nabove the input, read from the input alone. Held: the size there is now \
         while that is no lower\nthan the input and at most the width above it, else the \
         nearer of those. Every figure is the\ndistance the size travels; each rule begins on \
         its own size for the first input, and the way\nthere is not counted. Saved is exact \
         less held; at most is the width or the run's length,\nwhichever is less, summed over \
         the input's one-way runs. Grid least and most use uncapped targets at step width + 1;\nthese \
         are over its offsets, each with the first offset that gives it, and summed\nover \
         them it moves the step times exact. The program checks both on every row. Holders \
         agree\nby: the tick from which two holders begun at any two sizes are sure to hold \
         the same."
    );
    if let Some(paths) = paths {
        arrivals(&paths);
    } else {
        drifting();
        wobbling();
    }
    Ok(())
}
