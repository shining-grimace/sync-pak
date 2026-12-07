# Android widget device checklist

Build with `./android/gradlew --project-dir android :app:assembleDebug`. The APK is
`android/app/build/outputs/apk/debug/app-debug.apk` and contains ARM64 and x86_64.

1. Install the APK on a test device and configure verified upload-only, download-only,
   and both-ways Add Only connections. Use a disposable folder/bucket for transfers.
   Configure a preview-enabled two-way Mirror, a preview-enabled Archive with
   retention set to one archive, and one unverified connection.
2. Confirm **SyncPak** is the only entry in the launcher's widget picker and defaults
   to 2×2 cells. Add two instances and select different connections. Confirm the
   preview-enabled Mirror asks for create-only consent, and the unverified
   entry offers **Verify in app**.
3. Check the widget's icon, app name, connection selector, Run button and explanation
   fit at its default size. Resize it down to its minimum height (112dp) and confirm
   the same layout remains, including the logo above the connection selector. Check
   long names, large text, empty lists, and screen-reader labels. An empty widget
   should offer **Open SyncPak**.
4. Close the app without force-stopping it. Tap Run on a widget. Confirm no app screen
   opens, the foreground notification appears, and all widgets hide Run. Widgets
   selecting the active connection show Running in place of the explanation.
   Widgets selecting other connections keep their
   normal labels, dim their foreground elements, and show "Another connection is
   running". Confirm their normal appearance returns when the run finishes. Repeat
   with two widgets selecting the same connection; both should show Running.
5. Open the app during a widget run. Confirm Activity contains the same operation,
   another run cannot start, and the active connection/provider cannot be modified.
   Navigate around and return home; the operation should continue.
6. Cancel from the notification and separately from Activity. Confirm the operation
   stops at its next safe boundary, results are retained, the ongoing notification
   disappears and widgets become usable again. Repeat during preparation.
7. Finish a run. Confirm the completion notification reports transfers and skipped
   files, and tapping it opens that exact saved result. Repeat with no changes,
   inaccessible credentials/folders, network failure and a failed transfer.
8. Start a run from the app and confirm both widgets reflect it. Rapidly tap Run on
   multiple widgets; only one operation may be admitted.
9. Change a selected connection to require preview, delete it, or unverify it. Check
   the widget refreshes and that any stale Run action cannot bypass the new policy.
10. Restart the Android process, then run from a widget before opening the app.
    Check Keystore credentials, TLS and document-tree access work without Activity
    initialization. Open the app afterwards and confirm it uses the same runtime.
11. Interrupt the process during a run. On next startup, confirm interrupted history
    is reported and the sync is not silently repeated. Test notification permission
    denied and granted; saved results must remain accessible in either case.
12. Select Light and Dark in the app's appearance settings, including selections
    opposite to the phone's theme. All widget instances should use the app's primary colour
    for their outlines, text and icons, with its app background as the fill. Check
    the outline remains clearly visible around all four rounded corners and straight
    edges at each widget size. Select
    System and switch the phone's theme with the app open and closed. Check disabled
    Run buttons remain distinguishable and widget sizes remain unchanged.
13. Open the connection picker with each app appearance selection (Light, Dark and
    System), including selections opposite to the phone's theme. Check its background,
    text, radio buttons and Open SyncPak button match the app palette. Confirm only
    one heading, **Choose connection**, appears. Change appearance in the app while
    the picker is in the background, then return and check it adopts the new theme.
    Repeat immediately after restarting the process to exercise the cached preference.

14. Add a new file on either side of the two-way Mirror. Run it from its widget and
    check both files are copied. Change a file present on both sides and add a
    separate new file. Confirm the widget stops before either transfer and Activity
    shows **Review required**. Tap the notification and confirm it opens a fresh
    preview in the original direction. With notifications disabled, open the
    Activity result and use **Review Changes**.
15. During a create-only run, create a destination file after preflight and before
    its transfer. Confirm the existing file stays intact and the result lists any
    additions already completed. Repeat for an S3 multipart upload.

Automated validation covers Rust admission/eligibility and application-context
registration, Android target compilation, Kotlin and RemoteViews resource compilation,
and APK packaging. Real launcher interaction and Android service lifetime require
this device test; build-time checks cannot establish those behaviors.

16. Select the preview-enabled Archive in a widget. Run it twice and confirm no
    interactive preview opens, a usable archive is created each time, and only the
    older archive owned by this connection is pruned according to saved retention.
    Disable preview and repeat; widget availability and behavior should be unchanged.
