# Cluster worker

One Loco worker process handles three job types through the application's SQLite queue.

| Job type | Completion input |
| --- | --- |
| `CreateCluster` | `CreateSucceeded` |
| `UpdateCluster` | `UpdateSucceeded` |
| `DeleteCluster` | `DeleteSucceeded` |

## Job execution

1. The [API](../api/cluster.md) saves the cluster through the shared model.
2. The API calls `perform_later` with the cluster ID, software version, per-node memory, node count
   and shard count. Create and Delete use the saved values. Update uses the values from before the
   save. The API returns success after enqueueing, without waiting for the worker.
3. The Update worker reads the requested values from the cluster row while it is `UPDATING`.
   It compares memory, node count, shard count and software version with the queued values.
   It calls the corresponding Compute placeholder for each previous value that is present and
   differs from the saved value.
4. The worker's `perform` method passes the completion input from the table to the shared
   [lifecycle state machine](../core/cluster.md#cluster-lifecycle-state-machine).
   The model loads the cluster by `cluster_id`, checks the transition and saves the new state.
   Database errors are returned to Loco as job errors.

## Read visibility

Get and List read SQLite directly and enqueue no jobs. As soon as the API saves an update,
Get shows the new settings in the full `Cluster` and List shows the new values included in
[ClusterSummary](../core/cluster.md#clustersummary). Both show `UPDATING` while work is pending.
