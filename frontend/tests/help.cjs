const assert=require('node:assert/strict')
const fs=require('node:fs')
const path=require('node:path')
const guide=require('../src/help/guide.json')
const vm=require('node:vm')
const ts=require('typescript')
const React=require('react')
const {renderToStaticMarkup}=require('react-dom/server')
function load(file,resolve){
  const exports={}
  const code=ts.transpileModule(fs.readFileSync(path.join(__dirname,'../src',file),'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,jsx:ts.JsxEmit.ReactJSX,target:ts.ScriptTarget.ES2022,esModuleInterop:true}}).outputText
  vm.runInNewContext(code,{exports,require:resolve})
  return exports
}
const {spanish}=load('lib/spanish.ts',require)
const {european}=load('lib/european.ts',name=>name==='./spanish'?{spanish}:require(name))
let language='en'
const catalogues={en:{},es:spanish,...european}
const i18n={portalLocale:()=>language+'-XX',t:text=>catalogues[language][text]??text,useTranslation:()=>i18n.t}
const content=load('help/content.ts',name=>name==='../lib/i18n'?i18n:require(name))
const {Help}=load('pages/Help.tsx',name=>{
  if(name.endsWith('.css'))return {}
  if(name==='../../package.json')return require('../package.json')
  if(name==='../components/Icon')return {Icon:()=>null}
  if(name==='../lib/i18n')return i18n
  if(name==='../help/content')return content
  if(name==='../help/guide.json')return guide
  return require(name)
})
assert.deepEqual(guide.languages,['en','es','fr','de','it','pt'])
const ids=new Set()
for(const section of guide.sections){
  assert.match(section.id,/^[a-z][a-z-]+$/)
  assert.ok(!ids.has(section.id),'Duplicate chapter '+section.id)
  ids.add(section.id)
  assert.equal(section.title.length,6)
  assert.equal(section.body.length,6)
  for(let i=0;i<6;i++){
    assert.ok(section.title[i].trim()&&section.body[i].length>100,`Incomplete ${guide.languages[i]} chapter: ${section.id}`)
    assert.ok(!/<script|<iframe|onerror=/i.test(section.body[i]))
    const tokens=section.body[0].match(/\{[A-Za-z][^}]*\}|\[(?:tracker|profile|media_type|resolution|source|codec|language|year)\]/g)||[]
    for(const token of tokens)assert.ok(section.body[i].includes(token),`Changed configuration token ${token} in ${section.id}/${guide.languages[i]}`)
  }
}
for(const id of ['start','monitor','scoring','routing','automation','rss','inventory','scanning','stale','reports','cache','download-actions','naming','seeding','recovery','api','backup','password','troubleshooting'])assert.ok(ids.has(id))
assert.equal(content.normalizeHelpSearch('  AUTOMATIZACIÓN  '),'automatizacion')
for(const [i,code] of guide.languages.entries()){
  language=code
  assert.equal(content.helpLanguageIndex(),i)
  const html=renderToStaticMarkup(React.createElement(Help))
  for(const section of guide.sections){
    for(const paragraph of section.body[i].split('\n\n'))assert.ok(html.includes(renderToStaticMarkup(React.createElement('p',null,paragraph))),`Rendered wrong ${code} content: ${section.id}`)
    for(const label of guide.options[section.id]){
      if(code!=='en'&&label!=='TMDB ID')assert.ok(catalogues[code][label],`Untranslated ${code} option: ${label}`)
    }
  }
  assert.ok(html.includes('34 / 34'))
}
const page=fs.readFileSync(path.join(__dirname,'../src/pages/Help.tsx'),'utf8')
assert.ok(!/\bfetch\(|dangerouslySetInnerHTML|https?:\/\//.test(page),'Help must not make requests or render raw HTML')
assert.ok(page.includes('normalizeHelpSearch'))
assert.ok(page.includes("terms.every"))
assert.ok(page.includes('aria-current'))
assert.ok(page.includes('helpLanguageIndex'))
const layout=fs.readFileSync(path.join(__dirname,'../src/components/Layout.tsx'),'utf8')
assert.ok(layout.includes("navigate('help')"))
console.log(`Help: ${ids.size} chapters, six complete languages, preserved tokens, local rendering and header access OK`)
