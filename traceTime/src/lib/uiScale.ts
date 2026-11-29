import { DEFAULT_UI_FONT_SCALE, normalizeUiFontScale } from './settings'

/** WebView supports zoom on the document element, which scales fixed-size UI text. */
export function applyUiFontScale(value: unknown): number {
  const scale = normalizeUiFontScale(value)
  document.documentElement.style.zoom = String(scale / 100)
  return scale
}
