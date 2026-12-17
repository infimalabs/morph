# References

[Documentation](README.md) · [Prior work and local contributions](contributions.md)

Find the first author or institution: **[A–C](references/a-c.md)** · **[D–H](references/d-h.md)** · **[I–O](references/i-o.md)** · **[P–Z](references/p-z.md)**.

**Input** means the page uses a theorem, definition, method, dataset or historical attribution. **Check** means the page derives or computes the result here and compares it with the source. An input anywhere takes precedence. Neither label asserts priority. Follow a page link for the claim and its limits.

Entries group copies, preprints and publication records by work, and database entries by collection. Dates identify the cited edition or posting; 2026 for a live collection is the consultation year. Undated notes use n.d. A title link can lead to a stable record even when an older copy linked in the text has moved.

`cargo test --locked --offline --test references` compares these rows with citations in `docs/` and `viz/`. Two sections of one page count as one citing page. The Markdown link check verifies local heading targets separately.

The bibliography check skips local addresses, code repositories, software and standards documentation, licenses and legal notices. It does not contact publishers or assess the mathematical claims.
