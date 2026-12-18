# Cluster worker

One Loco worker process handles three job types through the application's SQLite queue.

| Job type | Success input | Failure input |
| --- | --- | --- |
| `CreateCluster` | `CreateSucceeded` | `CreateFailed` |
| `UpdateCluster` | `UpdateSucceeded` | `UpdateFailed` |
| `DeleteCluster` | `DeleteSucceeded` | `DeleteFailed` |

## Job execution

1. The [API](../api/cluster.md) saves the cluster through the shared model.
2. The API calls `perform_later` with typed arguments containing `clusterId`. It returns the
   success response after enqueueing, without waiting for the worker.
3. The worker's `perform` method loads the cluster from SQLite by `clusterId`, simulates the
   operation locally and passes the outcome input from the table to the shared
   [lifecycle state machine](../core/cluster.md#cluster-lifecycle-state-machine).
   The model validates and persists the transition.

## Read visibility

Get and List read SQLite directly and enqueue no jobs. As soon as the API saves an update,
Get shows the new settings in the full `Cluster` and List shows the new values included in
[ClusterSummary](../core/cluster.md#clustersummary). Both show `UPDATING` while work is pending.
