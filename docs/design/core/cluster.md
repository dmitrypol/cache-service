# Cluster model

## Proposed schema and validation

### Immutable fields

Clients choose `clusterMode` at creation. PATCH may repeat the stored value but cannot change it.

| Field | Type | Allowed values |
| --- | --- | --- |
| `clusterMode` | enum | `"sharded"` or `"non-sharded"` |

### Updatable fields

Clients set these fields at creation and can change them later with PATCH.

| Field | Type | Description or allowed values |
| --- | --- | --- |
| `displayName` | string | Nonblank cluster name |
| `softwareVersion` | enum | `"Redis 7.0"`, `"Valkey 7.2"`, `"Valkey 8.1"`, `"Valkey 9.2"` |
| `nodeMemoryInGBs` | number | 1–100 GB per node, inclusive, in both cluster modes |
| `nodeCount` | integer | See [Node counts by cluster mode](#node-counts-by-cluster-mode) |
| `shardCount` | integer | See [Node counts by cluster mode](#node-counts-by-cluster-mode) |

The Cluster model follows the shared [model validation policy](../README.md#model-validation).

### Service-managed read-only fields

Users cannot set these fields at creation or edit them later. Only the service assigns or
updates them. Clients can read them in responses and must omit them from POST and PATCH bodies.

| Field | Type | Description or allowed values |
| --- | --- | --- |
| `clusterId` | string | Immutable primary identifier assigned by the service on creation |
| `lifecycleState` | enum | `CREATING`, `UPDATING`, `ACTIVE`, `DELETING`, `DELETED`, `FAILED` |
| `lifecycleDetails` | string | Optional service message about the current state |
| `timeCreated` | string | RFC 3339 timestamp of cluster creation |
| `timeUpdated` | string | RFC 3339 timestamp of the last cluster update |

For a `FAILED` cluster, `lifecycleDetails` can explain the failure and suggest how to resolve it.

## Cluster lifecycle state machine

The shared model inserts each new cluster in `CREATING`. The API exposes each Rust state name
in uppercase through `lifecycleState`, so `Creating` maps to `CREATING` and `Active` to `ACTIVE`.

The [rust-fsm](https://docs.rs/rust-fsm/latest/rust_fsm/) definition below is the complete
set of transitions for both APIs and the worker. Each rule reads `CurrentState(Input) => NextState`.

```rust
use rust_fsm::state_machine;

state_machine! {
    cluster_lifecycle(Creating)

    Creating(CreateSucceeded) => Active,
    Creating(CreateFailed) => Failed,

    Active(UpdateRequested) => Updating,
    Updating(UpdateSucceeded) => Active,
    Updating(UpdateFailed) => Failed,

    Active(DeleteRequested) => Deleting,
    Deleting(DeleteSucceeded) => Deleted,
    Deleting(DeleteFailed) => Failed,

    Failed(SetActive) => Active
}
```

Public PATCH and DELETE supply `UpdateRequested` and `DeleteRequested`, respectively.
The worker supplies the success or failure input when a job finishes, including Create.
The state machine rejects any state and input pair missing from the definition.

For an existing cluster, the model evaluates the input against the state loaded from SQLite.
It writes the next state and any changed settings in one conditional update matching both
`clusterId` and the state it read. If no row matches, the model treats the write as stale
and leaves the stored record untouched.

The [internal action](../internal-api/cluster.md#change-lifecycle-state) accepts any single
transition in the table. The model selects the input that maps the stored state to the
requested target. It rejects unlisted pairs. `DELETED` has no outgoing transitions.

Only an operator can trigger `SetActive` from `FAILED`. Use it after confirming the cluster
is ready following a correction or to deliberately reset the local demo. Recovery is never
automatic.

## Node counts by cluster mode

Both ranges are inclusive.

- `nodeCount` must be an integer from 1 to 5 per shard in sharded mode or in total in
  non-sharded mode.
- Sharded clusters require an odd integer `shardCount` from 3 to 25, supplied explicitly on Create.
- Non-sharded clusters require `shardCount` to be `0`. On Create, clients can supply `0` or omit
  the field. Only in the latter case does the model default it to `0` before validation.

An explicit `null` is invalid for `shardCount` on both Create and PATCH.

PATCH retains the stored `shardCount` when omitted. Any supplied value must match the
stored cluster mode. Both `Cluster` and `ClusterSummary` always include `shardCount`.

| Example | `"sharded"` | `"non-sharded"` |
| --- | --- | --- |
| `nodeCount` | 2 nodes per shard | 2 nodes in the entire cluster |
| `shardCount` | 3 | 0 |
| Total nodes | `nodeCount × shardCount` = 2 × 3 = 6 | `nodeCount` = 2 |

## ClusterSummary

Each List result contains only the following fields from `Cluster`, with the same types and
[validation rules](#proposed-schema-and-validation).

- `clusterId`, `displayName`, `lifecycleState`
- `softwareVersion`, `clusterMode`, `nodeCount`
- `shardCount`, `nodeMemoryInGBs`

`ClusterSummary` excludes `lifecycleDetails`, `timeCreated` and `timeUpdated`.
