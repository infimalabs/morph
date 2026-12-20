use super::*;
use core::mem::size_of;

// A generation identifies all measurements, eligibility and order. The host
// stores the menu once per generation, not one copy per price observation.
type Menu = [Alternative; 5];
type Event = (usize, Price);

#[derive(Default, Debug)]
struct Bill {
    quotes: usize,
    entries: usize,
    rivals: usize,
    range_queries: usize,
    switches: usize,
    wrong: usize,
    ineligible: usize,
}

impl Bill {
    fn scan(&mut self, menu: &Menu) {
        self.entries += menu.len();
        self.rivals += menu.iter().filter(|a| matches!(a, Ready { .. })).count() - 1;
    }

    // Independent direct comparison on the small generated integers.
    fn rank(&mut self, menu: &Menu, p: Price) -> usize {
        self.scan(menu);
        menu.iter()
            .enumerate()
            .filter_map(|(i, a)| match *a {
                Ready { benefit, units } => Some((
                    (units * p.points) as i64 - (benefit * p.units.get()) as i64,
                    i,
                )),
                Disabled => None,
                Unpriced => panic!("incomplete comparison"),
            })
            .min()
            .unwrap()
            .1
    }
}

fn replay(menus: &[Menu], trace: &[Event], restart: usize) -> [Bill; 6] {
    let [
        mut cached,
        mut direct,
        mut id,
        mut fixed,
        mut rebuild,
        mut blind,
    ] = std::array::from_fn(|_| Bill::default());
    let mut held: Option<(usize, Support)> = None;
    let mut last = None;
    let mut initial = None;
    let mut previous = [None; 6];
    for (t, &(generation, p)) in trace.iter().enumerate() {
        let menu = &menus[generation];
        if t == restart {
            // Restore just these words, not a borrowed menu or the last quote.
            let (generation, saved) = held.take().unwrap();
            let Support {
                index,
                lower,
                upper,
                identical,
            } = saved;
            held = Some((
                generation,
                Support {
                    index,
                    lower,
                    upper,
                    identical,
                },
            ));
            last = None;
        }
        direct.quotes += 1;
        let expected = direct.rank(menu, p);
        cached.quotes += 1;
        let answer = match held {
            Some((g, range))
                if g == generation && {
                    cached.range_queries += 1;
                    range.wins(p)
                } =>
            {
                range
            }
            _ => {
                cached.scan(menu);
                cached.scan(menu);
                cached.entries += 1; // selected line at the start of support
                select(menu, p).unwrap()
            }
        };
        held = Some((generation, answer));
        id.quotes += 1;
        let safe = match last {
            Some((input, winner)) if input == (generation, p) => winner,
            _ => id.rank(menu, p),
        };
        last = Some(((generation, p), safe));
        // Price and tune once, but still enforce eligibility at each use.
        let preset = *initial.get_or_insert_with(|| {
            fixed.quotes += 1;
            blind.quotes += 1;
            blind.scan(menu);
            fixed.rank(menu, p)
        });
        fixed.entries += 1;
        let tuned = if matches!(menu[preset], Disabled) {
            fixed.quotes += 1;
            fixed.rank(menu, p)
        } else {
            preset
        };
        let mut reconstructed = None;
        for &(g, q) in &trace[..=t] {
            rebuild.quotes += 1;
            reconstructed = Some(rebuild.rank(&menus[g], q));
        }
        let rebuilt = reconstructed.unwrap();
        assert_eq!([answer.index, safe, rebuilt], [expected; 3]);
        let choices = [answer.index, expected, safe, tuned, rebuilt, preset];
        let bills = [
            &mut cached,
            &mut direct,
            &mut id,
            &mut fixed,
            &mut rebuild,
            &mut blind,
        ];
        for ((bill, choice), prior) in bills.into_iter().zip(choices).zip(&mut previous) {
            bill.wrong += usize::from(choice != expected);
            if matches!(menu[choice], Disabled) {
                bill.ineligible += 1;
            } else {
                bill.switches += usize::from(prior.is_some_and(|i| i != choice));
                *prior = Some(choice);
            }
        }
    }
    [cached, direct, id, fixed, rebuild, blind]
}

#[test]
fn changing_the_quote_is_not_changing_the_menu() {
    let base = [
        action(9, 5),
        action(6, 2),
        action(1, 0),
        action(3, 4),
        action(5, 2),
    ];
    let mut removed = base;
    removed[0] = Disabled;
    let mut rival = base;
    rival[1] = action(6, 0);
    let menus = [base, removed, rival];
    let low = price(1, 2);
    let shock = price(3, 1);
    for m in [base, rival] {
        assert_eq!(pick(&m, low).index, 0);
    }
    assert_ne!(pick(&base, shock).index, pick(&rival, shock).index);
    let steady = [(0, low); 6];
    let trace = [
        (0, low),
        (0, low),
        (0, price(3, 4)),
        (0, price(1, 1)),
        (0, shock),
        (0, price(4, 1)),
        (0, low),
        (1, low),
        (0, low),
        (2, low),
        (2, shock),
        (2, low),
    ];
    for events in [&steady[..1], &steady, &trace] {
        let bills = replay(&menus, events, 2);
        std::println!(
            "{} events: range/direct/last/fixed/history/unchecked {bills:?}",
            events.len()
        );
        let [cached, direct, id, fixed, rebuilt, blind] = bills;
        assert_eq!(cached.switches, direct.switches);
        if events.len() == 1 {
            assert!(direct.rivals < cached.rivals);
        } else if events.len() == steady.len() {
            assert!(cached.rivals < direct.rivals);
            assert!(fixed.rivals < cached.rivals && fixed.wrong == 0);
            assert_eq!(id.rivals, cached.rivals);
        } else {
            assert_eq!(cached.switches, 6);
            assert!(fixed.wrong > 0 && fixed.ineligible == 0);
            assert_eq!(blind.ineligible, 1);
            assert!(rebuilt.rivals > cached.rivals && direct.rivals < cached.rivals);
        }
    }
    std::println!(
        "bytes: menu {} cache {} direct 0 last {} fixed {} history {}",
        size_of::<Menu>(),
        size_of::<(usize, Support)>(),
        size_of::<(Event, usize)>(),
        size_of::<usize>(),
        size_of_val(&trace),
    );
}
