# xmip-core-report-throughput

The Throughput and latency Report: what moved through each Receive
Location, Subscription and Send Port of the node running here since it
started, and the median from a document's drop to its arrival. A Report of
[xmip-core-report](https://github.com/xmip-io/xmip-core-report), a module
of its own as every Report is (ADR-0072, amendment 2026-12-09), one of
Xmip's own, which xmip-core-operate carries into the runtime's list
(`operate::reports`).

## What it reads

A Report of data that already exists, which the runtime reads itself from
the node running on this computer: what the node publishes of itself now,
asked once at the local endpoint its configuration names (`[operate]
local`, else `xmip-<node>`), and nothing else, so it says what every other
surface of the node says (ADR-0072, amendment 2026-12-09; `src/lib.rs`,
read by `report::published`). A node not running here is refused, in why.
A row per Receive Location, Subscription and Send Port the node counted
at, named beneath the node by kind and name —
`ReceivePort/Orders/ReceiveLocation/orders`, `SendPort/invoices` — with what
moved through it since the node started: the Streams each Receive Location
took, the Journeys each Subscription routed, the Messages each Send Port
sent and those that failed, and the median from a document's drop to its
arrival over the Port's latest sends. Its state is the mood the node says
of it — *done*, *exhausted*, *stressed*, *holding*, *working*, *paused*,
*fine*, the tally in that order — and in full what the node says beside
it, the median of each step of a send among it, each figure behind it by
its scope, its word and its value.

**The time from a document's drop to its arrival** is measured once, by
the node that sends it, as the send ends (`latency_us`, at the Send
Port's scope; `observe::Counted::Latency`): from when its transport
handed it over, on the node's own clock, where its Publication handed it
on in memory; else from when its arrival was concluded on the node that
received it, against the sending node's clock. The median over the Port's
latest hundred sends is published, and each one costs a clock reading and
a place among them. The Topology draws it on a link a node delivers to a
Party over (`TopologyLink.latency_ms`).

## Opening it

`xmip report 'Throughput and latency' --configuration <path> [--node
<node>]`, `Get-XmipReport -Name 'Throughput and latency' -Configuration
<path>` and the Reports view open it.

## Tests

`src/tests.rs`, over the one installation a test composes
(`report::fixture::Composed`), publishing what a test says.
