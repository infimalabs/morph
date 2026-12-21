use super::model::{Check, Rules, TIMEOUT, View, fee};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Scope {
    pub base: [&'static str; 2],
    pub proposals: [&'static str; 2],
    pub sections: [usize; 2],
    pub roster: [u8; 2],
    pub epoch: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Attempt {
    pub id: usize,
    review: u64,
    scope: Scope,
    pub check: Check,
    due: u8,
    price: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reply(pub Attempt, pub usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Image {
    review: u64,
    pub scope: Scope,
    view: View,
    ends_at: u8,
    rules: Rules,
    pub pending: Option<Attempt>,
}

impl Image {
    pub fn view_at(self, now: u8) -> View {
        let mut view = self.view;
        view.ticks = view.ticks.min(self.ends_at.saturating_sub(now));
        view
    }
}

// This generated host owns the current accepted image and issued debits.
// Copies held by a receiver confer neither issue nor publication rights.
pub struct Journal {
    latest: Image,
    debits: Vec<Attempt>,
    pub verifications: u64,
}

impl Journal {
    pub fn open(review: u64, scope: Scope, view: View, rules: Rules) -> Self {
        Self {
            latest: Image {
                review,
                scope,
                view,
                ends_at: view.ticks,
                rules,
                pending: None,
            },
            debits: Vec::new(),
            verifications: 0,
        }
    }

    pub fn save(&self) -> Image {
        self.latest
    }

    pub fn paid(&self) -> u64 {
        self.debits.iter().map(|a| a.price).sum()
    }

    pub fn issued(&self) -> usize {
        self.debits.len()
    }

    pub fn restore(&mut self, image: Image, current: Scope, rules: Rules) -> Option<Image> {
        self.verifications += 1;
        (image == self.latest
            && image.scope == current
            && image.rules == rules
            && image
                .pending
                .is_none_or(|a| self.debits.get(a.id) == Some(&a)))
        .then_some(image)
    }

    pub fn issue(
        &mut self,
        image: Image,
        current: Scope,
        check: Check,
        now: u8,
    ) -> Option<Attempt> {
        let image = self.restore(image, current, image.rules)?;
        if image.pending.is_some() || !image.view_at(now).offered(check, image.rules) {
            return None;
        }
        let attempt = Attempt {
            id: self.debits.len(),
            review: image.review,
            scope: current,
            check,
            due: now + 1,
            price: fee(check, image.rules),
        };
        self.debits.push(attempt);
        self.latest.pending = Some(attempt);
        Some(attempt)
    }

    pub fn receive(
        &mut self,
        image: Image,
        current: Scope,
        reply: Option<Reply>,
        now: u8,
    ) -> Option<View> {
        let image = self.restore(image, current, image.rules)?;
        let attempt = image.pending?;
        let row = match reply {
            Some(Reply(bound, row)) if bound == attempt && row < TIMEOUT && now <= attempt.due => {
                row
            }
            None if now >= attempt.due => TIMEOUT,
            _ => return None,
        };
        if now <= image.ends_at
            && let Some(view) = image.view.observe(attempt.check, row, image.rules)
        {
            self.latest.view = view;
            self.latest.pending = None;
            return Some(self.latest.view_at(now));
        } else if row == TIMEOUT {
            // No timely answer under the bound model. Close the attempt
            // and the buying window, not the obligation.
            self.latest.view.ticks = 0;
            self.latest.pending = None;
        }
        None
    }
}
