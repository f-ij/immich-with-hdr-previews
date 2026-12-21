# Fork Notes

This is a personal Immich fork based on upstream `v4.0.0`, keeping all custom code quarantined in dedicated directories/files with minimal 1–5 line hooks in upstream files so future upstream merges stay as automatic as possible.

## Branch Structure

- `main` is a fast-forward mirror of `immich-app/immich:main`.
- `main-f-ij` is the active fork branch and GitHub default branch, based on upstream `v4.0.0`.
- `main-fork-hdr` is the previous default branch that included the legacy external-CLI HDR AVIF workaround.

## Quarantined Custom Modules

### 1. Web UI (`web/src/lib/fork/`)
All custom web UI code, styles, and specs live in `web/src/lib/fork/`:
- `fork.css` — single CSS entrypoint (1-line `@import` in `web/src/app.css`).
- `asset-viewer.ts` + `viewer-controls.css` + `single-click.ts` — single `forkAssetViewer()` attachment on `#immich-asset-viewer` that enables tap-to-toggle viewer & video controls (keeping close reachable), disables media-chrome auto-hide, and enables iPhone Safari viewer scroll.
- `pwa-standalone.css` — iPhone/iOS standalone PWA edge-to-edge full-screen (`100dvh`) and safe-area inset rules for the navbar, timeline layout, and asset viewer.
- `swipe.ts` — horizontal swipe recovery after canceled pinch gestures.
- `ios-safari-scroll.ts`, `ios-safari-overview-shell.{ts,css}`, `ios-safari-viewer-scroll.{ts,css}` — iPhone Safari tab bar collapse and scrubber touch handling.

Upstream `web/` files touched (minimal hooks only):
- `web/src/app.html` (viewport-fit + standalone meta tags)
- `web/src/app.css` (1-line `@import`)
- `web/src/lib/components/asset-viewer/AssetViewer.svelte` (`forkAssetViewer()` attachment + `SwipeEvent` type)
- `web/src/lib/components/asset-viewer/PhotoViewer.svelte` (`swipe` + iPhone Safari `zoomImageAction` options)
- `web/src/lib/actions/zoom-image.ts` (`touchAction` & `shouldZoomOnSingleTouch` options)
- `web/src/lib/components/timeline/Timeline.svelte` & `web/src/routes/(user)/photos/[[assetId=id]]/+page.svelte` (`iphoneSafariOverviewShell`)
- `web/src/routes/admin/system-settings/ImageSettings.svelte` (`AVIF` format option)

### 2. Native AVIF Preview Support (`native/crates/native_core/src/avif.rs`)
- Isolated AVIF encoder (`avif.rs` + `tests/avif.rs`) using Immich `v4.0.0`'s own linear-light `libvips` HDR pipeline (`Hdr::Native` → 10-bit 4:2:0 Main-profile BT.2020 PQ AVIF for HDR inputs, 8-bit ICC AVIF for SDR inputs).
- Minimal 1–3 line enum/dispatch hooks in `native_core/src/{lib,io}.rs`, `server/src/enum.ts`, `open-api/immich-openapi-specs.json`, and `packages/sdk/src/fetch-client.ts`.

## Safety Boundaries

- No database migrations, tables, or columns are added.
- Generated `.avif` previews are ordinary `asset_files` records and can be replaced at any time by switching format and running thumbnail regeneration on stock Immich.
