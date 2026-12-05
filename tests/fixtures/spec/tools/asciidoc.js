const fs = require('fs');
const load = require('module').createRequire(process.env.ASCIIDOCTOR + '/');
const Asciidoctor = load('@asciidoctor/core')();
const path = require('path');
const dir = process.argv[2];
const files = fs.readdirSync(dir).filter((f) => f.endsWith('.adoc')).sort().map((f) => path.join(dir, f));
const out = {};
const PROSE = new Set(['paragraph', 'list_item', 'dlist', 'admonition', 'quote', 'verse', 'sidebar', 'example', 'section', 'table_cell']);
for (const f of files) {
  let src;
  try { src = fs.readFileSync(f, 'utf8'); } catch { continue; }
  const lines = src.split('\n');
  const offs = []; let p = 0;
  for (const l of lines) { offs.push(Buffer.byteLength(src.slice(0, p))); p += l.length + 1; }
  const kind = new Array(lines.length).fill(null);
  let doc;
  try { doc = Asciidoctor.load(src, { sourcemap: true, safe: 'secure', parse_header_only: false, attributes: { 'skip-front-matter': '' } }); } catch { continue; }
  const walk = (b) => {
    const ctx = b.getContext();
    const ln = b.getLineNumber && b.getLineNumber();
    if (ln) {
      const i = ln - 1;
      if (ctx === 'paragraph' || ctx === 'admonition' && b.getContentModel() === 'simple') {
        const n = (b.getSourceLines() || []).length;
        for (let k = i; k < i + n && k < lines.length; k++) kind[k] = kind[k] || 'text';
      } else if (ctx === 'listing' || ctx === 'literal') {
        const n = (b.getSourceLines() || []).length;
        const d = /^(-{4,}|\.{4,}|`{3})/.test(lines[i]) ? 1 : 0;
        const v = b.getAttribute('language') ? 'code' : 'none';
        for (let k = i + d; k < i + d + n && k < lines.length; k++) kind[k] = v;
      } else if (ctx === 'section') {
        kind[i] = kind[i] || 'title';
      }
    }
    if (ctx === 'dlist') {
      for (const [terms, desc] of b.getItems()) {
        for (const t of terms) { const tl = t.getLineNumber && t.getLineNumber(); if (tl) kind[tl - 1] = kind[tl - 1] || 'text'; }
        if (desc) walk(desc);
      }
    } else if (ctx === 'ulist' || ctx === 'olist' || ctx === 'colist') {
      for (const it of b.getItems()) { const il = it.getLineNumber(); if (il) kind[il - 1] = kind[il - 1] || 'item'; walk(it); }
    } else if (ctx === 'table') {
    } else {
      for (const c of b.getBlocks() || []) walk(c);
    }
  };
  walk(doc);
  const head = lines.findIndex((l) => /^=[ \t]+\S/.test(l));
  if (doc.hasHeader() && head >= 0 && kind[head] === null) kind[head] = 'title';
  const spans = [];
  let inBlockComment = false;
  for (let i = 0; i < lines.length; i++) {
    const l = lines[i];
    const start = offs[i], end = start + Buffer.byteLength(l);
    if (/^\/{4,}\s*$/.test(l)) { spans.push({ start, end, kind: 'comment' }); inBlockComment = !inBlockComment; continue; }
    if (inBlockComment) { spans.push({ start, end, kind: 'comment' }); continue; }
    if (kind[i] === null && /^\/\/(?!\/)/.test(l)) { spans.push({ start, end, kind: 'comment' }); continue; }
    const m = /^:!?([\w][\w-]*)!?:/.exec(l);
    if (m && kind[i] === null) { const s = start + l.indexOf(m[1]); spans.push({ start: s, end: s + m[1].length, kind: 'name' }); continue; }
    let k = kind[i];
    if (!k) continue;
    if (k === 'code') continue;
    if (k === 'none') { spans.push({ start, end, kind: 'none' }); continue; }
    let body = l, lead = 0;
    if (k === 'title') { const t = /^(=+|#+)\s+/.exec(l); if (!t && !/^[-=~^+]{2,}\s*$/.test(lines[i + 1] || '')) continue; lead = t ? t[0].length : 0; }
    if (k === 'item') { const t = /^\s*(\*+|-|\.+|\d+\.|<\d+>)\s+(\[[ x*]\]\s+)?/.exec(l); if (!t) continue; lead = t[0].length; }
    body = l.slice(lead);
    const segStart = start + Buffer.byteLength(l.slice(0, lead));
    const holes = [];
    for (const re of [/`[^`]*`/g, /\{[\w-]+\}/g, /\b[a-z]+:{1,2}[^\s\[]*\[[^\]]*\]/g, /<<[^>]*>>/g, /https?:\/\/\S+/g, /\+\+?[^+]*\+\+?/g, /\[\[[^\]]*\]\]/g, /\bpass:[^\]]*\]/g]) {
      let mm; while ((mm = re.exec(body))) holes.push([mm.index, mm.index + mm[0].length, re.source.startsWith('\\{') ? 'name' : 'skip']);
    }
    holes.sort((a, b) => a[0] - b[0]);
    let cur = 0;
    const b2 = (s) => segStart + Buffer.byteLength(body.slice(0, s));
    for (const [hs, he, hk] of holes) {
      if (hs < cur) continue;
      if (hs > cur) spans.push({ start: b2(cur), end: b2(hs), kind: 'text' });
      spans.push({ start: b2(hs), end: b2(he), kind: hk });
      cur = he;
    }
    if (cur < body.length) spans.push({ start: b2(cur), end: b2(body.length), kind: 'text' });
  }
  out[f] = spans;
}
const lines = [`oracle = "asciidoctor.js ${Asciidoctor.getVersion()}"`];
for (const [f, spans] of Object.entries(out)) {
  lines.push('', '[[file]]', `path = "${path.basename(f)}"`, 'spans = [');
  for (const s of spans) lines.push(`    [${s.start}, ${s.end}, "${s.kind}"],`);
  lines.push(']');
}
fs.writeFileSync(process.argv[3], lines.join('\n') + '\n');
