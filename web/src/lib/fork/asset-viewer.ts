import { enableIphoneSafariViewerScroll } from '#lib/fork/ios-safari-viewer-scroll.ts';
import { singleClick } from '#lib/fork/single-click.ts';
import type { Attachment } from 'svelte/attachments';

const INTERACTIVE_SELECTOR = [
  'button',
  'a',
  'input',
  'textarea',
  'select',
  '[role="button"]',
  '[role="menu"]',
  '[role="menuitem"]',
  '[role="dialog"]',
  'media-control-bar',
  'immich-time-range',
  'media-settings-menu',
  '[data-testid="asset-viewer-navbar-actions"]',
  '[data-testid="detail-panel"]',
  '[data-testid="stack-slideshow"]',
  '#activity-panel',
].join(', ');

const isMediaSurfaceTarget = (target: EventTarget | null): boolean => {
  if (!(target instanceof Element)) {
    return false;
  }
  if (!target.closest('[data-testid="viewer-content"]')) {
    return false;
  }
  return !target.closest(INTERACTIVE_SELECTOR);
};

/**
 * Single quarantined attachment for `#immich-asset-viewer`:
 * - Enables iPhone Safari tab viewer scroll / bar collapse
 * - Disables media-chrome auto-hide so video controls stay synced with tap toggling
 * - Toggles viewer chrome on deliberate single click/tap on the photo or video surface
 */
export const forkAssetViewer = (): Attachment<HTMLElement> => (node) => {
  let controlsHidden = false;

  const syncDom = () => {
    node.dataset.forkControlsHidden = String(controlsHidden);

    const navbarActions = node.querySelector<HTMLElement>('[data-testid="asset-viewer-navbar-actions"]');
    if (navbarActions) {
      navbarActions.setAttribute('aria-hidden', String(controlsHidden));
      navbarActions.inert = controlsHidden;
    }

    const videoControls = node.querySelector<HTMLElement>('media-controller > div:has(> media-control-bar)');
    if (videoControls) {
      videoControls.setAttribute('noautohide', '');
      videoControls.setAttribute('aria-hidden', String(controlsHidden));
      videoControls.inert = controlsHidden;
    }

    const videoBackdrop = node.querySelector<HTMLElement>('media-controller > .mask-smoothstep-to-top');
    if (videoBackdrop) {
      videoBackdrop.setAttribute('noautohide', '');
    }
  };

  syncDom();

  const observer = new MutationObserver(syncDom);
  observer.observe(node, { childList: true, subtree: true });

  const disableIphoneSafariViewerScroll = enableIphoneSafariViewerScroll(node);
  const cleanupSingleClick = singleClick(() => {
    controlsHidden = !controlsHidden;
    syncDom();
  }, isMediaSurfaceTarget)(node);

  return () => {
    observer.disconnect();
    cleanupSingleClick?.();
    disableIphoneSafariViewerScroll();
    delete node.dataset.forkControlsHidden;
  };
};
