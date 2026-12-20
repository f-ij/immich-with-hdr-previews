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

## Included Native AVIF Preview Support

- **Isolated AVIF encoder** (`native/crates/native_core/src/avif.rs`, `native/crates/native_core/tests/avif.rs`): adds `AVIF` as a first-class image format alongside JPEG, JPEG XL, and WebP using Immich `v4.0.0`'s own linear-light `libvips` HDR pipeline (`Hdr::Native` → 10-bit BT.2020 PQ CICP AVIF for HDR inputs, 8-bit ICC AVIF for SDR inputs, 4:2:0 subsampling for Apple Silicon hardware AV1 decoding).
- **Minimal upstream hooks:** 1–3 line enum/dispatch additions in `native_core/src/{lib,io}.rs`, `server/src/enum.ts`, `open-api/immich-openapi-specs.json`, `packages/sdk/src/fetch-client.ts`, and `web/src/routes/admin/system-settings/ImageSettings.svelte`.

## Safety Boundaries

- No database migrations, tables, or columns are added.
- Generated `.avif` previews are ordinary `asset_files` records and can be replaced at any time by switching format and running thumbnail regeneration on stock Immich.

## Updating From Upstream

1. Fast-forward `main` from `immich-app/immich:main`.
2. Fetch upstream release tags and select the new release baseline.
3. Rebase or port the web UI changes onto the new release tag on `main-f-ij`.
