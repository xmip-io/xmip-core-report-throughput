//! The Throughput and latency Report (ADR-0072, amendments 2026-11-12 and
//! 2026-12-09): each integration's deliveries and the time from a
//! document's drop to its arrival, and each send's steps, as the node
//! measured them.
//!
//! Data that already exists, read by section 25 itself
//! ([`report::catalog::Data::Read`]): what the running node publishes of
//! itself now ([`report::quest::Installation::publication`]), read by
//! [`report::published`]. A row per Receive Location, Subscription and Send
//! Port it counted at: the Streams each Receive Location took, the
//! Journeys each Subscription routed, and the Messages each Send Port sent
//! and failed since the node started, with the median from a document's
//! drop to its arrival over the Port's latest sends (`latency_us`) and the
//! median of each step of a send, in the node's own words. Its state is the
//! mood the node says of it. It reads and changes nothing.

use node::Stage;
use observe::{Counted, Publication, grouped};
use serde_json::Value;

use report::catalog::Probe;
use report::published::{MOODS, Scope, scopes};
use report::quest::Installation;
use report::sheet::{Line, Sheet};

/// The Report's name, as it is listed and opened by.
pub const NAME: &str = "Throughput and latency";

/// What it covers, in a sentence.
pub const COVERS: &str = "Each integration's deliveries and the time from a document's drop to \
     its arrival, and each send's steps, as the nodes measured them.";

/// What one row is called.
pub const ROW: &str = "scope";

/// What a row's detail is called: what moved through it.
pub const DETAIL: &str = "moved";

/// Its levels, the first first.
const LEVELS: [&str; 3] = [
    "the node, with a tally of what it measured by the mood it says of each",
    "a row per Receive Location, Subscription and Send Port: what moved through it since the \
     node started, and the time from a document's drop to its arrival",
    "one of them: each figure the node published of it, and what the node says of it, the \
     median of each step of a send among it",
];

/// The Throughput and latency Report, as section 25 reads it.
#[derive(Clone, Copy, Debug, Default)]
pub struct ThroughputReport;

impl Probe for ThroughputReport {
    fn parameter(&self) -> Option<(&str, Vec<&str>)> {
        None
    }

    fn row(&self) -> &str {
        ROW
    }

    fn levels(&self) -> &[&str] {
        &LEVELS
    }

    fn open(
        &self,
        installation: &dyn Installation,
        _: Option<&str>,
        row: Option<&str>,
    ) -> Result<Value, String> {
        let node = &installation.configuration().service.node_name;
        sheet(node, &installation.publication()?).answered(row)
    }
}

/// What `publication`, the one node `node` publishes now, says moved
/// through it: each row borrows its name and its figures from
/// `publication`.
#[must_use]
pub fn sheet<'p>(node: &str, publication: &'p Publication) -> Sheet<'p> {
    let lines = scopes(publication)
        .iter()
        .filter_map(|scope| {
            scope
                .staged()
                .and_then(|(stage, name)| line(scope, stage, &name))
        })
        .collect();
    Sheet {
        title: format!("What moved through node {node} since it started, as it measured it").into(),
        row: ROW,
        detail: DETAIL,
        states: &MOODS,
        lines,
    }
}

/// The row of `scope`, `name` beneath `stage`: none where it counted
/// nothing that moved.
fn line<'p>(scope: &Scope<'p>, stage: Stage, name: &str) -> Option<Line<'p>> {
    let moved = scope.of(Counted::at(stage))?;
    let (detail, says) = match stage {
        Stage::Receive => (
            format!("{} Streams taken", grouped(moved)),
            format!(
                "Since the node started, the Receive Location {name} took {} Streams.",
                grouped(moved)
            ),
        ),
        Stage::Process => (
            format!("{} Journeys routed", grouped(moved)),
            format!(
                "Since the node started, the Subscription {name} routed {} Journeys.",
                grouped(moved)
            ),
        ),
        Stage::Send => sent(scope, name, moved),
    };
    Some(Line {
        name: scope.beneath.into(),
        detail: detail.into(),
        state: scope.state(),
        says: scope.told(says).into(),
        behind: scope.behind(),
        actions: Vec::new(),
    })
}

/// A Send Port's detail and what was found: `sent` Messages, those that
/// failed and wait for a retry, and the median from a document's drop to
/// its arrival, each written onto the words before it.
fn sent(scope: &Scope<'_>, name: &str, sent: u64) -> (String, String) {
    let failed = scope.of(Counted::Failed).unwrap_or(0);
    let retrying = scope.of(Counted::Retrying).unwrap_or(0);
    let mut detail = format!("{} sent, {} failed", grouped(sent), grouped(failed));
    let mut says = format!(
        "Since the node started, the Send Port {name} sent {} Messages and {} failed; {} wait \
         for a retry.",
        grouped(sent),
        grouped(failed),
        grouped(retrying)
    );
    match scope.of(Counted::Latency).map(milliseconds) {
        Some(latency) => {
            detail.push_str(", drop to arrival ");
            detail.push_str(&latency);
            says.push_str(
                " From a document's drop to its arrival, the median of its latest sends \
                 took ",
            );
            says.push_str(&latency);
            says.push('.');
        }
        None if sent == 0 => {
            says.push_str(" It has sent nothing since the node started, so no send was timed.");
        }
        None => {}
    }
    (detail, says)
}

/// `micros` microseconds in milliseconds, to a hundredth: `12.34 ms`, as a
/// send's steps are said.
fn milliseconds(micros: u64) -> String {
    format!("{}.{:02} ms", grouped(micros / 1000), micros % 1000 / 10)
}

#[cfg(test)]
mod tests;
