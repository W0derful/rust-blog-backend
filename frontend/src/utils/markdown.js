import DOMPurify from 'dompurify'
import { marked } from 'marked'

marked.setOptions({
  gfm: true,
  breaks: false,
})

/**
 * Render untrusted Markdown to sanitized HTML and collect heading anchors for
 * the article table of contents. IDs are deterministic (`section-1`, ...) so
 * the TOC and the rendered body always agree.
 */
export function renderMarkdown(markdown) {
  const source = String(markdown || '').trim()
  if (!source) return { html: '', headings: [] }

  let raw
  try {
    raw = marked.parse(source, { async: false, gfm: true, breaks: false })
  } catch {
    raw = `<p>${escapeHtml(source)}</p>`
  }

  const clean = DOMPurify.sanitize(raw, {
    USE_PROFILES: { html: true },
    ADD_ATTR: ['target', 'rel'],
  })

  const doc = new DOMParser().parseFromString(`<div id="__md_root">${clean}</div>`, 'text/html')
  const root = doc.getElementById('__md_root')

  const headings = []
  root.querySelectorAll('h2, h3').forEach((heading, index) => {
    const id = `section-${index + 1}`
    heading.setAttribute('id', id)
    headings.push({
      id,
      text: heading.textContent.trim(),
      depth: Number(heading.tagName.slice(1)),
    })
  })

  root.querySelectorAll('pre > code').forEach((code) => {
    const pre = code.parentElement
    if (!pre) return
    const languageClass = [...code.classList].find((name) => name.startsWith('language-'))
    const language = languageClass ? languageClass.slice('language-'.length) : ''
    pre.setAttribute('data-lang', (language || 'code').toUpperCase())
  })

  root.querySelectorAll('a').forEach((link) => {
    const href = link.getAttribute('href') || ''
    if (/^https?:\/\//i.test(href)) {
      link.setAttribute('target', '_blank')
      link.setAttribute('rel', 'noreferrer noopener')
    }
  })

  return { html: root.innerHTML, headings }
}

function escapeHtml(value) {
  return String(value)
    .replace(/&/g, '&amp;')
    .replace(/</g, '&lt;')
    .replace(/>/g, '&gt;')
    .replace(/"/g, '&quot;')
    .replace(/'/g, '&#39;')
}
