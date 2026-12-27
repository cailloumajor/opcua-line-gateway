# Production metrics and traceability

This proposal keeps one executable and one OPC-UA session per configured
machine. A gateway can collect metrics across a workshop while exchanging part
sheets with just the machines on one line. The existing line identifier belongs
to traceability. Metric identities must remain unique across that wider scope.

Metrics and traceability write to distinct databases on one ClickHouse server.
ClickHouse is the only metrics destination. Keep the name
`opcua-line-gateway` through migration so package upgrades preserve the service,
paths and PKI. If multi-line deployments become the norm, consider
`opcua-production-gateway` in a separate release with a package upgrade test.

## Two independent companion specifications

Keep the [traceability model](information-model.md) unchanged. Define a
separate production metrics specification with its own namespace URI,
versioned NodeSet2 XML and business definitions. A PLC can expose either
root or both. Neither model imports the other. The gateway browses only
the roots enabled for that machine.

### Equipment variants

The following example is a starting point for controls engineers to review.
The common NodeSet defines an abstract `ProductionMetricsType`. Equipment
families derive concrete types in their own namespaces. Each PLC instantiates
the appropriate type in its instance namespace.

```text
ProductionMetricsType (abstract)
  CompletedCycles       UInt64    mandatory
  LastCycleDuration     Double    optional, seconds
  AcceptedParts         UInt64    optional
  RejectedParts         UInt64    optional

PressMetricsType extends ProductionMetricsType
  PeakForce             Double    mandatory, kN

TestBenchMetricsType extends ProductionMetricsType
  AcceptedParts                   mandatory, inherited
  RejectedParts                   mandatory, inherited
  LastTestDuration      Double    mandatory, seconds
```

A press stroke can produce several parts. A test bench can retest one part.
Keep cycles and parts separate. For this draft, a completed cycle increments
once at normal completion, excluding aborted cycles. Duration runs from start
to completion including pauses. Count each part once at final disposition
on that equipment, excluding intermediate retests. Never sum station counts
as line output without identifying the final counting station.

A family can require an optional field or add a new measurement. It must
preserve inherited definitions, units and types. An absent optional counter
means unavailable. Zero is a measured value. For continuous equipment without
cycles, move cycle fields into a cyclic equipment subtype before adoption.

For each field, agree on the qualified BrowseName, definition, OPC-UA type,
unit, update event, validity and reset rules. For example, propose persistent
counters with an explicit reset epoch. Start a new baseline on epoch change
and flag unexplained decreases. Review these examples against actual PLC
sequences before publishing the NodeSets.

### Discovery and validation

Resolve the configured root by namespace URI and identifier. Follow
`HasTypeDefinition` and the subtype hierarchy to select a supported family.
Browse `HasComponent` variables and match by namespace URI and BrowseName.
Map inherited fields to the same metric key across equipment. Never use a
localized DisplayName or a session namespace index as a storage key.

Validate required fields, types and units before collection. Report the machine,
type and failing field on mismatch. Keep traceability running independently.
Ignore unknown extensions with a diagnostic. Rebuild bindings on reconnect.
Use the model to identify counters and durations and the gateway configuration
to set polling cadence. Subscriptions provide current values. Capturing every
cycle duration would require a separate event or buffered history contract.

## What to migrate

| Source | Behaviour to preserve | Compatibility check |
| --- | --- | --- |
| [Proxy](https://github.com/cailloumajor/opcua-proxy/tree/fdd09bb) | Map named tags and container components to defined metrics. | Compare first values and changes against the proxy’s `val` and `ts` maps by machine and tag. |
| [WebHMI bridge](https://github.com/cailloumajor/opcua-webhmi-bridge/tree/ccaab3a) | Monitor changes and periodically read a separate set of nodes for history. | Replay a SIMATIC structure and an array of structures. Check field names, types, element indices and samples when values stay constant. |
| Line gateway | Discover mailboxes, maintain the PLC heartbeat, handle save and load requests and archive part sheets. | Run the existing integration suite with the original TOML and repeat with metrics enabled. |

Leave Centrifugo publishing, subscription snapshots and WebHMI connection
status with the existing services while clients still depend on them. The
proxy README describes MongoDB, but the inspected Rust code publishes to
Centrifugo. Neither backend nor the bridge's InfluxDB writer is part of the
new gateway. Use local TOML initially. Sites using the proxy configuration
API need an export and a way to apply changes before cutover.

## Configuration boundary

Use the presence of a machine section to enable each capability. Derive the
gateway's active services from the union of machine requirements. Validate the
whole configuration before opening files or connecting to a PLC.

| Machine sections | Required resources |
| --- | --- |
| `traceability` | Existing common traceability settings, cache and part sheet writer |
| `metrics` | A typed metrics root and common metrics storage settings |
| Both | Both sets of resources and one shared OPC-UA connection |
| Neither | Reject configuration and identify the machine |

Keep endpoint security, PKI and credentials in the existing connection layer.
Reject ambiguous bindings within a machine.

### Shared ClickHouse server

Configure the endpoint once under `[clickhouse]`. Each enabled capability
selects its own database and tables. Reject empty database names and equal
database names in combined mode. The names below are examples.

This **proposed** TOML replaces the packaged example's
`[traceability.database]` block and adds metrics to PLC1. Keep the existing
OPC-UA and mailbox settings. For metrics alone, omit all traceability sections.
For traceability alone, omit all metrics sections. Both modes use
`[clickhouse]`.

```toml
[clickhouse]
url = "https://localhost:8443"
user = "line_gateway"

[clickhouse.tls]
ca_file = "/etc/opcua-line-gateway/db/ca.crt"
cert_file = "/etc/opcua-line-gateway/db/client.crt"
key_file = "/etc/opcua-line-gateway/db/client.key"

[traceability.database]
default_database = "traceability"
part_sheets_drain_period = "10s"
general_part_sheet_table = "part_sheet_general"
operation_part_sheet_table = "part_sheet_operation"

[metrics.database]
default_database = "production"
table = "samples"

[machines.PLC1.metrics]
namespace_url = "urn:example:plc"
machine_nid = 1200
poll_interval = "5s"
```

The example assumes one account with access to the enabled databases. Move
the existing mTLS settings to `[clickhouse.tls]`.
If a site requires separate accounts, scope authentication per capability
while keeping the endpoint shared.

The metrics root is independent of the traceability machine object. Accept
numeric or string identifiers and reject zero polling intervals. Subscribe
to changes by default and periodically sample fields marked for polling in
the equipment profile. No per-tag list is required.

## Runtime and failure handling

- In `src/lib.rs`, build optional shared services once. Only traceability
  opens redb and starts the part sheet drain. Build a shared ClickHouse
  client and clone it for each enabled capability, setting the default
  database on each clone before starting independent queues and insert tasks.
  Never change the database on a shared client during a write.
- In `src/opcua/session_manager.rs`, supervise the connection and pass the
  selected services to `src/opcua/session.rs`. Keep the connection deadline
  separate from browsing and type loading. The current two-second timeout
  covers all of session startup.
- Start independent tasks on the same session. Preserve the existing
  traceability startup checks. Retry failed metrics discovery independently
  so a missing tag cannot interrupt mailbox processing. Use a dedicated
  subscription for changes and batch periodic reads by interval. Skip missed
  ticks. Load SIMATIC type definitions before decoding structured values.
- Send samples through a bounded queue without waiting in OPC-UA callbacks.
  Batch writes by size or age. Retry transient failures with bounded backoff.
  For an initial best-effort policy, count and log dropped samples on overflow
  and expose queue depth and last successful insert. Confirm acceptable loss
  with operators before rollout. A durable metrics queue would be needed for
  lossless buffering during outages.
- On disconnect, cancel and join both sets of session tasks before rebuilding
  subscriptions. On shutdown, stop producers first and give the metrics writer
  a bounded flush period. Report unflushed rows separately from part sheets.

## ClickHouse sample model

Start with a separate MergeTree table ordered by
`(gateway_id, machine_id, metric, field_path, collected_at)`. Use a stable
gateway identifier independent of the line, initially the application URI.
Record the equipment type URI, type identifier and model version for each
sample. Store one row per scalar leaf with these additional rules.

- Record UTC collection time for every read and retain the nullable OPC-UA
  source timestamp and status code. A periodic sample can have the same source
  timestamp as the preceding sample. Preserve both observations.
- Keep the OPC-UA type and separate nullable signed, unsigned, floating-point,
  Boolean and string values. Check that exactly one value is present for a
  supported good reading. Store bad quality with no value. Count unsupported
  types and include the source in diagnostics.
- Represent nested field paths as arrays of segments and preserve array
  indices. Use an empty path for a scalar. Verify decoding against bridge
  fixtures before enabling structured sources.
- Expect an initial observation after reconnect and possible duplicates after
  ambiguous insert failures. Calculate production from counter differences
  with explicit reset handling. Counting rows would overstate production.

## Migration and acceptance

- **Inventory each site.** Map partner IDs to machine keys, export tags and
  containers, and map bridge monitor and record lists to model fields.
  Document unit conversions and gaps. Keep legacy collection active for
  machines awaiting a PLC model update. Keep secrets out of exports.
  Record sample rates, retention,
  dashboard dependencies and the PLC session budget.
- **Validate the models.** Publish draft NodeSets for two equipment
  families. Test import on target PLCs, inherited fields, omitted optional
  fields, wrong units, counter resets and namespace index changes. Compare
  counts against known production runs including scrap and retests.
- **Separate the services.** Update `crates/config`, the generated schema,
  packaged examples and runtime together. For existing traceability-only
  files, accept the legacy URL, user and TLS settings under
  `[traceability.database]` when `[clickhouse]` is absent. Reject conflicting
  definitions. Before enabling metrics, move those settings to the shared
  section and verify that each writer targets its own database.
  Test all three modes, mixed
  machines, missing common settings and empty machines. Start metrics alone
  without a redb path, mailbox model or part sheet database.
- **Pilot one machine.** Create the metrics table and grant insert access.
  Compare scalar changes and periodic samples over a production shift,
  including a counter reset and a PLC restart. Then compare container
  membership and structured data. Check gaps, duplicates, latency and row
  volume before setting retention and queue limits.
- **Exercise combined mode.** Keep a single owner of PLC mailbox writes.
  Enable metrics on the existing gateway. Simulate an unavailable metrics
  table and a full queue while testing heartbeat, save and load. Verify one
  session per gateway machine and no duplicate subscriptions after recovery.
  Test a full server outage separately. Both writers lose access together.
  Verify that part sheets queue in redb and drain after recovery, and
  reconcile metrics gaps with the drop counters.
- **Cut over by machine.** Switch historical dashboards to ClickHouse after
  validating totals. Keep old history readable. Disable redundant collectors
  only after checking live HMI dependencies. Retain the previous binary,
  configuration and credentials for rollback. Stop the new instance before
  restoring them, reuse the unchanged traceability cache and resume the old
  collectors. Record the cutover times to reconcile overlapping samples.
