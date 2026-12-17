//! Keep the same piece selected while switching its rule or folding the tree.

use super::{
    App, Document, Element, Event, HtmlInputElement, HtmlSelectElement, JsCast, JsValue, Scene,
    clear, element, listen, project, schedule,
};
use crate::scene::tree::{self, board};
use std::cell::RefCell;
use std::fmt::Write;
use std::rc::Rc;

pub(super) struct Controls {
    board: Result<board::Board, String>,
    pub link: HtmlInputElement,
    pub fold: HtmlInputElement,
    layer: Element,
    buttons: Vec<Element>,
    boxes: Vec<[f32; 4]>,
    choice: HtmlSelectElement,
    actions: [Element; 3],
    status: Element,
    arrivals: Element,
    owner: Element,
    next: [Element; 2],
    measure: Element,
}

impl Controls {
    pub fn new(document: &Document) -> Result<Self, JsValue> {
        let get = |id| element(document, id);
        let link: HtmlInputElement = get("tree")?.dyn_into()?;
        link.set_default_value(tree::DEFAULT);
        Ok(Self {
            board: board::Board::parse(tree::DEFAULT).map_err(String::from),
            link,
            fold: get("tree-fold")?.dyn_into()?,
            layer: get("tree-nodes")?,
            buttons: Vec::new(),
            boxes: Vec::new(),
            choice: get("tree-edit")?
                .query_selector("select")?
                .unwrap()
                .dyn_into()?,
            actions: [get("tree-short")?, get("tree-long")?, get("tree-join")?],
            status: get("tree-status")?,
            arrivals: get("tree-arrivals")?,
            owner: get("tree-owner")?,
            next: [get("tree-next-s")?, get("tree-next-l")?],
            measure: get("tree-measure")?,
        })
    }

    pub fn replay(&mut self, fragment: &str) {
        self.board = crate::link::tree(fragment).map(|tree| board::Board::new(tree.unwrap()));
        self.list();
    }

    pub fn load(&mut self) {
        self.board = board::Board::parse(&self.link.value()).map_err(String::from);
        self.list();
    }

    fn list(&mut self) {
        self.layer.set_text_content(None);
        self.buttons.clear();
        self.choice.set_text_content(None);
        let board = match &self.board {
            Err(error) => {
                self.status.set_text_content(Some(error));
                self.owner.set_text_content(None);
                self.arrivals.set_text_content(None);
                for (button, rule) in self.next.iter().zip(['S', 'L']) {
                    button.set_text_content(Some(&format!("{rule} → —")));
                    let _ = button.set_attribute("disabled", "");
                }
                for action in &self.actions {
                    let _ = action.set_attribute("disabled", "");
                }
                return;
            }
            Ok(board) => board,
        };
        let document = self.layer.owner_document().unwrap();
        let owner = board.tree.probe();
        for (i, n) in board.tree.nodes().iter().enumerate() {
            let button = document.create_element("button").unwrap();
            let kind = if n.branch == '.' { "leaf" } else { "fork" };
            let label = format!("{} · {kind} · tick {}", board.path(i), n.tick);
            let _ = button.set_attribute("aria-label", &label);
            let _ = button.set_attribute("title", &label);
            let _ = button.set_attribute("data-index", &i.to_string());
            let _ = button.set_attribute("data-kind", &n.branch.to_string());
            let _ = button.toggle_attribute_with_force("data-owner", i == owner);
            let text = match n.branch {
                '.' => n.tick.to_string(),
                c => format!("{c} {}", n.tick),
            };
            button.set_text_content(Some(&text));
            let _ = self.layer.append_child(&button);
            self.buttons.push(button);
            let option = document.create_element("option").unwrap();
            option.set_text_content(Some(&label));
            let _ = self.choice.append_child(&option);
        }
        let mut arrivals = String::from("Arrivals:");
        for (tick, &count) in board.tree.counts().iter().enumerate() {
            if count != 0 {
                let _ = write!(arrivals, " {tick}");
                if count > 1 {
                    let _ = write!(arrivals, "×{count}");
                }
            }
        }
        self.arrivals.set_text_content(Some(&arrivals));
        let leaf = board.tree.nodes()[owner];
        let cursor = board.tree.probe_cursor();
        let bit = u8::from(cursor.above_third());
        self.owner
            .set_text_content(Some(&format!("At ⅓: tick {} · bit {bit}", leaf.tick)));
        for (button, rule) in self.next.iter().zip(['S', 'L']) {
            let mut route = cursor;
            let next = leaf.tick + route.split(rule).unwrap();
            button.set_text_content(Some(&format!("{rule} → {next}")));
            let _ = button.toggle_attribute_with_force("disabled", leaf.depth == 8);
        }
        self.select(board.selected);
    }

    fn select(&mut self, i: usize) {
        let Ok(board) = &mut self.board else { return };
        let _ = self.buttons[board.selected].remove_attribute("aria-pressed");
        board.selected = i;
        let _ = self.buttons[i].set_attribute("aria-pressed", "true");
        self.choice.set_selected_index(i as i32);
        let n = &board.tree.nodes()[i];
        for (action, branch) in self.actions.iter().zip(['S', 'L', '.']) {
            let _ =
                action.toggle_attribute_with_force("disabled", n.branch == branch || n.depth == 8);
        }
        let capacity = if n.depth == 8 { " · depth limit" } else { "" };
        self.status.set_text_content(Some(&format!(
            "Width ρ⁻ᵏ ≈ {:.6} · k = {}{capacity}",
            tree::width(n.tick),
            n.tick
        )));
    }

    pub fn draw(&mut self, scene: &mut Scene) {
        board::clear(scene);
        let fold = self.fold.value_as_number();
        if let Ok(board) = &mut self.board {
            let (squares, rank) = board.draw(scene, fold / 100.);
            self.measure.set_text_content(Some(&format!(
                "Leaf rank {rank} · width 1 · Σ length² {squares:.5}"
            )));
        } else {
            self.measure.set_text_content(None);
        }
    }

    pub fn place(&mut self, matrix: &[f32; 16], w: f32, h: f32) {
        let Ok(board) = &self.board else { return };
        self.boxes.clear();
        // Keep the selected handle when several project together. Every
        // path remains reachable through the piece selector, even edge on.
        for j in 0..self.buttons.len() {
            let i = (j + board.selected) % self.buttons.len();
            let button = &self.buttons[i];
            let at = project(matrix, board.centers[i].map(|x| x as f32));
            let Some([x, y]) = at else {
                let _ = button.set_attribute("hidden", "");
                continue;
            };
            let (x, y) = ((1. + x) * w / 2., (1. - y) * h / 2.);
            let rect = [x - 19., y - 16., x + 19., y + 16.];
            let visible = clear(&self.boxes, rect);
            let _ = button.toggle_attribute_with_force("hidden", !visible);
            if visible {
                self.boxes.push(rect);
                let _ = button
                    .set_attribute("style", &format!("transform:translate({x:.1}px,{y:.1}px)"));
            }
        }
    }
}

fn change(app: &Rc<RefCell<App>>, f: impl FnOnce(&mut Controls)) {
    let mut page = app.borrow_mut();
    f(&mut page.tree);
    page.stale = true;
    page.unaddressed = true;
    drop(page);
    schedule(app);
}

pub(super) fn bind(app: &Rc<RefCell<App>>, document: &Document) -> Result<(), JsValue> {
    let controls = &app.borrow().tree;
    let select = app.clone();
    listen(&controls.layer, "click", move |e: Event| {
        if let Some(i) = e.target().and_then(|target| {
            target
                .dyn_ref::<Element>()?
                .get_attribute("data-index")?
                .parse()
                .ok()
        }) {
            change(&select, |c| c.select(i));
        }
    })?;
    let pick = app.clone();
    listen(&controls.choice, "input", move |_: Event| {
        change(&pick, |c| c.select(c.choice.selected_index() as usize));
    })?;
    let fold = app.clone();
    listen(&controls.fold, "input", move |_: Event| {
        fold.borrow_mut().stale = true;
        schedule(&fold);
    })?;
    let piece = controls.actions.iter().zip(['S', 'L', '.']);
    let key = controls.next.iter().zip(['S', 'L']);
    for ((button, branch), follow) in piece
        .map(|edit| (edit, false))
        .chain(key.map(|edit| (edit, true)))
    {
        let app = app.clone();
        listen(button, "click", move |_: Event| {
            change(&app, |c| {
                if let Ok(board) = &mut c.board {
                    if follow {
                        board.selected = board.tree.probe();
                    }
                    let word = board.edit(branch).unwrap();
                    if follow {
                        board.selected = board.tree.probe();
                    }
                    c.link.set_value(&word);
                    c.list();
                }
            });
        })?;
    }
    for (id, word) in [
        ("tree-reset", tree::DEFAULT),
        ("tree-a", "SS..."),
        ("tree-b", "LS..."),
    ] {
        let app = app.clone();
        listen(&element(document, id)?.into(), "click", move |_: Event| {
            change(&app, |c| {
                c.link.set_value(word);
                if id == "tree-reset" {
                    c.fold.set_value("0");
                }
                c.load();
            });
        })?;
    }
    Ok(())
}
