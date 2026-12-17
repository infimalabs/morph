//! Which totally positive cubic units of small trace are tree stretches.
//!
//! A cubic stretch is the largest root of p = x³ − t·x² + s·x − 1 with three
//! positive roots whose middle root lies below 1, that is s < t. Take one color
//! class of a tree as hubs: every other node is a leaf or a connector joining
//! two or more hubs, and the connectors form a hypertree on the hubs. On the
//! hub class A² is the hub degrees on the diagonal plus a 1 for each pair of
//! hubs sharing a connector, so the tree's squared spectral radius is the top
//! eigenvalue of that small integer matrix M. The stretch is the root of p
//! exactly when M's top eigenvalue is the top root of g, the cubic whose roots
//! are λ + 1/λ + 2 over the roots λ of p.
//!
//! Every such pair has a tree. In product form g is
//! (y − 4)(y − s − 1)(y − t − 1) − (t − s)², positive at some integer between
//! 4 and s + 1 exactly when s² ≥ 4t, which is also when the discriminant is
//! positive. With e the largest such integer, a center hub of degree
//! t + s + 5 − 2e shares connectors with g(e) hubs of level e and −g(e + 1)
//! hubs of level e + 1, where a hub of level l on a connector with k hubs of
//! its level has degree l − k + 1.
//!
//! One degree up, a nonreciprocal quartic stretch is the top root of
//! p = x⁴ − a·x³ + b·x² − c·x + 1 with four positive roots, a > c and
//! i = p(1) ≠ 0. Its law is h = X·Y − d²·(y − 4) with d = a − c,
//! X = (y − 4)(y − a) + i and Y = (y − 4)(y − c) + i. Whenever
//! 1 ≤ i ≤ c − 6 − max(0, d² − d − 1) one family of trees carries it. A split
//! of d² that contains the family carries 203 of the 298 candidates through
//! trace sixteen. Every candidate through trace sixteen has a tree.
//!
//! A sextic Salem number is the top root of the reciprocal
//! p = x⁶ + a·x⁵ + b·x⁴ + c·x³ + b·x² + a·x + 1 = x³·g(x + 1/x + 2), whose hub
//! law g has one root above 4 and two in (0, 4). Through trace twelve, level
//! trees on g or on g·(y − 6) and centers whose connectors mix leaf counts give
//! 5886 of the 6096 a tree, and centers carrying one or two types of branch of
//! at most twelve nodes give the other 210 one.

#[path = "stretches/certificates.rs"]
mod certificates;
#[path = "stretches/class_quotients.rs"]
mod class_quotients;
#[path = "stretches/classes.rs"]
mod classes;
#[path = "stretches/connector_sums.rs"]
mod connector_sums;
#[path = "stretches/cubic.rs"]
mod cubic;
#[path = "stretches/denominators.rs"]
mod denominators;
#[path = "stretches/hypertrees.rs"]
mod hypertrees;
#[path = "stretches/inverse.rs"]
mod inverse;
#[path = "stretches/levels.rs"]
mod levels;
#[path = "stretches/orders.rs"]
mod orders;
#[path = "stretches/polynomial.rs"]
mod polynomial;
#[path = "stretches/quotients.rs"]
mod quotients;
#[path = "stretches/readings.rs"]
mod readings;
#[path = "stretches/salem.rs"]
mod salem;
#[path = "stretches/splits.rs"]
mod splits;
