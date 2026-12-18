# Internal Cluster API

## Routes

| Method | Path | Success |
| --- | --- | --- |
| GET | `/internal-api/clusters` | 200 `ClusterSummary[]` |
| GET | `/internal-api/clusters/{cluster_id}` | 200 `Cluster` |
| POST | `/internal-api/clusters/{cluster_id}/actions/changeLifecycleState` | 200 updated `Cluster` |

List returns [summaries](../core/cluster.md#clustersummary) or `[]` when empty. Get and a
successful lifecycle change return the full [Cluster](../core/cluster.md).

## Change lifecycle state

Send only the target `lifecycle_state`. For example, an operator can manually move a
`FAILED` cluster to `ACTIVE` with this request body.

```json
{"lifecycle_state":"ACTIVE"}
```

The model validates the target enum and reads the current state from SQLite. It accepts
any current-to-target pair listed in the
[shared state machine](../core/cluster.md#cluster-lifecycle-state-machine).
It saves the target and `time_updated` together only if `cluster_id` and the state it read
still match. The action leaves configuration unchanged and returns HTTP 200 synchronously
with the updated `Cluster`.

The action enqueues no jobs, even when setting `UPDATING` or `DELETING`. It does not cancel
existing jobs. Workers still apply the usual state checks to outcomes.

## Errors

- HTTP 400 for malformed input, missing `lifecycle_state` or an unknown lifecycle value.
- HTTP 404 for an unknown `cluster_id` on Get or the action.
- HTTP 409 Conflict if the state machine disallows the pair or the stored state changes
  between the model’s read and write. The response includes the current `lifecycle_state`.
  The request saves no changes.
