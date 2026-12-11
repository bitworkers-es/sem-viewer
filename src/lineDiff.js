// Diff de líneas (LCS) con 3 líneas de contexto alrededor de cada cambio.
export function lineDiff(before = '', after = '') {
  const a = before ? before.split('\n') : []
  const b = after ? after.split('\n') : []
  let all = []
  if (a.length * b.length > 4e6) {
    all = [...a.map(text => ({ sign: '-', text })), ...b.map(text => ({ sign: '+', text }))]
  } else {
    const t = Array.from({ length: a.length + 1 }, () => new Uint32Array(b.length + 1))
    for (let i = a.length - 1; i >= 0; i--)
      for (let j = b.length - 1; j >= 0; j--)
        t[i][j] = a[i] === b[j] ? t[i + 1][j + 1] + 1 : Math.max(t[i + 1][j], t[i][j + 1])
    let i = 0, j = 0
    while (i < a.length || j < b.length) {
      if (i < a.length && j < b.length && a[i] === b[j]) { all.push({ sign: ' ', text: a[i] }); i++; j++ }
      else if (j >= b.length || (i < a.length && t[i + 1][j] >= t[i][j + 1])) all.push({ sign: '-', text: a[i++] })
      else all.push({ sign: '+', text: b[j++] })
    }
  }
  const out = []
  let gap = false
  all.forEach((line, i) => {
    if (!all.slice(Math.max(0, i - 3), i + 4).some(l => l.sign !== ' ')) { gap = true; return }
    if (gap) out.push({ sign: '⋯', text: '' })
    gap = false
    out.push(line)
  })
  return out
}
