# Connection preview and background runs

New connections default to **Show preview before sync**. This keeps the direction
selection and preflight review flow, including acknowledgement of destructive
Mirror plans. **Don't show preview** makes Run submit work from Connections without
changing pages. It uses the saved allowed directions: upload, download, or both
for Add Only. Interactive Mirror also supports both directions, with per-file
approval. Mirror and Archive require a single allowed direction when preview
is disabled. The form warns about destructive Mirror operations. Android widgets
use a separate create-only policy for preview-enabled Add Only and Mirror syncs;
Archive widgets run without interactive preview using saved retention settings.

The required `show_preview` boolean is stored in settings and portable connection
lists. There is no configuration migration or missing-field fallback.

Automatic runs still collect inventories and validate a transfer plan. Saved
no-preview policy authorizes the freshly collected plan, including Mirror deletes
and overwrites. Add Only still skips changed files; summaries report the skips.
Interactive Mirror starts with no actions selected. Isolated files offer Keep or
Delete; conflicting files offer Use Local or Use Remote, subject to the selected
directions. Bulk controls apply only eligible choices, and Undo restores the
reviewed state. Unselected files remain untouched. Any selected overwrite or
deletion requires final acknowledgement bound to that exact plan. Refresh clears
choices. Inventory changes between review and execution invalidate the review.
One-direction no-preview Mirror deliberately retains the automatic source-authoritative
policy above; it does not use interactive selection defaults.

No-change runs complete with a “No changes were needed” result.

## Runtime ownership

`operations::run_coordinator::RunCoordinator` is the shared entry point for run
admission. It accepts a connection ID for automatic execution, resolves a verified
configuration snapshot, and submits to `BackgroundQueue`. Neither the coordinator
nor the worker requires an AppWindow or a Slint event loop. Preparation happens in
the worker, within the Android background-execution session when applicable.

One operation is admitted at a time, including preparation and queued startup.
Configuration writes cannot change or delete its connection or provider.
Provider credential edits acquire a reservation before touching protected storage;
run admission rejects the provider while that edit is in progress. UI controls
reflect the same busy state, and configuration protection also covers imports and
already-open forms. Other connections and providers remain editable.

Connections displays **Running...** while its operation is pending or active and
**View Summary** after completion, failure, or cancellation. Activity observes the
same queue while navigation remains available. Completion is announced in the app
through the existing desktop notification adapter, and through an Android completion
notification when notification permission is available.

`activity.json`, beside settings, retains display snapshots and results across app
launches. It includes file paths but no credentials, executable requests, or
confirmation tokens. Restored unfinished work becomes a failed/interrupted result;
it is never automatically replayed. Clearing completed Activity also updates this
file. Storage failures are reported, with session results still accessible.

## Android widgets

The launcher offers **SyncPak** (icon, name, connection picker, explanation and
Run). Tap the connection
name to configure or change a widget. Each widget remembers its own selection.
Preview-enabled Add Only and Mirror connections require an opt-in during widget setup.
The widget preflights every run. In two-way Mirror it assigns Keep to new files on
either side. Overwrites, deletions and unresolved changes stop the entire run before
any transfers for those modes. Archive connections are always available regardless
of the preview setting. Widget archive runs skip interactive preview and apply the
saved retention setting, including deletion of older archives. Unverified entries can be
selected, and their button opens SyncPak for verification.

A Run PendingIntent targets the non-exported foreground service directly. No
Activity is opened. The service submits a connection ID through the same coordinator
as the app, revalidating the selected widget connection, consent, verification and
allowed directions. The opt-in is stored per widget. All
widgets hide Run while any connection is preparing or running.
An empty widget provides an Open SyncPak action.

Application owns the JNI host, document-tree adapter, network permission checks,
TLS setup and a process-wide queue. Opening or closing the app screen cannot create
a second queue or cancel a service-owned run. Android initialization uses filesDir
for the settings location, preserving the existing application's files. The local
ndk-context adapter permits both the service/Application and NativeActivity to
register the same process application context; it does not change credential
storage or encryption.

The foreground notification covers preparation and transfers and provides Cancel.
It is removed when the operation ends, and a completion notification opens that
operation's saved results. **Review required** results can open a fresh preview from
Activity or directly from the Android notification. The create-only policy also
stops when a destination file appears during execution and reports additions that
already completed. Background uploads under this policy require documented
conditional-write support on the configured endpoint. Notifications require the system's notification permission;
the widget picker requests it on Android 13 and later. File observation and worker
completion callbacks refresh all widget instances when settings or run state change.
Preview-enabled Add Only and Mirror connections remain protected even if a widget's old Run intent is
used after the setting changes. Unfinished work is never automatically replayed.

See [the widget device checklist](android-widgets.md) for launcher and cold-start
validation.

Read-only (Add-only) previews preselect safe copies, with per-file Keep/Undo and
section Keep All/Undo All controls. These choices never authorize overwrites or deletes.
Files at matching paths are In Sync when sizes match and both known modification
times either match each other exactly or are at or before the connection's last
successful completion. Matching timestamps take precedence even on the first run.
Otherwise, without a
successful run, or with either timestamp missing or newer, they are conflicting.
Timestamps are compared directly without clock adjustments. User decisions, including
prefilled choices and leaving entries untouched, are final for that run.
Zero-change reviews can be accepted and completed to advance this cutoff. Failed
and cancelled runs never advance it. Changes during a run are intentionally ignored.
Preflight lists objects without downloading contents or fetching
per-file comparison metadata. No comparison history is needed for this rule.
