//! Advanced Pure `#![no_std]` Mathematical Depth Engines (`Laws 7, 8, 12, 15, 19`):
//! 1. **Nonlinear Polynomial & Continuous ODE Discovery (`fit_polynomial_bic`, `fit_ode_euler`)**:
//!    Reuses `scm::fit_multivariate_linear` with exact Schwarz-BIC model selection
//!    (`N * ln(RSS / N) + p * ln(N)`) so true linear laws never overfit to polynomials!
//! 2. **PC-Style Causal DAG Structure Learning (`discover_causal_dag`)**:
//!    Computes sample Pearson & 1st-order partial correlations + Fisher-z conditional
//!    independence test, skeleton pruning, and collider v-structure orientation (`X -> Z <- Y`).
//! 3. **Continuous Back-Door Confounding Adjustment (`check_continuous_confounding`)**:
//!    Compares crude slope vs partial regression slope controlling for confounder `Z`.
//! 4. **Multi-Way (`3+`) Contradiction Evidence Clustering (`resolve_multi_contradiction`)**:
//!    Clusters competing claims, attenuates repeated same-source spam (`0.15x` per duplicate),
//!    and flags `pause_for_inquiry` when top-2 clusters remain within margin.

use alloc::collections::{BTreeMap, BTreeSet, VecDeque};
use alloc::string::String;
use alloc::vec::Vec;

use ultron_contracts::{Reliability, safe_clamp, safe_ln, sqrt_no_std};

use crate::scm::fit_multivariate_linear;

// ---------- 1. Nonlinear Polynomial & ODE Discovery (BIC-selected) ----------

#[derive(Clone, Debug, PartialEq)]
pub struct PolynomialModel {
    pub degree: usize,
    /// `[a_1, a_2, ..., a_degree]` for `y = intercept + sum a_k * z^k`, where `z = (x - x_mean) / x_scale`.
    pub coeffs: Vec<f64>,
    pub intercept: f64,
    pub x_mean: f64,
    pub x_scale: f64,
    pub r_squared: f64,
    pub bic: f64,
}

impl PolynomialModel {
    pub fn predict(&self, x: f64) -> f64 {
        let s = if self.x_scale.is_finite() && self.x_scale > 1e-12 {
            self.x_scale
        } else {
            1.0
        };
        let z = (x - self.x_mean) / s;
        // Horner evaluation in centered/scaled coordinate prevents large-x cancellation.
        let mut y = 0.0;
        for &c in self.coeffs.iter().rev() {
            y = y * z + c;
        }
        y * z + self.intercept
    }
}

/// Evaluates degrees `1..=max_degree` (clamped `<= 4`) using centered/scaled Vandermonde
/// features and selects the degree minimizing Schwarz BIC (`N * ln(RSS/N) + (d + 2) * ln(N)`).
pub fn fit_polynomial_bic(
    pairs: &[(f64, f64)],
    max_degree: usize,
) -> Option<PolynomialModel> {
    let valid: Vec<(f64, f64)> = pairs
        .iter()
        .copied()
        .filter(|(x, y)| x.is_finite() && y.is_finite())
        .collect();
    let n = valid.len();
    if n < 5 {
        return None;
    }
    let nf = n as f64;
    let x_mean = valid.iter().map(|(x, _)| *x).sum::<f64>() / nf;
    let x_var = valid
        .iter()
        .map(|(x, _)| {
            let d = *x - x_mean;
            d * d
        })
        .sum::<f64>()
        / nf;
    let x_scale = sqrt_no_std(x_var);
    if !x_scale.is_finite() || x_scale <= 1e-12 {
        return None;
    }
    let ln_n = safe_ln(nf)?;
    let max_d = max_degree.clamp(1, 4).min(n.saturating_sub(2));
    let mut best: Option<PolynomialModel> = None;

    for deg in 1..=max_d {
        let xs: Vec<Vec<f64>> = valid
            .iter()
            .map(|(x, _)| {
                let z = (*x - x_mean) / x_scale;
                let mut row = Vec::with_capacity(deg);
                let mut p = z;
                for _ in 0..deg {
                    row.push(p);
                    p *= z;
                }
                row
            })
            .collect();
        let ys: Vec<f64> = valid.iter().map(|(_, y)| *y).collect();
        let Some(fit) = fit_multivariate_linear(&xs, &ys, 1e-11) else {
            continue;
        };
        let rss: f64 = xs
            .iter()
            .zip(ys.iter())
            .map(|(row, &y)| {
                let pred = fit.intercept
                    + row
                        .iter()
                        .zip(fit.weights.iter())
                        .map(|(a, b)| a * b)
                        .sum::<f64>();
                let e = y - pred;
                e * e
            })
            .sum();
        let mse = (rss / nf).max(1e-12);
        let p_params = (deg + 2) as f64; // deg weights + intercept + noise variance
        let bic = nf * safe_ln(mse).unwrap_or(-27.0) + p_params * ln_n;
        let cand = PolynomialModel {
            degree: deg,
            coeffs: fit.weights,
            intercept: fit.intercept,
            x_mean,
            x_scale,
            r_squared: fit.r_squared,
            bic,
        };
        let take = match &best {
            None => true,
            Some(prev) => cand.bic < prev.bic - 1e-6,
        };
        if take {
            best = Some(cand);
        }
    }
    best
}

/// Fitted first-order linear ODE: `dx/dt = state_coeff * x + input_coeff * u + drift`.
#[derive(Clone, Debug, PartialEq)]
pub struct OdeLinearDynamics {
    pub state_coeff: f64,
    pub input_coeff: f64,
    pub drift: f64,
    pub r_squared: f64,
    pub sample_count: usize,
}

impl OdeLinearDynamics {
    /// Integrates one step forward via Euler update `x(t + dt) = x(t) + dt * f(x, u)`.
    pub fn step_euler(&self, x: f64, u: f64, dt: f64) -> f64 {
        x + dt * (self.state_coeff * x + self.input_coeff * u + self.drift)
    }
}

/// Discovers continuous ODE `dx/dt = a*x + b*u + c` from time-series triples `(x_t, u_t, x_next, dt)`.
pub fn fit_ode_euler(samples: &[(f64, f64, f64, f64)]) -> Option<OdeLinearDynamics> {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for &(x, u, x_next, dt) in samples {
        if x.is_finite() && u.is_finite() && x_next.is_finite() && dt.is_finite() && dt > 1e-6 {
            let dxdt = (x_next - x) / dt;
            if dxdt.is_finite() {
                xs.push(alloc::vec![x, u]);
                ys.push(dxdt);
            }
        }
    }
    if xs.len() < 4 {
        return None;
    }
    let fit = fit_multivariate_linear(&xs, &ys, 1e-9)?;
    Some(OdeLinearDynamics {
        state_coeff: fit.weights[0],
        input_coeff: fit.weights[1],
        drift: fit.intercept,
        r_squared: fit.r_squared,
        sample_count: fit.sample_count,
    })
}

// ---------- 2. PC-Style Causal DAG Structure Learning ----------

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredDag {
    pub variables: Vec<String>,
    /// Directed edges `(parent, child)` oriented via v-structure colliders.
    pub directed_edges: Vec<(String, String)>,
    /// Undirected skeleton edges remaining after Fisher-z conditional independence pruning.
    pub undirected_edges: Vec<(String, String)>,
}

/// Sample Pearson correlation over finite `(x[i], y[i])` pairs (`None` if `< 3` pairs or zero variance).
pub fn pearson_corr_checked(x: &[f64], y: &[f64]) -> Option<f64> {
    let raw_n = x.len().min(y.len());
    let mut valid_x = Vec::with_capacity(raw_n);
    let mut valid_y = Vec::with_capacity(raw_n);
    for i in 0..raw_n {
        if x[i].is_finite() && y[i].is_finite() {
            valid_x.push(x[i]);
            valid_y.push(y[i]);
        }
    }
    let n = valid_x.len();
    if n < 3 {
        return None;
    }
    let nf = n as f64;
    let mx = valid_x.iter().sum::<f64>() / nf;
    let my = valid_y.iter().sum::<f64>() / nf;
    let (mut sxy, mut sxx, mut syy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let dx = valid_x[i] - mx;
        let dy = valid_y[i] - my;
        sxy += dx * dy;
        sxx += dx * dx;
        syy += dy * dy;
    }
    let denom = sqrt_no_std(sxx * syy);
    if !denom.is_finite() || denom <= 1e-12 {
        None
    } else {
        Some(safe_clamp(sxy / denom, -0.999999, 0.999999, 0.0))
    }
}

/// Sample Pearson correlation between two equal-length vectors (filtering non-finite pairs).
pub fn pearson_corr(x: &[f64], y: &[f64]) -> f64 {
    pearson_corr_checked(x, y).unwrap_or(0.0)
}

/// First-order partial correlation `r(X, Y | Z)` (`None` if conditioning renders denominator degenerate).
pub fn partial_corr_1_checked(r_xy: f64, r_xz: f64, r_yz: f64) -> Option<f64> {
    if !r_xy.is_finite() || !r_xz.is_finite() || !r_yz.is_finite() {
        return None;
    }
    let denom = sqrt_no_std(((1.0 - r_xz * r_xz) * (1.0 - r_yz * r_yz)).max(0.0));
    if !denom.is_finite() || denom <= 1e-12 {
        None
    } else {
        Some(safe_clamp(
            (r_xy - r_xz * r_yz) / denom,
            -0.999999,
            0.999999,
            0.0,
        ))
    }
}

/// First-order partial correlation `r(X, Y | Z)`.
pub fn partial_corr_1(r_xy: f64, r_xz: f64, r_yz: f64) -> f64 {
    partial_corr_1_checked(r_xy, r_xz, r_yz).unwrap_or(0.0)
}

/// Second-order partial correlation `r(X, Y | Z1, Z2)`.
fn partial_corr_2_checked(
    r_xy: f64,
    r_xz1: f64,
    r_yz1: f64,
    r_xz2: f64,
    r_yz2: f64,
    r_z1z2: f64,
) -> Option<f64> {
    let r_xy_z1 = partial_corr_1_checked(r_xy, r_xz1, r_yz1)?;
    let r_xz2_z1 = partial_corr_1_checked(r_xz2, r_xz1, r_z1z2)?;
    let r_yz2_z1 = partial_corr_1_checked(r_yz2, r_yz1, r_z1z2)?;
    partial_corr_1_checked(r_xy_z1, r_xz2_z1, r_yz2_z1)
}

/// Fisher-z test statistic `|0.5 * sqrt(n - k - 3) * ln((1+r)/(1-r))|`; independent if `< z_crit`.
fn fisher_z_abs(r: f64, n: usize, cond_set_size: usize) -> f64 {
    if n <= cond_set_size + 3 || !r.is_finite() {
        return 0.0;
    }
    let rc = safe_clamp(r, -0.999999, 0.999999, 0.0);
    let atanh = 0.5 * safe_ln((1.0 + rc) / (1.0 - rc)).unwrap_or(0.0);
    (sqrt_no_std((n - cond_set_size - 3) as f64) * atanh).abs()
}

fn has_directed_path(directed: &BTreeSet<(usize, usize)>, from: usize, to: usize, m: usize) -> bool {
    if from == to {
        return true;
    }
    let mut visited = alloc::vec![false; m];
    visited[from] = true;
    let mut q = VecDeque::new();
    q.push_back(from);
    while let Some(cur) = q.pop_front() {
        for next in 0..m {
            if directed.contains(&(cur, next)) && !directed.contains(&(next, cur)) {
                if next == to {
                    return true;
                }
                if !visited[next] {
                    visited[next] = true;
                    q.push_back(next);
                }
            }
        }
    }
    false
}

/// Discovers a causal DAG skeleton, collider v-structures (`X -> Z <- Y`), and Meek R1/R2
/// orientations from purely observational tabular columns using PC-stable Fisher-z pruning
/// (complete-case finite filtering, order-independent snapshot pruning, order-0/1/2 tests).
pub fn discover_causal_dag(
    variables: &[String],
    columns: &[Vec<f64>],
    z_critical: f64,
) -> Option<DiscoveredDag> {
    let m = variables.len();
    if m < 2 || columns.len() != m || !z_critical.is_finite() || z_critical <= 0.0 {
        return None;
    }
    let raw_n = columns[0].len();
    if raw_n < 8 || columns.iter().any(|c| c.len() != raw_n) {
        return None;
    }
    // Filter to complete finite rows so NaNs never turn into false `0.0` independence.
    let mut clean_cols: Vec<Vec<f64>> = alloc::vec![Vec::new(); m];
    for row in 0..raw_n {
        if columns.iter().all(|c| c[row].is_finite()) {
            for i in 0..m {
                clean_cols[i].push(columns[i][row]);
            }
        }
    }
    let n = clean_cols[0].len();
    if n < 8 {
        return None;
    }

    // Correlation matrix (abort honestly if any column has zero variance / non-finite corr).
    let mut r = alloc::vec![alloc::vec![0.0f64; m]; m];
    for i in 0..m {
        r[i][i] = 1.0;
        for j in (i + 1)..m {
            let c = pearson_corr_checked(&clean_cols[i], &clean_cols[j])?;
            r[i][j] = c;
            r[j][i] = c;
        }
    }

    // Start from complete undirected graph.
    let mut adj = alloc::vec![alloc::vec![false; m]; m];
    for i in 0..m {
        for j in 0..m {
            adj[i][j] = i != j;
        }
    }
    let mut sep_set: BTreeMap<(usize, usize), BTreeSet<usize>> = BTreeMap::new();

    // Order-0 marginal independence pruning.
    for i in 0..m {
        for j in (i + 1)..m {
            if fisher_z_abs(r[i][j], n, 0) < z_critical {
                adj[i][j] = false;
                adj[j][i] = false;
                sep_set.insert((i, j), BTreeSet::new());
            }
        }
    }

    // Order-1 PC-stable conditional independence pruning (`X _|_ Y | Z`).
    let adj_o1 = adj.clone();
    for i in 0..m {
        for j in (i + 1)..m {
            if !adj_o1[i][j] {
                continue;
            }
            let mut best_sep: Option<(f64, usize)> = None;
            for k in 0..m {
                if k == i || k == j {
                    continue;
                }
                if !adj_o1[i][k] && !adj_o1[j][k] {
                    continue;
                }
                let Some(pr) = partial_corr_1_checked(r[i][j], r[i][k], r[j][k]) else {
                    continue;
                };
                if fisher_z_abs(pr, n, 1) < z_critical {
                    let abs_pr = pr.abs();
                    if best_sep.is_none_or(|(prev, _)| abs_pr < prev) {
                        best_sep = Some((abs_pr, k));
                    }
                }
            }
            if let Some((_, k)) = best_sep {
                adj[i][j] = false;
                adj[j][i] = false;
                let mut s = BTreeSet::new();
                s.insert(k);
                sep_set.insert((i, j), s);
            }
        }
    }

    // Order-2 PC-stable conditional independence pruning (`X _|_ Y | Z1, Z2`).
    if m >= 4 && n >= 10 {
        let adj_o2 = adj.clone();
        for i in 0..m {
            for j in (i + 1)..m {
                if !adj_o2[i][j] {
                    continue;
                }
                let mut best_sep: Option<(f64, usize, usize)> = None;
                for k1 in 0..m {
                    if k1 == i || k1 == j {
                        continue;
                    }
                    for k2 in (k1 + 1)..m {
                        if k2 == i || k2 == j {
                            continue;
                        }
                        // Textbook PC-stable condition: S ⊆ Adj(i)\{j} OR S ⊆ Adj(j)\{i}.
                        let in_i = adj_o2[i][k1] && adj_o2[i][k2];
                        let in_j = adj_o2[j][k1] && adj_o2[j][k2];
                        if !in_i && !in_j {
                            continue;
                        }
                        let Some(pr) = partial_corr_2_checked(
                            r[i][j],
                            r[i][k1],
                            r[j][k1],
                            r[i][k2],
                            r[j][k2],
                            r[k1][k2],
                        ) else {
                            continue;
                        };
                        if fisher_z_abs(pr, n, 2) < z_critical {
                            let abs_pr = pr.abs();
                            if best_sep.is_none_or(|(prev, _, _)| abs_pr < prev) {
                                best_sep = Some((abs_pr, k1, k2));
                            }
                        }
                    }
                }
                if let Some((_, k1, k2)) = best_sep {
                    adj[i][j] = false;
                    adj[j][i] = false;
                    let mut s = BTreeSet::new();
                    s.insert(k1);
                    s.insert(k2);
                    sep_set.insert((i, j), s);
                }
            }
        }
    }

    // Orient v-structures: unshielded triple `i - k - j` with `k NOT in sep(i, j)` => `i -> k <- j`.
    let mut directed: BTreeSet<(usize, usize)> = BTreeSet::new();
    for k in 0..m {
        let nbrs: Vec<usize> = (0..m).filter(|&u| adj[u][k]).collect();
        for a in 0..nbrs.len() {
            for b in (a + 1)..nbrs.len() {
                let (i, j) = (nbrs[a], nbrs[b]);
                if adj[i][j] {
                    continue; // shielded triangle
                }
                let key = if i < j { (i, j) } else { (j, i) };
                let k_in_sep = sep_set.get(&key).is_some_and(|s| s.contains(&k));
                if !k_in_sep {
                    directed.insert((i, k));
                    directed.insert((j, k));
                }
            }
        }
    }

    // Meek rules R1 & R2 to fixed point with acyclicity guard.
    let is_strict_dir = |d: &BTreeSet<(usize, usize)>, u: usize, v: usize| {
        adj[u][v] && d.contains(&(u, v)) && !d.contains(&(v, u))
    };
    let is_undir = |d: &BTreeSet<(usize, usize)>, u: usize, v: usize| {
        adj[u][v] && !d.contains(&(u, v)) && !d.contains(&(v, u))
    };
    for _ in 0..(m * m) {
        let mut changed = false;
        // R1: i -> k - j (i and j non-adjacent) => k -> j
        for i in 0..m {
            for k in 0..m {
                if !is_strict_dir(&directed, i, k) {
                    continue;
                }
                for j in 0..m {
                    if j == i || j == k || adj[i][j] || !is_undir(&directed, k, j) {
                        continue;
                    }
                    if !has_directed_path(&directed, j, k, m) {
                        directed.insert((k, j));
                        changed = true;
                    }
                }
            }
        }
        // R2: i -> k -> j and i - j => i -> j
        for i in 0..m {
            for j in 0..m {
                if i == j || !is_undir(&directed, i, j) {
                    continue;
                }
                let has_chain = (0..m)
                    .any(|k| k != i && k != j && is_strict_dir(&directed, i, k) && is_strict_dir(&directed, k, j));
                if has_chain && !has_directed_path(&directed, j, i, m) {
                    directed.insert((i, j));
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }

    let mut directed_edges = Vec::new();
    let mut undirected_edges = Vec::new();
    for i in 0..m {
        for j in (i + 1)..m {
            if !adj[i][j] {
                continue;
            }
            let fwd = directed.contains(&(i, j));
            let bwd = directed.contains(&(j, i));
            if fwd && !bwd {
                directed_edges.push((variables[i].clone(), variables[j].clone()));
            } else if bwd && !fwd {
                directed_edges.push((variables[j].clone(), variables[i].clone()));
            } else {
                undirected_edges.push((variables[i].clone(), variables[j].clone()));
            }
        }
    }

    Some(DiscoveredDag {
        variables: variables.to_vec(),
        directed_edges,
        undirected_edges,
    })
}

// ---------- 3. Continuous Back-Door Confounding Adjustment ----------

#[derive(Clone, Debug, PartialEq)]
pub struct ContinuousConfoundingReport {
    pub crude_slope: f64,
    pub adjusted_slope: f64,
    pub is_confounded: bool,
}

/// Compares crude regression slope `Y ~ X` vs partial regression slope `Y ~ X + Z`
/// controlling for continuous confounder `Z`!
pub fn check_continuous_confounding(
    xs: &[f64],
    zs: &[f64],
    ys: &[f64],
) -> Option<ContinuousConfoundingReport> {
    let n = xs.len().min(zs.len()).min(ys.len());
    if n < 5 {
        return None;
    }
    let x_only: Vec<Vec<f64>> = (0..n).map(|i| alloc::vec![xs[i]]).collect();
    let xz: Vec<Vec<f64>> = (0..n).map(|i| alloc::vec![xs[i], zs[i]]).collect();
    let yv: Vec<f64> = ys[..n].to_vec();

    let crude = fit_multivariate_linear(&x_only, &yv, 1e-8)?.weights[0];
    let adj = fit_multivariate_linear(&xz, &yv, 1e-8)?.weights[0];
    let sign_flip = crude.abs() > 0.05 && crude * adj < 0.0;
    let rel_shift = (crude - adj).abs() / crude.abs().max(0.25);
    let collapsed = crude.abs() > 0.15 && adj.abs() < 0.05;
    Some(ContinuousConfoundingReport {
        crude_slope: crude,
        adjusted_slope: adj,
        is_confounded: sign_flip || collapsed || rel_shift > 0.40,
    })
}

// ---------- 4. Multi-Way (3+) Contradiction Evidence Clustering ----------

#[derive(Clone, Debug, PartialEq)]
pub struct ClaimEvidence {
    pub claim_value: String,
    pub source_id: String,
    pub confidence: Reliability,
}

#[derive(Clone, Debug, PartialEq)]
pub struct MultiContradictionResolution {
    pub winning_claim: String,
    pub winning_weight: f64,
    pub runner_up_claim: Option<String>,
    pub runner_up_weight: f64,
    pub pause_for_inquiry: bool,
    pub cluster_weights: BTreeMap<String, f64>,
}

/// Clusters `3+` competing claims on one attribute, attenuates repeated same-source
/// spam geometrically (`0.15^dup`, bounded by `1 / 0.85 = 1.176x` even for infinite copies),
/// and pauses under high stakes when top-2 are within `0.20` OR 3+ winner lacks majority (`< 50%`).
pub fn resolve_multi_contradiction(
    claims: &[ClaimEvidence],
    high_stakes: bool,
) -> Option<MultiContradictionResolution> {
    if claims.is_empty() {
        return None;
    }
    let mut seen_src_claim: BTreeMap<(String, String), u32> = BTreeMap::new();
    let mut clusters: BTreeMap<String, f64> = BTreeMap::new();
    for c in claims {
        let key = (c.claim_value.clone(), c.source_id.clone());
        let dup_count = seen_src_claim.entry(key).or_insert(0);
        let mult = if *dup_count >= 30 {
            0.0
        } else {
            let mut m = 1.0;
            for _ in 0..*dup_count {
                m *= 0.15;
            }
            m
        };
        *dup_count = dup_count.saturating_add(1);
        let w = c.confidence.get();
        if w.is_finite() {
            *clusters.entry(c.claim_value.clone()).or_insert(0.0) += w * mult;
        }
    }
    let mut ranked: Vec<(String, f64)> = clusters.clone().into_iter().collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let (win_val, win_w) = ranked[0].clone();
    let (ru_val, ru_w) = if ranked.len() >= 2 {
        (Some(ranked[1].0.clone()), ranked[1].1)
    } else {
        (None, 0.0)
    };
    let total_w: f64 = ranked.iter().map(|(_, w)| *w).sum();
    let close_tie = win_w > 1e-9 && ((win_w - ru_w) / win_w) < 0.20;
    let split_plurality = ranked.len() >= 3 && total_w > 1e-9 && (win_w / total_w) < 0.50;
    Some(MultiContradictionResolution {
        winning_claim: win_val,
        winning_weight: win_w,
        runner_up_claim: ru_val,
        runner_up_weight: ru_w,
        pause_for_inquiry: high_stakes && (close_tie || split_plurality),
        cluster_weights: clusters,
    })
}

/// Deterministic zero-dependency `#![no_std]` SplitMix64 PRNG for MCTS/UCT simulation.
#[derive(Clone, Debug)]
pub struct DeterministicRng(u64);

impl DeterministicRng {
    pub fn new(seed: u64) -> Self {
        Self(seed.max(1))
    }

    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    pub fn next_f64(&mut self) -> f64 {
        // Uniform in [0, 1).
        ((self.next_u64() >> 11) as f64) / ((1u64 << 53) as f64)
    }
}
