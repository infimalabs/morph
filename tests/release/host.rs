use super::evidence::{Binding, Decision, Edit, Scope, View};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Permit(u8);

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Image<'a> {
    generation: u8,
    view: View<'a>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal {
    Fence,
    Scope,
    Image,
    Evidence,
    Admission,
    Spent,
}

pub struct Host<'a> {
    scope: &'a Scope,
    generation: u8,
    fence: u8,
    active: Option<Permit>,
    approved: Option<Image<'a>>,
    pub bytes: String,
    pub satisfied: u8,
    pub writes: usize,
}

impl<'a> Host<'a> {
    pub fn new(scope: &'a Scope) -> Self {
        Self {
            scope,
            generation: 0,
            fence: 0,
            active: None,
            approved: None,
            bytes: scope.input.base.into(),
            satisfied: scope.input.needs,
            writes: 0,
        }
    }

    pub fn fence(&mut self) -> Permit {
        self.fence += 1;
        let permit = Permit(self.fence);
        self.active = Some(permit);
        permit
    }

    pub fn stop(&mut self) {
        self.active = None;
    }

    pub fn revise(&mut self, scope: &'a Scope) {
        self.stop();
        self.scope = scope;
    }

    pub fn binding(&self, old: &'a Scope) -> Binding<'a> {
        Binding::current(old, self.scope)
    }

    pub fn checkpoint(&mut self, view: View<'a>) -> Image<'a> {
        assert_eq!(view.scope(), Some(self.scope));
        self.generation += 1;
        let image = Image {
            generation: self.generation,
            view,
        };
        self.approved = Some(image);
        image
    }

    pub fn resume(&mut self, image: Image<'a>) -> Result<(View<'a>, Permit), Refusal> {
        if self.active.is_some() {
            return Err(Refusal::Fence);
        }
        if self.approved != Some(image) {
            return Err(Refusal::Image);
        }
        if self.writes != 0 {
            return Err(Refusal::Spent);
        }
        let old = image.view.scope().unwrap();
        let view = if old == self.scope {
            image.view
        } else {
            image.view.keep(self.binding(old))
        };
        Ok((view, self.fence()))
    }

    pub fn publish(&mut self, permit: Permit, evidence: View<'_>) -> Result<(), Refusal> {
        if self.active != Some(permit) {
            return Err(Refusal::Fence);
        }
        if self.writes != 0 {
            return Err(Refusal::Spent);
        }
        if evidence.scope() != Some(self.scope) {
            return Err(Refusal::Scope);
        }
        if evidence.decision() != Decision::Recommend {
            return Err(Refusal::Evidence);
        }
        let input = &self.scope.input;
        if self.bytes != input.base || self.satisfied & input.needs != input.needs {
            return Err(Refusal::Admission);
        }
        let next = compose(&self.bytes, input.ordered).ok_or(Refusal::Admission)?;
        let rules = input.rules;
        let ceiling = if rules.latched {
            rules.base_ceiling
        } else {
            rules.ceiling
        };
        if next != input.post || next.lines().count() > ceiling.saturating_sub(rules.debt) {
            return Err(Refusal::Admission);
        }
        self.bytes = next;
        self.writes += 1;
        Ok(())
    }
}

fn compose(base: &str, ordered: [Edit; 2]) -> Option<String> {
    let mut bytes = base.to_owned();
    for Edit(before, after) in ordered {
        bytes.strip_prefix(before)?;
        bytes.replace_range(..before.len(), after);
    }
    Some(bytes)
}
