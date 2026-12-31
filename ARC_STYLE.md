# Arc Style on Windows

## Investigation and implementation plan

1. Register a third choice in ui.rs TABS. Old pengaturan.json contains side_tabs. Preserve that choice. Use Arc on fresh profiles. Store only presentation preferences alongside Settings.
2. App::sync owns WebView2 bounds, seek and omnibox EDIT windows. Reserve space adjacent to the page and inside the downloads panel. Use side_x for mirrored coordinates. Paint with Surface, Canvas, existing fonts, DPI, colors and Hit dispatch. Keep caption buttons, bookmarks, notices and utility commands.
3. Store ordered folder and essential membership in sesi.json keyed by session slots. Remap to live Tab IDs on load. Existing bookmark folders and tab color groups have different semantics. Reuse the name dialog and menu host.
4. Use Ev::Pin, App::activate, View::suspend, Tab::sleeps and App::close. Automatic sleep excludes pinned tabs. Switch away before manual suspension. Protect downloads and private/Meteor state.
5. Reuse Pop, extension actions, View::permits, Ev::Revoke, blocker and night settings and memory reports. Windows lacks an app-level Share or Find command. Verify available native alternatives.
6. Check minimum width, mirrored placement, DPI, popup and drag targets.
7. Build and test session compatibility, moves, layout and lifecycle boundaries. Interactive WebView2 behavior requires a desktop.

Risks include stale tab IDs after reorder, asynchronous permission replies, small windows with downloads open, and losing control of the native address edit when hiding the sidebar.

## Implementation and use

Select **Settings → Tabs → Tab layout → Arc Style**. A new or unconfigured profile starts with Arc on the left at 268 logical pixels. Existing profiles keep their saved choice. Drag the inner edge between 224 and 440 logical pixels, subject to available window space. Hover at the top-right edge for native window controls. When the sidebar is hidden, the popup includes a reopen button. Hover over the original left or right edge for a temporary preview. Click the visibility button in the preview to pin it open. Ctrl+L also reopens the sidebar. Click or right-click the sidebar logo for the application menu.

- Drag a website between the address bar and the divider, or choose Move to Essentials from its context menu. Drag across a shortcut to insert before or after it. A red outline marks an invalid destination. Removing an Essential returns it to Pinned. Unpinning returns it to temporary tabs.
- Right-click the Pinned header or a blank area of the sidebar and choose Add Folder. Right-click a folder to create a child, rename or delete. Deleting a folder promotes its contents to the parent. Drop on the middle of a folder to nest, near either edge to reorder, or on Pinned to return to the root. Open Folder expands the path to its first tab and activates that tab. Move to Folder lists nested paths.
- Minus switches away from a pinned website before calling the existing suspension path. X removes a sleeping pin. Internal pages have no WebView to suspend. Use the context menu for Essential actions. Clear leaves a home tab if all surviving websites are asleep or no pins remain.
- The sliders button opens site controls with Share, Copy Link, Find, Bookmark and Translate. Bookmark uses the current page URL and Translate opens the existing language menu. Share prepares a draft with the default mail handler. Find uses WebView2's native Find interface. Ad blocking and adaptive dark mode are the existing global preferences. Microphone reflects the selected origin and allows resetting a stored decision. The website must request access again. Resource Usage uses the browser memory report.
- Normal session storage saves only ordered references, folder names, parents and collapse state in arc_nodes. A tab reference is a slot in the same session's tab array, mapped back to the new runtime ID after loading. This keeps equal URLs distinct and excludes Meteor tabs. Private windows skip session writes. With restore disabled, Arc restores pins in the background and starts on Home.

## Fixed sidebar sections

- Navigation, the address field, Essentials, the pinned tree, Clear and New Tab remain fixed. Only the temporary rows use a scroll offset. The native drawing surface and its hit targets share the same bounds between New Tab and the footer. Wheel deltas retain their fractional remainder. No scrollbar is drawn.
- If the window cannot fit the whole pinned tree or Essentials grid, small page controls expose the remaining entries without scrolling either section. The folder glyph follows each saved collapse flag.
- The footer shows the current profile and opens the profile picker, including New Profile. Gennium uses separate profile windows and sessions. Downloads follows the existing preference, with the existing Downloads page as a fallback when the panel cannot fit.
- The saved hidden preference and transient preview are independent. The existing Win32 timer samples a six-logical-pixel activation strip, animates the same sidebar and waits 240 ms after leaving before retracting. Open menus, active input and dragging keep the preview visible. All native window buttons use centered square hit areas.

## Refinement and validation

- src/arc.rs handles the sidebar, drag targets, contextual menus, and site actions. src/arc_window.rs owns a non-activating Win32 popup and its hover timer. The timer operates only in windowed Arc mode. src/app.rs connects hit testing, activation and the existing window commands. src/ui.rs handles the zero-height toolbar path, menu placement, and five-button row.
- The locked Windows development build succeeded. Three unrelated media test fixtures in the workspace omit thumbnail. For regression testing, separate copies under target supply empty thumbnail values in those fixtures, distinct test executable names and extra capture code for comparing layouts. No media source edits were made in the workspace.
- The latest isolated suite under target/arc-sticky passed 106 tests, failed two and skipped four. The failures were the download-history translation key in dl.rs and the contrast assertion in look.rs. All four Arc unit tests and three separately run Windows tests passed.
- Horizontal and Vertical renders of the same Settings scene matched their respective pre-refinement bitmaps byte for byte. The layout test exercised left and right positioning, three widths, layout switching, logo actions, quick-action layout, dragging to Essentials and reordering, folder moves, saved hierarchy, resizing and Clear. An isolated window test checked the hover geometry with supplied pointer positions, fade state and native minimize, maximize, restore and close. The WebView2 test exercised bookmark add/remove, translation menu dispatch, suspension, restoration, native Find invocation and removal on a local HTML page.
- Additional tests covered fixed row positions, fractional and regular wheel input, programmatic selection, compact overflow in both themes at 96, 120, 144 and 192 DPI, the active profile and new-profile menu entries, both Downloads destinations, square button geometry and preview transitions on both edges. Input was simulated. Physical touchpad gestures, physical monitor transitions and launching a separate real profile were not tested. The visual comparison covers one scene per legacy layout.
