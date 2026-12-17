type Edge = (usize, usize);

pub(super) struct Forest<'a> {
    edges: &'a [Edge],
    // Discovery order, reversed for elimination. Root has no entering edge.
    order: Vec<usize>,
    parent: Vec<Option<(usize, usize)>>,
    pub(super) meters: Vec<usize>,
}

impl<'a> Forest<'a> {
    pub(super) fn new(n: usize, edges: &'a [Edge]) -> Self {
        let mut neighbors = vec![Vec::new(); n];
        for (e, &(u, v)) in edges.iter().enumerate() {
            neighbors[u].push((v, e));
            neighbors[v].push((u, e));
        }
        let mut visited = vec![false; n];
        let mut tree = vec![false; edges.len()];
        let mut parent = vec![None; n];
        let mut order = Vec::with_capacity(n);
        for r in 0..n {
            if visited[r] {
                continue;
            }
            visited[r] = true;
            let mut cursor = order.len();
            order.push(r);
            while cursor < order.len() {
                let u = order[cursor];
                cursor += 1;
                for &(v, e) in &neighbors[u] {
                    if !visited[v] {
                        visited[v] = true;
                        tree[e] = true;
                        parent[v] = Some((u, e));
                        order.push(v);
                    }
                }
            }
        }
        let meters = tree
            .iter()
            .enumerate()
            .filter_map(|(e, &t)| (!t).then_some(e))
            .collect();
        Self {
            edges,
            order,
            parent,
            meters,
        }
    }

    // delta is scratch (initially end inventory minus start); discard output on error.
    pub(super) fn recover(
        &self,
        delta: &mut [i128],
        measured: &[i64],
        out: &mut [i64],
    ) -> Result<(), &'static str> {
        if delta.len() != self.parent.len()
            || measured.len() != self.meters.len()
            || out.len() != self.edges.len()
        {
            return Err("observation shape mismatch");
        }
        for (&e, &f) in self.meters.iter().zip(measured) {
            let (u, v) = self.edges[e];
            delta[u] += i128::from(f);
            delta[v] -= i128::from(f);
            out[e] = f;
        }
        for &v in self.order.iter().rev() {
            let r = delta[v];
            match self.parent[v] {
                Some((u, e)) => {
                    out[e] = i64::try_from(if self.edges[e].1 == v { r } else { -r })
                        .map_err(|_| "net transfer exceeds meter range")?;
                    delta[u] += r;
                }
                None if r != 0 => return Err("unbalanced component"),
                None => (),
            }
        }
        Ok(())
    }
}
