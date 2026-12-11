const assert = require('node:assert/strict')
const fs = require('node:fs')
const path = require('node:path')
const postcss = require('postcss')
const root = path.join(__dirname, '..')
const css = postcss.parse(fs.readFileSync(path.join(root, 'src/light-theme.css'), 'utf8'))
const rules = []
css.walkRules(rule => {
  assert.ok(rule.selector.startsWith(':root[data-theme="light"]'), `Unscoped theme override: ${rule.selector}`)
  rules.push(rule)
})
for (const selector of ['.ix-modal','.ix-catalogue-modal','.ix-fields input','.quality-group','.profile-form-grid input','.language-rule input[type=number]','.login-card input','.global-search-results','.dl-row-actions button','.rs-row.rejected']) {
  assert.ok(rules.some(r => r.selector.includes(selector)), `Missing light override: ${selector}`)
}
const text = fs.readFileSync(path.join(root, 'src/main.tsx'), 'utf8')
assert.ok(text.indexOf("import './light-theme.css'") > text.indexOf("import './styles.css'"))
const declarations = rules.flatMap(r => r.nodes.filter(n => n.type === 'decl'))
assert.ok(declarations.some(d => d.prop === 'color-scheme' && d.value === 'light'))
// WCAG contrast check for the solid light surfaces and primary text colors.
function luminance(hex) {
  const c = hex.replace('#','').match(/../g).map(v => parseInt(v,16)/255).map(v => v<=.04045?v/12.92:((v+.055)/1.055)**2.4)
  return c[0]*.2126+c[1]*.7152+c[2]*.0722
}
for (const fg of ['#20332b','#52635b','#087b50','#075a78','#805c0a','#a52c3b']) {
  for (const bg of ['#ffffff','#f5f5f5']) {
    const ratio = (luminance(bg)+.05)/(luminance(fg)+.05)
    assert.ok(ratio>=4.5, `${fg} on ${bg}: ${ratio}`)
  }
}
console.log('Light theme: scoped surfaces, component coverage, native controls and text contrast OK')
