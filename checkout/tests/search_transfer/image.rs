use morph::search::{Cursor, Order, Scope};
use std::{fmt::Write, fs};

// Private fixture format, not an ABI or an authentication mechanism. The
// runner owns this fresh directory. An actual host must authenticate its
// envelope and bind it to the retained view and eligibility evidence.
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
    fs::write(name, image).unwrap();
}

pub fn open<const N: usize>(name: &str, scope: Scope, order: Order) -> Cursor<N> {
    decode(&fs::read_to_string(name).unwrap(), scope, order).unwrap()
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
