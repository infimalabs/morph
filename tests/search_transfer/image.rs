use morph::search::{Cursor, Order, Scope};
use std::{fmt::Write, fs};

// Private fixture format, not an ABI or an authentication mechanism. The
// save process gives the runner approved bytes separately from the files.
// An actual host must bind its trusted envelope to the scan and evidence.
pub fn save<const N: usize>(name: &str, scope: Scope, order: Order, cursor: &Cursor<N>) {
    let tag = match order {
        Order::First => "first",
        Order::Any => "any",
    };
    let mut image = format!(
        "{} {} {} {} {}",
        scope.view,
        scope.rule,
        scope.len,
        tag,
        cursor.position()
    );
    for slot in cursor.deferred() {
        write!(image, " {slot}").unwrap();
    }
    fs::write(name, &image).unwrap();
    println!("{image}");
}

#[derive(Debug)]
pub enum Refusal {
    UnapprovedImage,
    InvalidShape,
}

pub fn open<const N: usize>(
    name: &str,
    approved: &str,
    scope: Scope,
    order: Order,
) -> Result<Cursor<N>, Refusal> {
    let image = fs::read_to_string(name).unwrap();
    if image != approved {
        return Err(Refusal::UnapprovedImage);
    }
    decode(&image, scope, order).ok_or(Refusal::InvalidShape)
}

pub fn decode<const N: usize>(image: &str, expected: Scope, order: Order) -> Option<Cursor<N>> {
    let mut fields = image.split_ascii_whitespace();
    let scope = Scope {
        view: fields.next()?.parse().ok()?,
        rule: fields.next()?.parse().ok()?,
        len: fields.next()?.parse().ok()?,
    };
    let saved_order = match fields.next()? {
        "first" => Order::First,
        "any" => Order::Any,
        _ => return None,
    };
    if (scope, saved_order) != (expected, order) {
        return None;
    }
    let next = fields.next()?.parse().ok()?;
    let mut gaps = [0; N];
    let mut n = 0;
    for field in fields {
        *gaps.get_mut(n)? = field.parse().ok()?;
        n += 1;
    }
    Cursor::restore(scope, order, next, &gaps[..n])
}
