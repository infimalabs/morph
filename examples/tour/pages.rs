//! Research pages checked against one recipe. Only the chosen results section is attributed to it.
use super::{Item, decimals, menu, report_checks};

const IMAGES: &str = "cargo run --locked --offline --release --example refine -- --patterns";
const EARTH: &str = "cargo run --locked --offline --release --example flux -- --unattended target/replay/helios/helios-earth.tsv";

pub(super) struct Page {
    pub path: &'static str,
    /// Select this fenced recipe on a page that also contains other experiments.
    recipe: Option<&'static str>,
    pub section: Option<&'static str>,
}

pub(super) const PAGES: &[Page] = &[
    Page {
        path: "docs/research/identities",
        recipe: None,
        section: None,
    },
    Page {
        path: "docs/research/recursive/two/splits.md",
        recipe: None,
        section: Some("## Results"),
    },
    Page {
        path: "docs/research/recursive/boundary-refinement.md",
        recipe: Some(IMAGES),
        section: Some("## What happened"),
    },
    Page {
        path: "docs/research/recursive/unattended.md",
        recipe: Some(EARTH),
        section: Some("## A second operator’s week"),
    },
];

impl Page {
    pub fn item(&self, text: &str) -> Result<Item, String> {
        let mut recipes = menu(text)
            .into_iter()
            .filter(|item| self.recipe.is_none_or(|s| s == item.key));
        match (recipes.next(), recipes.next()) {
            (Some(item), None) => Ok(item),
            _ => Err(format!(
                "{} must quote its checked recipe exactly once",
                self.path
            )),
        }
    }

    pub fn compare<'a>(&self, text: &'a str, output: &str) -> (usize, Vec<&'a str>) {
        match self.section {
            Some(heading) if self.recipe == Some(IMAGES) => images(text, heading, output),
            Some(heading) => report_checks(text, heading, output),
            None => {
                let stated = decimals(text);
                let printed = decimals(output);
                let absent = stated
                    .iter()
                    .copied()
                    .filter(|n| !printed.contains(n))
                    .collect();
                (stated.len(), absent)
            }
        }
    }
}

/// Bind the input and leaf budget to the four policies in the order `refine` prints them.
fn images<'a>(text: &'a str, heading: &str, output: &str) -> (usize, Vec<&'a str>) {
    const HEADER: &str = "| Pattern | Leaves | Uniform | Boundary | Interior | Optimum |";
    let mut lines = text.lines();
    if !lines.any(|line| line == heading) {
        return (0, vec!["missing results section"]);
    }
    let mut section = lines.take_while(|line| !line.starts_with("## "));
    if !section.any(|line| line == HEADER) {
        return (0, vec!["missing image table or policy headings"]);
    }
    let mut measured = output.lines().filter(|line| line.contains(" leaves:"));
    let mut absent = Vec::new();
    let mut count = 0;
    for row in section.skip(1).take_while(|line| line.starts_with('|')) {
        count += 1;
        let mut cells = row.trim_matches('|').split('|').map(str::trim);
        let (Some(image), Some(budget)) = (cells.next(), cells.next()) else {
            absent.push(row);
            continue;
        };
        let errors = cells
            .map(|cell| cell.replace(',', ""))
            .collect::<Vec<_>>()
            .join(", ");
        let expected = format!(
            "{image}, {budget} leaves: squared pixel error (uniform, boundary, interior, optimum) = [{errors}]"
        );
        if !measured
            .next()
            .is_some_and(|line| line.eq_ignore_ascii_case(&expected))
        {
            absent.push(row);
        }
    }
    if count == 0 || measured.next().is_some() {
        absent.push("missing image results");
    }
    (count, absent)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_results_belong_to_their_input_budget_and_policy() {
        let table = "## Results\n\
            | Pattern | Leaves | Uniform | Boundary | Interior | Optimum |\n\
            |---|---:|---:|---:|---:|---:|\n\
            | Diagonal | 16 | 1,234 | 90 | 80 | 70 |";
        let row = table.lines().last().unwrap();
        let output = "diagonal, 16 leaves: squared pixel error (uniform, boundary, interior, optimum) = [1234, 90, 80, 70]";
        assert_eq!(images(table, "## Results", output), (1, vec![]));
        for wrong in [
            output.replace("diagonal", "weave"),
            output.replace("16 leaves", "64 leaves"),
            output.replace("90, 80", "80, 90"),
        ] {
            assert_eq!(images(table, "## Results", &wrong), (1, vec![row]));
        }
    }
}
