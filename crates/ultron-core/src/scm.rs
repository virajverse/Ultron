//! Pearl 3-Level Structural Causal Model (SCM), `do()` Surgery, Abduction Counterfactuals
//! & Multi-Variable Ridge/OLS Linear Dynamics (`Laws 7, 8, 9, 15, 19`).
//!
//! Pure `#![no_std]`, zero external crates:
//! - **Level 1 (Association):** directed causal graph + cycle-safe BFS transitive paths (depth <= 50).
//! - **Level 2 (`do()` Graph Surgery):** `intervene()` severs ALL incoming edges to intervened
//!   variables, pins their values, and propagates forward through topological descendants.
//! - **Level 3 (Exact 3-Step Counterfactuals):**
//!   1. *Abduction:* infers exact exogenous noise `U_i = Y_obs - f_i(PA_obs, 0)` per equation.
//!   2. *Action:* applies `do(X = x')` surgery.
//!   3. *Prediction:* recomputes downstream counterfactual outcomes holding `U_i` fixed!
//! - **Multi-Variable Ridge/OLS Discovery:** solves `(X^T X + lambda*I) * beta = X^T y` via
//!   deterministic Gaussian elimination with partial pivoting (`no_std`, zero `nalgebra`/`ndarray`).

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::string::{String, ToString};
use alloc::vec::Vec;

use ultron_contracts::{KernelEvent, ScmEquationEvent, ScmEquationKind, Sha256, safe_clamp};

const MAX_SCM_NODES: usize = 64;
const MAX_TRANSITIVE_DEPTH: usize = 50;
const MAX_REGRESSION_FEATURES: usize = 12;

/// One structural causal equation `var = f(parents) + U`.
#[derive(Clone, Debug, PartialEq)]
pub struct StructuralEquation {
    pub variable: String,
    pub kind: ScmEquationKind,
    pub parents: Vec<String>,
    pub weights: Vec<f64>,
    pub intercept: f64,
    pub threshold: f64,
}

impl StructuralEquation {
    /// Deterministic evaluation given parent assignments + additive exogenous term `u`.
    pub fn eval(&self, env: &BTreeMap<String, f64>, u: f64) -> Option<f64> {
        match self.kind {
            ScmEquationKind::Linear => {
                let mut acc = self.intercept + u;
                for (p, &w) in self.parents.iter().zip(self.weights.iter()) {
                    let pv = *env.get(p)?;
                    acc += w * pv;
                }
                acc.is_finite().then_some(acc)
            }
            ScmEquationKind::Threshold => {
                let mut lin = self.intercept + u;
                for (p, &w) in self.parents.iter().zip(self.weights.iter()) {
                    let pv = *env.get(p)?;
                    lin += w * pv;
                }
                Some(if lin > self.threshold { 1.0 } else { 0.0 })
            }
            ScmEquationKind::XorBool => {
                if self.parents.len() < 2 {
                    return None;
                }
                let a = *env.get(&self.parents[0])? > 0.5;
                let b = *env.get(&self.parents[1])? > 0.5;
                let u_flip = u.abs() > 0.5;
                let out = (a ^ b) ^ u_flip;
                Some(if out { 1.0 } else { 0.0 })
            }
        }
    }

    /// Exact exogenous-noise abduction preserving factual consistency across all equation kinds.
    pub fn abduce_noise(&self, observed: &BTreeMap<String, f64>) -> Option<f64> {
        let y_obs = *observed.get(&self.variable)?;
        if !y_obs.is_finite() {
            return None;
        }
        match self.kind {
            ScmEquationKind::XorBool => {
                let f_zero = self.eval(observed, 0.0)?;
                Some(if (y_obs - f_zero).abs() > 0.5 { 1.0 } else { 0.0 })
            }
            ScmEquationKind::Linear => {
                let f_zero = self.eval(observed, 0.0)?;
                let u = y_obs - f_zero;
                u.is_finite().then_some(u)
            }
            ScmEquationKind::Threshold => {
                // Abduce in pre-threshold linear input space (never subtract binary output!).
                let mut lin = self.intercept;
                for (p, &w) in self.parents.iter().zip(self.weights.iter()) {
                    let pv = *observed.get(p)?;
                    lin += w * pv;
                }
                if !lin.is_finite() || !self.threshold.is_finite() {
                    return None;
                }
                let obs_hi = y_obs > 0.5;
                let f_hi = lin > self.threshold;
                if obs_hi == f_hi {
                    Some(0.0)
                } else {
                    let margin = 1e-6 * self.threshold.abs().max(lin.abs()).max(1.0);
                    let u = if obs_hi {
                        (self.threshold - lin) + margin
                    } else {
                        (self.threshold - lin) - margin
                    };
                    u.is_finite().then_some(u)
                }
            }
        }
    }
}

/// Fitted multi-variable linear structural equation (`y = w . x + intercept`).
#[derive(Clone, Debug, PartialEq)]
pub struct MultivariateLinearFit {
    pub weights: Vec<f64>,
    pub intercept: f64,
    pub r_squared: f64,
    pub sample_count: usize,
}

/// Pure `#![no_std]` Gaussian elimination with partial pivoting solving `A x = b`.
pub fn solve_linear_system(mut a: Vec<Vec<f64>>, mut b: Vec<f64>) -> Option<Vec<f64>> {
    let n = b.len();
    if n == 0 || a.len() != n || a.iter().any(|row| row.len() != n) {
        return None;
    }
    for col in 0..n {
        let mut pivot = col;
        let mut max_abs = a[col][col].abs();
        for row in (col + 1)..n {
            let v = a[row][col].abs();
            if v > max_abs {
                max_abs = v;
                pivot = row;
            }
        }
        if !max_abs.is_finite() || max_abs <= 1e-12 {
            return None;
        }
        if pivot != col {
            a.swap(col, pivot);
            b.swap(col, pivot);
        }
        let diag = a[col][col];
        for row in (col + 1)..n {
            let factor = a[row][col] / diag;
            a[row][col] = 0.0;
            for k in (col + 1)..n {
                a[row][k] -= factor * a[col][k];
            }
            b[row] -= factor * b[col];
        }
    }
    let mut x = alloc::vec![0.0f64; n];
    for i in (0..n).rev() {
        let mut sum = b[i];
        for k in (i + 1)..n {
            sum -= a[i][k] * x[k];
        }
        let val = sum / a[i][i];
        if !val.is_finite() {
            return None;
        }
        x[i] = val;
    }
    Some(x)
}

/// Fits continuous multi-variable dynamics `y = w_0*x_0 + ... + w_{d-1}*x_{d-1} + intercept`
/// via standardized Ridge/OLS normal equations `(Z^T Z + lambda*I) w_z = Z^T (y - mean_y)`.
pub fn fit_multivariate_linear(
    xs: &[Vec<f64>],
    ys: &[f64],
    ridge_lambda: f64,
) -> Option<MultivariateLinearFit> {
    let n = xs.len();
    if n < 3 || ys.len() != n || !ridge_lambda.is_finite() || ridge_lambda < 0.0 {
        return None;
    }
    let d = xs[0].len();
    if d == 0
        || d > MAX_REGRESSION_FEATURES
        || n < d + 2
        || xs.iter().any(|r| r.len() != d)
    {
        return None;
    }
    if xs.iter().flatten().any(|v| !v.is_finite()) || ys.iter().any(|v| !v.is_finite()) {
        return None;
    }
    let nf = n as f64;
    let mut means = alloc::vec![0.0f64; d];
    for row in xs {
        for j in 0..d {
            means[j] += row[j];
        }
    }
    for m in &mut means {
        *m /= nf;
        if !m.is_finite() {
            return None;
        }
    }
    let mut stds = alloc::vec![0.0f64; d];
    for row in xs {
        for j in 0..d {
            let diff = row[j] - means[j];
            stds[j] += diff * diff;
        }
    }
    let mut is_const = alloc::vec![false; d];
    for j in 0..d {
        let var = stds[j] / nf;
        if !var.is_finite() {
            return None;
        }
        let s = ultron_contracts::sqrt_no_std(var);
        if !s.is_finite() {
            return None;
        }
        if s <= 1e-12 {
            is_const[j] = true;
            stds[j] = 1.0;
        } else {
            stds[j] = s;
        }
    }
    let mean_y = ys.iter().sum::<f64>() / nf;
    if !mean_y.is_finite() {
        return None;
    }
    let mut ztz = alloc::vec![alloc::vec![0.0f64; d]; d];
    let mut zty = alloc::vec![0.0f64; d];
    for (row, &y) in xs.iter().zip(ys.iter()) {
        let yc = y - mean_y;
        for i in 0..d {
            if is_const[i] {
                continue;
            }
            let zi = (row[i] - means[i]) / stds[i];
            zty[i] += zi * yc;
            for j in 0..d {
                if is_const[j] {
                    continue;
                }
                let zj = (row[j] - means[j]) / stds[j];
                ztz[i][j] += zi * zj;
            }
        }
    }
    let lam = ridge_lambda.max(0.0);
    for i in 0..d {
        if is_const[i] {
            ztz[i][i] = 1.0;
            zty[i] = 0.0;
        } else {
            ztz[i][i] += lam;
        }
    }
    let w_z = solve_linear_system(ztz, zty)?;
    let mut weights = alloc::vec![0.0f64; d];
    let mut intercept = mean_y;
    for j in 0..d {
        if !is_const[j] {
            let w = w_z[j] / stds[j];
            if !w.is_finite() {
                return None;
            }
            weights[j] = w;
            intercept -= w * means[j];
        }
    }
    if !intercept.is_finite() {
        return None;
    }

    let syy: f64 = ys.iter().map(|y| (y - mean_y) * (y - mean_y)).sum();
    let sse: f64 = xs
        .iter()
        .zip(ys.iter())
        .map(|(row, &y)| {
            let pred = intercept
                + row
                    .iter()
                    .zip(weights.iter())
                    .map(|(a, b)| a * b)
                    .sum::<f64>();
            let err = y - pred;
            err * err
        })
        .sum();
    let r_squared = if syy <= 1e-12 {
        1.0
    } else {
        safe_clamp(1.0 - sse / syy, 0.0, 1.0, 0.0)
    };
    Some(MultivariateLinearFit {
        weights,
        intercept,
        r_squared,
        sample_count: n,
    })
}

/// Pearl 3-level Structural Causal Model (Graph + Structural Equations).
#[derive(Clone, Debug, Default)]
pub struct StructuralCausalModel {
    outgoing: BTreeMap<String, BTreeSet<String>>,
    incoming: BTreeMap<String, BTreeSet<String>>,
    equations: BTreeMap<String, StructuralEquation>,
}

impl StructuralCausalModel {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn node_count(&self) -> usize {
        let mut nodes: BTreeSet<&String> = BTreeSet::new();
        for (k, vs) in &self.outgoing {
            nodes.insert(k);
            for v in vs {
                nodes.insert(v);
            }
        }
        for k in self.equations.keys() {
            nodes.insert(k);
        }
        nodes.len()
    }

    pub fn equations(&self) -> &BTreeMap<String, StructuralEquation> {
        &self.equations
    }

    pub fn outgoing(&self) -> &BTreeMap<String, BTreeSet<String>> {
        &self.outgoing
    }

    fn has_node(&self, var: &str) -> bool {
        self.outgoing.contains_key(var)
            || self.incoming.contains_key(var)
            || self.equations.contains_key(var)
    }

    fn would_create_cycle(&self, from_var: &str, to_var: &str) -> bool {
        if from_var == to_var {
            return true;
        }
        // Full cycle-safe BFS from `to_var` to check if `from_var` is already reachable.
        let mut visited: BTreeSet<String> = BTreeSet::new();
        visited.insert(to_var.to_string());
        let mut q: VecDeque<String> = VecDeque::new();
        q.push_back(to_var.to_string());
        while let Some(cur) = q.pop_front() {
            if let Some(kids) = self.outgoing.get(&cur) {
                for next in kids {
                    if next == from_var {
                        return true;
                    }
                    if visited.insert(next.clone()) {
                        q.push_back(next.clone());
                    }
                }
            }
        }
        false
    }

    pub fn add_edge(&mut self, from_var: String, to_var: String) -> Option<KernelEvent> {
        if from_var == to_var || from_var.is_empty() || to_var.is_empty() {
            return None;
        }
        let nodes = self.node_count();
        let new_from = !self.has_node(&from_var) as usize;
        let new_to = (!self.has_node(&to_var) && to_var != from_var) as usize;
        if nodes + new_from + new_to > MAX_SCM_NODES {
            return None;
        }
        if self.would_create_cycle(&from_var, &to_var) {
            return None;
        }
        let inserted_out = self
            .outgoing
            .entry(from_var.clone())
            .or_default()
            .insert(to_var.clone());
        let inserted_in = self
            .incoming
            .entry(to_var.clone())
            .or_default()
            .insert(from_var.clone());
        if inserted_out || inserted_in {
            Some(KernelEvent::ScmEdgeUpserted { from_var, to_var })
        } else {
            None
        }
    }

    fn sync_equation_parents(&mut self, variable: &str, parents: &[String]) {
        let keep: BTreeSet<String> = parents.iter().cloned().collect();
        if let Some(old_parents) = self.incoming.get_mut(variable) {
            let dropped: Vec<String> = old_parents
                .iter()
                .filter(|p| !keep.contains(*p))
                .cloned()
                .collect();
            for p in dropped {
                old_parents.remove(&p);
                if let Some(kids) = self.outgoing.get_mut(&p) {
                    kids.remove(variable);
                    if kids.is_empty() {
                        self.outgoing.remove(&p);
                    }
                }
            }
            if old_parents.is_empty() {
                self.incoming.remove(variable);
            }
        }
    }

    pub fn register_equation(&mut self, eq: StructuralEquation) -> Vec<KernelEvent> {
        if eq.variable.is_empty()
            || eq.parents.iter().any(|p| p.is_empty() || p == &eq.variable)
        {
            return Vec::new();
        }
        // Atomic node-cap and cycle pre-check before mutating graph or inserting equation.
        let mut new_nodes: BTreeSet<&str> = BTreeSet::new();
        if !self.has_node(&eq.variable) {
            new_nodes.insert(eq.variable.as_str());
        }
        for p in &eq.parents {
            if !self.has_node(p) {
                new_nodes.insert(p.as_str());
            }
        }
        if self.node_count() + new_nodes.len() > MAX_SCM_NODES {
            return Vec::new();
        }
        for p in &eq.parents {
            if self.would_create_cycle(p, &eq.variable) {
                return Vec::new();
            }
        }
        self.sync_equation_parents(&eq.variable, &eq.parents);
        let mut evs = Vec::new();
        for p in &eq.parents {
            if let Some(ev) = self.add_edge(p.clone(), eq.variable.clone()) {
                evs.push(ev);
            }
        }
        evs.push(KernelEvent::ScmEquationUpserted(ScmEquationEvent {
            variable: eq.variable.clone(),
            kind: eq.kind,
            parents: eq.parents.clone(),
            weights: eq.weights.clone(),
            intercept: eq.intercept,
            threshold: eq.threshold,
        }));
        self.equations.insert(eq.variable.clone(), eq);
        evs
    }

    pub fn parents_of(&self, var: &str) -> Vec<String> {
        self.incoming
            .get(var)
            .map(|s| s.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn children_of(&self, var: &str) -> Vec<String> {
        self.outgoing
            .get(var)
            .map(|s| s.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Level 1: cycle-safe BFS transitive causal path (`from -> ... -> to`, depth <= 50).
    pub fn find_transitive_path(&self, from: &str, to: &str, max_depth: usize) -> Option<Vec<String>> {
        if from == to || max_depth == 0 {
            return None;
        }
        let cap = max_depth.min(MAX_TRANSITIVE_DEPTH);
        let mut visited: BTreeSet<String> = BTreeSet::new();
        visited.insert(from.to_string());
        let mut q: VecDeque<(String, Vec<String>)> = VecDeque::new();
        q.push_back((from.to_string(), alloc::vec![from.to_string()]));
        while let Some((cur, path)) = q.pop_front() {
            if path.len() > cap {
                continue;
            }
            if let Some(kids) = self.outgoing.get(&cur) {
                for next in kids {
                    let mut np = path.clone();
                    np.push(next.clone());
                    if next == to {
                        return Some(np);
                    }
                    if visited.insert(next.clone()) {
                        q.push_back((next.clone(), np));
                    }
                }
            }
        }
        None
    }

    /// Level 2 (`do()` Graph Surgery): returns a mutilated copy of the SCM with ALL
    /// incoming edges into `intervened_vars` severed (`PA(X) = empty`)!
    pub fn do_surgery(&self, intervened_vars: &[String]) -> Self {
        let mut mutilated = self.clone();
        for x in intervened_vars {
            if let Some(parents) = mutilated.incoming.remove(x) {
                for p in parents {
                    if let Some(kids) = mutilated.outgoing.get_mut(&p) {
                        kids.remove(x);
                    }
                }
            }
            mutilated.equations.remove(x);
        }
        mutilated
    }

    /// Forward propagation in topological order over registered equations, holding
    /// pinned values fixed (supports both observational and `do()` mutilated SCMs!).
    pub fn propagate(
        &self,
        initial_values: &BTreeMap<String, f64>,
        pinned: &BTreeSet<String>,
        noise: &BTreeMap<String, f64>,
    ) -> BTreeMap<String, f64> {
        let mut env = initial_values.clone();
        let order = self.topo_order();
        for var in order {
            if pinned.contains(&var) {
                continue;
            }
            if let Some(eq) = self.equations.get(&var) {
                let u = noise.get(&var).copied().unwrap_or(0.0);
                if let Some(val) = eq.eval(&env, u) {
                    env.insert(var, val);
                }
            }
        }
        env
    }

    /// Level 2 full intervention: `do(X = x)` via graph surgery + forward propagation.
    pub fn intervene(&self, base_env: &BTreeMap<String, f64>, interventions: &BTreeMap<String, f64>) -> BTreeMap<String, f64> {
        let keys: Vec<String> = interventions.keys().cloned().collect();
        let mutilated = self.do_surgery(&keys);
        let mut seeded = base_env.clone();
        let mut pinned = BTreeSet::new();
        for (k, &v) in interventions {
            seeded.insert(k.clone(), v);
            pinned.insert(k.clone());
        }
        mutilated.propagate(&seeded, &pinned, &BTreeMap::new())
    }

    /// Level 3 Exact Pearl Counterfactual (`Abduction -> Action(do) -> Prediction`):
    /// "Given factual observation `observed`, what WOULD have happened had we done `interventions`?"
    pub fn counterfactual(
        &self,
        observed: &BTreeMap<String, f64>,
        interventions: &BTreeMap<String, f64>,
    ) -> BTreeMap<String, f64> {
        // Step 1: Abduction — recover exact exogenous noise U_i per equation.
        let mut abducted: BTreeMap<String, f64> = BTreeMap::new();
        for (var, eq) in &self.equations {
            if let Some(u) = eq.abduce_noise(observed) {
                abducted.insert(var.clone(), u);
            }
        }
        // Step 2: Action — sever incoming edges to intervened variables.
        let keys: Vec<String> = interventions.keys().cloned().collect();
        let mutilated = self.do_surgery(&keys);
        // Step 3: Prediction — re-evaluate downstream variables holding abducted U_i constant.
        let mut seeded = observed.clone();
        let mut pinned = BTreeSet::new();
        for (k, &v) in interventions {
            seeded.insert(k.clone(), v);
            pinned.insert(k.clone());
        }
        mutilated.propagate(&seeded, &pinned, &abducted)
    }

    fn topo_order(&self) -> Vec<String> {
        let mut nodes: BTreeSet<String> = BTreeSet::new();
        for (k, vs) in &self.outgoing {
            nodes.insert(k.clone());
            for v in vs {
                nodes.insert(v.clone());
            }
        }
        for k in self.equations.keys() {
            nodes.insert(k.clone());
        }
        let mut indeg: BTreeMap<String, usize> = BTreeMap::new();
        for n in &nodes {
            indeg.insert(
                n.clone(),
                self.incoming.get(n).map(|s| s.len()).unwrap_or(0),
            );
        }
        let mut q: VecDeque<String> = indeg
            .iter()
            .filter(|&(_, &d)| d == 0)
            .map(|(n, _)| n.clone())
            .collect();
        let mut out = Vec::with_capacity(nodes.len());
        while let Some(u) = q.pop_front() {
            out.push(u.clone());
            if let Some(kids) = self.outgoing.get(&u) {
                for v in kids {
                    if let Some(d) = indeg.get_mut(v) {
                        *d = d.saturating_sub(1);
                        if *d == 0 {
                            q.push_back(v.clone());
                        }
                    }
                }
            }
        }
        out
    }

    pub fn replay_event(&mut self, event: &KernelEvent) {
        match event {
            KernelEvent::ScmEdgeUpserted { from_var, to_var } => {
                if from_var == to_var || from_var.is_empty() || to_var.is_empty() {
                    return;
                }
                let nodes = self.node_count();
                let new_from = !self.has_node(from_var) as usize;
                let new_to = (!self.has_node(to_var) && to_var != from_var) as usize;
                if nodes + new_from + new_to > MAX_SCM_NODES {
                    return;
                }
                if self.would_create_cycle(from_var, to_var) {
                    return;
                }
                self.outgoing
                    .entry(from_var.clone())
                    .or_default()
                    .insert(to_var.clone());
                self.incoming
                    .entry(to_var.clone())
                    .or_default()
                    .insert(from_var.clone());
            }
            KernelEvent::ScmEquationUpserted(ev) => {
                if ev.variable.is_empty()
                    || ev.parents.iter().any(|p| p.is_empty() || p == &ev.variable)
                {
                    return;
                }
                let mut new_nodes: BTreeSet<&str> = BTreeSet::new();
                if !self.has_node(&ev.variable) {
                    new_nodes.insert(ev.variable.as_str());
                }
                for p in &ev.parents {
                    if !self.has_node(p) {
                        new_nodes.insert(p.as_str());
                    }
                }
                if self.node_count() + new_nodes.len() > MAX_SCM_NODES {
                    return;
                }
                for p in &ev.parents {
                    if self.would_create_cycle(p, &ev.variable) {
                        return;
                    }
                }
                self.sync_equation_parents(&ev.variable, &ev.parents);
                self.equations.insert(
                    ev.variable.clone(),
                    StructuralEquation {
                        variable: ev.variable.clone(),
                        kind: ev.kind,
                        parents: ev.parents.clone(),
                        weights: ev.weights.clone(),
                        intercept: ev.intercept,
                        threshold: ev.threshold,
                    },
                );
            }
            _ => {}
        }
    }

    pub fn hash_into(&self, h: &mut Sha256) {
        h.update_u64(self.outgoing.len() as u64);
        for (k, vs) in &self.outgoing {
            h.update_str(k);
            h.update_u64(vs.len() as u64);
            for v in vs {
                h.update_str(v);
            }
        }
        h.update_u64(self.incoming.len() as u64);
        for (k, vs) in &self.incoming {
            h.update_str(k);
            h.update_u64(vs.len() as u64);
            for v in vs {
                h.update_str(v);
            }
        }
        h.update_u64(self.equations.len() as u64);
        for (k, eq) in &self.equations {
            h.update_str(k);
            h.update_u64(eq.kind as u64);
            h.update_u64(eq.parents.len() as u64);
            for p in &eq.parents {
                h.update_str(p);
            }
            h.update_f64(eq.intercept);
            h.update_f64(eq.threshold);
            h.update_u64(eq.weights.len() as u64);
            for &w in &eq.weights {
                h.update_f64(w);
            }
        }
    }

    pub(crate) fn write_state(
        &self,
        e: &mut ultron_contracts::BinEncoder,
    ) -> Result<(), ultron_contracts::PortError> {
        e.write_map(
            &self.outgoing,
            |en, k| en.write_str(k),
            |en, s| en.write_set(s, |e2, v| e2.write_str(v)),
        )?;
        e.write_map(
            &self.incoming,
            |en, k| en.write_str(k),
            |en, s| en.write_set(s, |e2, v| e2.write_str(v)),
        )?;
        e.write_map(
            &self.equations,
            |en, k| en.write_str(k),
            |en, eq| {
                en.write_str(&eq.variable)?;
                en.write_u8(match eq.kind {
                    ScmEquationKind::Linear => 0,
                    ScmEquationKind::Threshold => 1,
                    ScmEquationKind::XorBool => 2,
                });
                en.write_vec(&eq.parents, |e2, p| e2.write_str(p))?;
                en.write_vec(&eq.weights, |e2, &w| {
                    e2.write_f64(w);
                    Ok(())
                })?;
                en.write_f64(eq.intercept);
                en.write_f64(eq.threshold);
                Ok(())
            },
        )
    }

    pub(crate) fn read_state(
        d: &mut ultron_contracts::BinDecoder<'_>,
    ) -> Result<Self, ultron_contracts::PortError> {
        let outgoing = d.read_map(|de| de.read_str(), |de| de.read_set(|d2| d2.read_str()))?;
        let incoming = d.read_map(|de| de.read_str(), |de| de.read_set(|d2| d2.read_str()))?;
        let equations = d.read_map(
            |de| de.read_str(),
            |de| {
                let variable = de.read_str()?;
                let kind = match de.read_u8()? {
                    0 => ScmEquationKind::Linear,
                    1 => ScmEquationKind::Threshold,
                    2 => ScmEquationKind::XorBool,
                    other => {
                        return Err(ultron_contracts::PortError {
                            adapter: "ultron-core".into(),
                            detail: alloc::format!("invalid ScmEquationKind {}", other),
                        });
                    }
                };
                let parents = de.read_vec(|d2| d2.read_str())?;
                let weights = de.read_vec(|d2| d2.read_finite_f64())?;
                if weights.len() != parents.len() {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".into(),
                        detail: "SCM equation weights/parents length mismatch".into(),
                    });
                }
                Ok(StructuralEquation {
                    variable,
                    kind,
                    parents,
                    weights,
                    intercept: de.read_finite_f64()?,
                    threshold: de.read_finite_f64()?,
                })
            },
        )?;
        if outgoing.len() > MAX_SCM_NODES
            || incoming.len() > MAX_SCM_NODES
            || equations.len() > MAX_SCM_NODES
        {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "SCM exceeds MAX_SCM_NODES".into(),
            });
        }
        // Validate outgoing/incoming symmetry & acyclicity on untrusted snapshot load.
        for (src, dsts) in &outgoing {
            for dst in dsts {
                if !incoming.get(dst).is_some_and(|s| s.contains(src)) {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".into(),
                        detail: "SCM outgoing/incoming asymmetry".into(),
                    });
                }
            }
        }
        for (dst, srcs) in &incoming {
            for src in srcs {
                if !outgoing.get(src).is_some_and(|s| s.contains(dst)) {
                    return Err(ultron_contracts::PortError {
                        adapter: "ultron-core".into(),
                        detail: "SCM incoming/outgoing asymmetry".into(),
                    });
                }
            }
        }
        let scm = Self {
            outgoing,
            incoming,
            equations,
        };
        // Reject directed cycles via Kahn topological count (O(V+E), no recursion).
        let mut indeg: BTreeMap<&str, usize> = BTreeMap::new();
        for (dst, srcs) in &scm.incoming {
            indeg.insert(dst.as_str(), srcs.len());
        }
        for src in scm.outgoing.keys() {
            indeg.entry(src.as_str()).or_insert(0);
        }
        let mut queue: Vec<&str> = indeg
            .iter()
            .filter_map(|(&k, &d)| if d == 0 { Some(k) } else { None })
            .collect();
        let mut visited = 0usize;
        while let Some(u) = queue.pop() {
            visited += 1;
            if let Some(nbrs) = scm.outgoing.get(u) {
                for v in nbrs {
                    if let Some(d) = indeg.get_mut(v.as_str()) {
                        *d = d.saturating_sub(1);
                        if *d == 0 {
                            queue.push(v.as_str());
                        }
                    }
                }
            }
        }
        if visited != indeg.len() {
            return Err(ultron_contracts::PortError {
                adapter: "ultron-core".into(),
                detail: "SCM snapshot contains a directed cycle".into(),
            });
        }
        Ok(scm)
    }
}
