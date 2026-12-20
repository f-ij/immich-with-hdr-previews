# Fork Notes

This is a personal Immich fork carrying web UI and iPhone Safari usability improvements on top of upstream Immich.

The previous custom HDR AVIF preview workaround has been removed now that upstream Immich (`v4.0.0`+) natively supports HDR preview images. The historical HDR workaround branch (`main-fork-hdr`) is kept for reference.

## Branch Structure

- `main` is a fast-forward mirror of `immich-app/immich:main`.
- `main-f-ij` is the active fork branch and GitHub default branch, based on upstream `v4.0.0`.
- `main-fork-hdr` is the previous default branch that included the custom HDR AVIF preview workaround.

## Included Web UI Changes

- **Tap-to-toggle viewer controls** (`AssetViewer`, `AssetViewerNavBar`, `PhotoViewer`, `VideoNativeViewer`, `VideoWrapperViewer`, `single-click`): single click/tap on a photo or video toggles the top navbar actions and video controls while keeping the close button reachable, without triggering on double-click or drag.
- **Swipe recovery after pinch gestures** (`swipe`): restores horizontal asset swiping after a canceled pinch gesture.
- **iPhone Safari bar collapse & scrolling** (`ios-safari-scroll`, `ios-safari-overview-shell`, `ios-safari-viewer-scroll`, `zoom-image`, `Timeline`, `Scrubber`, photos page): lets iPhone Safari's address and tab bars collapse in both the photo overview and asset viewer while preventing unwanted page panning when scrubbing the timeline or zooming.
- **iPhone Add to Home Screen (standalone PWA) edge-to-edge layout** (`app.html`, `app.css`, `AssetViewer`, `AssetViewerNavBar`, `VideoNativeViewer`, `Scrubber`): enables `viewport-fit=cover` with `black-translucent` status bar so standalone PWA mode uses the full screen edge-to-edge while padding interactive controls around safe-area insets.

## Safety Boundaries

- No server, database, SDK, or OpenAPI changes are included on `main-f-ij`.
- Stock upstream Immich can be restored at any time without migrations or thumbnail regeneration.

## Updating From Upstream

1. Fast-forward `main` from `immich-app/immich:main`.
2. Fetch upstream release tags and select the new release baseline.
3. Rebase or port the web UI changes onto the new release tag on `main-f-ij`.
