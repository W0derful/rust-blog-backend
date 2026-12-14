const ISO_RE = /^(\d{4})-(\d{2})-(\d{2})(?:[T ](\d{2}):(\d{2})(?::(\d{2}))?)?/

export function pad2(value) {
  return String(Math.max(0, Number(value) || 0)).padStart(2, '0')
}

export function pad3(value) {
  return String(Math.max(0, Number(value) || 0)).padStart(3, '0')
}

/**
 * Parse the literal wall-clock parts from the backend ISO string, so dates do
 * not shift with the viewer's timezone.
 */
export function parseDateParts(value) {
  const match = String(value || '').match(ISO_RE)
  if (!match) return null
  return {
    year: match[1],
    month: match[2],
    day: match[3],
    hour: match[4] || '00',
    minute: match[5] || '00',
    second: match[6] || '00',
  }
}

/** 2026.12.14 — used in dense editorial meta. */
export function formatDate(value) {
  const p = parseDateParts(value)
  return p ? `${p.year}.${p.month}.${p.day}` : ''
}

/** 2026-12-14 — for archive / inputs. */
export function formatIsoDate(value) {
  const p = parseDateParts(value)
  return p ? `${p.year}-${p.month}-${p.day}` : ''
}

/** 2026-12-14 19:57 — article metadata + comments. */
export function formatDateTime(value) {
  const p = parseDateParts(value)
  return p ? `${p.year}-${p.month}-${p.day} ${p.hour}:${p.minute}` : ''
}

/** 2026 / 12 — archive groupings. */
export function formatMonthKey(value) {
  const p = parseDateParts(value)
  return p ? `${p.year}-${p.month}` : ''
}

export function formatYear(value) {
  return parseDateParts(value)?.year || ''
}

export function formatMonthLabel(value) {
  const p = parseDateParts(value)
  return p ? `${p.year} / ${p.month}` : ''
}

export function formatShortDate(value) {
  const p = parseDateParts(value)
  return p ? `${p.month}.${p.day}` : ''
}

export function nowIso() {
  return new Date().toISOString()
}

/** Rough reading time in minutes for a Markdown string. */
export function readingTime(markdown) {
  const text = plainText(markdown)
  const cjk = (text.match(/[\u3400-\u9fff]/g) || []).length
  const words = (text.match(/[A-Za-z0-9_]+/g) || []).length
  return Math.max(1, Math.ceil((cjk + words * 1.6) / 320))
}

export function plainText(markdown) {
  return String(markdown || '')
    .replace(/```[\s\S]*?```/g, ' ')
    .replace(/`([^`]+)`/g, '$1')
    .replace(/!\[[^\]]*\]\([^)]*\)/g, ' ')
    .replace(/\[([^\]]+)\]\([^)]*\)/g, '$1')
    .replace(/[#>*_~\-|]/g, ' ')
    .replace(/\s+/g, ' ')
    .trim()
}

export function excerptOf(text, max = 120) {
  const clean = plainText(text)
  if (clean.length <= max) return clean
  return `${clean.slice(0, max).trimEnd()}…`
}

export function pluralize(count, singular, plural = `${singular}s`) {
  return `${count} ${count === 1 ? singular : plural}`
}

export function upper(value) {
  return String(value || '').toUpperCase()
}
