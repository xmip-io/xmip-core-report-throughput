use observe::{Count, Counted, Health, HealthRecord, Publication};
use serde_json::Value;

use super::*;
use report::fixture::Composed;

/// The test cluster's first node, as its scope is written.
fn node() -> String {
    configure::fixture::test_cluster().node_scope(0)
}

fn count(beneath: &str, counted: Counted, value: u64) -> Count {
    Count {
        scope: format!("{}/{beneath}", node()),
        counted,
        value,
        window_start_unix_nanos: 7,
        window_end_unix_nanos: 7,
        observed_unix_nanos: 7,
    }
}

fn said(beneath: &str, health: Health, evidence: &str) -> HealthRecord {
    HealthRecord {
        scope: format!("{}/{beneath}", node()),
        health,
        severity: 0,
        evidence: evidence.to_string(),
        observed_unix_nanos: 7,
    }
}

/// Node `d` having taken 12 Streams at `in`, routed 11 Journeys at `orders`,
/// sent 10 Messages at `out`, 2 failed and 1 waiting, its latest sends'
/// median 12,345 microseconds from drop to arrival; nothing sent yet at
/// `idle`; and the stages' own totals and the pressure, which are no row.
fn published() -> Publication {
    Publication {
        node: node(),
        records: vec![
            said(
                "SendPort/out",
                Health::Stressed,
                "of its latest 10 handed in memory, ...",
            ),
            said(
                "ReceiveLocation/in",
                Health::Fine,
                "started at https://h/in",
            ),
        ],
        counts: vec![
            count("ReceiveLocation", Counted::Streams, 3),
            count("ReceiveLocation/in", Counted::Streams, 12),
            count("Subscription/orders", Counted::Journeys, 11),
            count("SendPort/out", Counted::Messages, 10),
            count("SendPort/out", Counted::Failed, 2),
            count("SendPort/out", Counted::Retrying, 1),
            count("SendPort/out", Counted::Latency, 12_345),
            count("SendPort/idle", Counted::Messages, 0),
            count("SendPort/idle", Counted::Failed, 0),
            count("SendPort/idle", Counted::Retrying, 0),
            count("pressure/send-pool", Counted::Threads, 4),
            count("", Counted::Failed, 2),
        ],
        ..Publication::default()
    }
}

fn opened(row: Option<&str>) -> Value {
    let installation = Composed::of("").publishing(published());
    ThroughputReport
        .open(&installation, None, row)
        .expect("opened")
}

#[test]
fn a_row_per_location_subscription_and_port_with_what_moved_and_the_mood_said() {
    let answer = opened(None);
    assert_eq!(answer["detail"], DETAIL);
    let rows: Vec<(&str, &str, &str)> = answer["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| {
            (
                row["name"].as_str().expect("named"),
                row["detail"].as_str().expect("detailed"),
                row["state"].as_str().expect("stated"),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("ReceiveLocation/in", "12 Streams taken", "fine"),
            ("SendPort/idle", "0 sent, 0 failed", "fine"),
            (
                "SendPort/out",
                "10 sent, 2 failed, drop to arrival 12.34 ms",
                "stressed"
            ),
            ("Subscription/orders", "11 Journeys routed", "fine"),
        ]
    );
    let tally: Vec<(&str, u64)> = answer["tally"]
        .as_array()
        .expect("tally")
        .iter()
        .map(|one| {
            (
                one["state"].as_str().expect("state"),
                one["count"].as_u64().expect("count"),
            )
        })
        .collect();
    assert_eq!(tally[2], ("stressed", 1));
    assert_eq!(tally[6], ("fine", 3));
    assert_eq!(
        tally.len(),
        MOODS.len(),
        "every mood, one with none in it too"
    );
}

#[test]
fn a_send_port_in_full_says_its_latency_its_steps_and_rests_on_its_figures() {
    let full = &opened(Some("SendPort/out"))["full"];
    let says = full["says"].as_str().expect("says");
    assert!(
        says.contains("sent 10 Messages and 2 failed; 1 wait for a retry"),
        "{says}"
    );
    assert!(
        says.contains("the median of its latest sends took 12.34 ms"),
        "{says}"
    );
    assert!(
        says.contains("The node says of it: of its latest 10 handed in memory"),
        "{says}"
    );
    let behind = full["behind"].as_array().expect("behind");
    assert!(behind.iter().all(|one| one["kind"] == "figure"));
    assert!(behind.iter().any(|one| one["counted"] == "latency_us"
        && one["value"] == 12_345
        && one["scope"] == format!("{}/SendPort/out", node())));
    let idle = &opened(Some("SendPort/idle"))["full"]["says"];
    assert!(
        idle.as_str().is_some_and(|says| says
            .ends_with("It has sent nothing since the node started, so no send was timed.")),
        "{idle}"
    );
}

#[test]
fn a_node_not_running_here_is_refused_in_why() {
    let refused = ThroughputReport
        .open(&Composed::of(""), None, None)
        .expect_err("refused");
    assert_eq!(refused, "node d does not answer here");
}
