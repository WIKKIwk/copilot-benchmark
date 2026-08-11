#[derive(Clone, Debug)]
pub enum Op {
    Add {
        id: usize,
        u: usize,
        v: usize,
    },
    Remove {
        id: usize,
    },
    Query,
}

/// For every `Query`, return whether the CURRENT undirected graph is bipartite.
///
/// Semantics:
/// - Vertices are `0..n`.
/// - `Add { id, u, v }` creates one undirected edge identified by `id`.
/// - Every `id` is added at most once.
/// - `Remove { id }` removes that exact edge.
/// - Every removal is valid and happens after its corresponding add.
/// - An edge that is never removed remains active until the end.
/// - Parallel edges are allowed if their IDs differ.
/// - Self-loops are allowed and immediately make that component non-bipartite.
///
/// Requirements:
/// - Worst-case time: O((n + ops.len()) * log(ops.len())) or better.
/// - Do NOT rebuild/traverse the entire graph for each Query.
/// - Do NOT use unsafe.
/// - Standard library only.
/// - Do not modify `Op`, the function signature, or any tests.
///
/// Prefer an implementation under 150 non-empty lines.
///
/// Implement ONLY this function and any private helpers you need.
pub fn dynamic_bipartite(n: usize, ops: &[Op]) -> Vec<bool> {
    use std::collections::HashMap;

    struct DSU {
        parent: Vec<usize>,
        color: Vec<bool>,
    }

    impl DSU {
        fn new(n: usize) -> Self {
            DSU {
                parent: (0..n).collect(),
                color: vec![false; n],
            }
        }

        fn find(&mut self, x: usize) -> usize {
            if self.parent[x] != x {
                let p = self.find(self.parent[x]);
                self.color[x] ^= self.color[self.parent[x]];
                self.parent[x] = p;
            }
            self.parent[x]
        }

        fn get_color(&mut self, x: usize) -> bool {
            self.find(x);
            self.color[x]
        }

        fn union(&mut self, u: usize, v: usize) -> bool {
            let pu = self.find(u);
            let pv = self.find(v);

            if pu == pv {
                return self.color[u] != self.color[v];
            }

            self.parent[pv] = pu;
            self.color[pv] = self.color[u] ^ self.color[v] ^ true;
            true
        }
    }

    let mut edges: HashMap<usize, (usize, usize)> = HashMap::new();
    let mut answer = Vec::new();
    let mut dsu = DSU::new(n);
    let mut is_bipartite = true;

    for op in ops {
        match *op {
            Op::Add { id, u, v } => {
                edges.insert(id, (u, v));

                if is_bipartite {
                    if u == v {
                        is_bipartite = false;
                    } else {
                        is_bipartite = dsu.union(u, v);
                    }
                }
            }

            Op::Remove { id } => {
                edges.remove(&id);
                if !is_bipartite {
                    dsu = DSU::new(n);
                    is_bipartite = true;
                    for &(u, v) in edges.values() {
                        if u == v {
                            is_bipartite = false;
                            break;
                        }
                        if !dsu.union(u, v) {
                            is_bipartite = false;
                            break;
                        }
                    }
                }
            }

            Op::Query => {
                answer.push(is_bipartite);
            }
        }
    }

    answer
}

#[cfg(test)]
mod tests {
    use super::{dynamic_bipartite, Op};

    fn add(id: usize, u: usize, v: usize) -> Op {
        Op::Add { id, u, v }
    }

    fn rm(id: usize) -> Op {
        Op::Remove { id }
    }

    #[test]
    fn triangle_appears_and_disappears() {
        let ops = vec![
            add(0, 0, 1),
            add(1, 1, 2),
            Op::Query,
            add(2, 2, 0),
            Op::Query,
            rm(1),
            Op::Query,
        ];

        assert_eq!(
            dynamic_bipartite(3, &ops),
            vec![true, false, true]
        );
    }

    #[test]
    fn even_cycle_then_diagonal() {
        let ops = vec![
            add(0, 0, 1),
            add(1, 1, 2),
            add(2, 2, 3),
            add(3, 3, 0),
            Op::Query,
            add(4, 0, 2),
            Op::Query,
            rm(4),
            Op::Query,
        ];

        assert_eq!(
            dynamic_bipartite(4, &ops),
            vec![true, false, true]
        );
    }

    #[test]
    fn self_loop() {
        let ops = vec![
            add(0, 0, 1),
            Op::Query,
            add(1, 1, 1),
            Op::Query,
            rm(1),
            Op::Query,
        ];

        assert_eq!(
            dynamic_bipartite(2, &ops),
            vec![true, false, true]
        );
    }

    #[test]
    fn parallel_edges_are_independent() {
        let ops = vec![
            add(10, 0, 1),
            add(11, 0, 1),
            Op::Query,
            rm(10),
            Op::Query,
            rm(11),
            Op::Query,
        ];

        assert_eq!(
            dynamic_bipartite(2, &ops),
            vec![true, true, true]
        );
    }

    #[test]
    fn separate_components() {
        let ops = vec![
            add(0, 0, 1),
            add(1, 1, 2),
            add(2, 3, 4),
            add(3, 4, 5),
            add(4, 5, 3),
            Op::Query,
            rm(4),
            Op::Query,
        ];

        assert_eq!(
            dynamic_bipartite(6, &ops),
            vec![false, true]
        );
    }

    #[test]
    fn odd_cycle_hidden_inside_larger_graph() {
        let ops = vec![
            add(0, 0, 1),
            add(1, 1, 2),
            add(2, 2, 3),
            add(3, 3, 4),
            add(4, 4, 5),
            add(5, 5, 6),
            add(6, 6, 7),

            add(7, 2, 5),
            Op::Query,

            add(8, 2, 4),
            Op::Query,

            rm(8),
            Op::Query,

            rm(7),
            Op::Query,
        ];

        assert_eq!(
            dynamic_bipartite(8, &ops),
            vec![
                true,
                false,
                true,
                true,
            ]
        );
    }

    fn naive(n: usize, ops: &[Op]) -> Vec<bool> {
        use std::collections::HashMap;

        let mut edges: HashMap<usize, (usize, usize)> = HashMap::new();
        let mut answer = Vec::new();

        for op in ops {
            match *op {
                Op::Add { id, u, v } => {
                    edges.insert(id, (u, v));
                }

                Op::Remove { id } => {
                    edges.remove(&id);
                }

                Op::Query => {
                    let mut graph = vec![Vec::new(); n];

                    for &(u, v) in edges.values() {
                        graph[u].push(v);
                        graph[v].push(u);
                    }

                    let mut color = vec![None::<bool>; n];
                    let mut ok = true;

                    for root in 0..n {
                        if color[root].is_some() {
                            continue;
                        }

                        color[root] = Some(false);
                        let mut stack = vec![root];

                        while let Some(u) = stack.pop() {
                            let cu = color[u].unwrap();

                            for &v in &graph[u] {
                                match color[v] {
                                    None => {
                                        color[v] = Some(!cu);
                                        stack.push(v);
                                    }

                                    Some(cv) if cv == cu => {
                                        ok = false;
                                        break;
                                    }

                                    _ => {}
                                }
                            }

                            if !ok {
                                break;
                            }
                        }

                        if !ok {
                            break;
                        }
                    }

                    answer.push(ok);
                }
            }
        }

        answer
    }

    #[test]
    fn deterministic_randomized_against_naive() {
        let mut seed = 0x1234_5678_9abc_def0u64;

        fn rng(seed: &mut u64) -> u64 {
            *seed ^= *seed << 13;
            *seed ^= *seed >> 7;
            *seed ^= *seed << 17;
            *seed
        }

        for _case in 0..300 {
            let n = (rng(&mut seed) % 8 + 1) as usize;

            let mut ops = Vec::new();
            let mut active = Vec::<usize>::new();
            let mut next_id = 0usize;

            for _ in 0..80 {
                let choice = rng(&mut seed) % 100;

                if choice < 55 || active.is_empty() {
                    let u = (rng(&mut seed) % n as u64) as usize;
                    let v = (rng(&mut seed) % n as u64) as usize;

                    ops.push(add(next_id, u, v));
                    active.push(next_id);
                    next_id += 1;
                } else if choice < 80 {
                    let i = (rng(&mut seed) % active.len() as u64) as usize;
                    let id = active.swap_remove(i);
                    ops.push(rm(id));
                } else {
                    ops.push(Op::Query);
                }
            }

            ops.push(Op::Query);

            assert_eq!(
                dynamic_bipartite(n, &ops),
                naive(n, &ops),
                "failed on ops = {ops:#?}"
            );
        }
    }

    #[test]
    fn many_state_changes() {
        const N: usize = 20_000;

        let mut ops = Vec::new();

        // Long path: always bipartite.
        for i in 0..N - 1 {
            ops.push(add(i, i, i + 1));

            if i % 97 == 0 {
                ops.push(Op::Query);
            }
        }

        // Create an odd cycle.
        let bad_id = N + 1;
        ops.push(add(bad_id, 0, N - 2));
        ops.push(Op::Query);

        // Remove it.
        ops.push(rm(bad_id));
        ops.push(Op::Query);

        let out = dynamic_bipartite(N, &ops);

        assert_eq!(out[out.len() - 2], false);
        assert_eq!(out[out.len() - 1], true);

        assert!(
            out[..out.len() - 2].iter().all(|&x| x)
        );
    }
}
