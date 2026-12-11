import { readFileSync, writeFileSync } from 'node:fs'
import { fileURLToPath } from 'node:url'

// The app and GitHub documentation use the same reviewed content.
const guide=JSON.parse(readFileSync(new URL('../src/help/guide.json',import.meta.url),'utf8'))
const {version}=JSON.parse(readFileSync(new URL('../package.json',import.meta.url),'utf8'))
const chapters=guide.sections.map(section=>{
  const options=guide.options[section.id]??[]
  return `<a id="${section.id}"></a>\n\n## ${section.title[0]}\n\n${options.length?`**Controls:** ${options.join(' · ')}\n\n`:''}${section.body[0]}`
}).join('\n\n')
const output=`# Oberiz user guide\n\nBundled with Oberiz ${version}. Open **Help & user guide** (question-mark icon in the header) for offline help in your selected interface language. The guide itself makes no external requests. External services still need connectivity.\n\nThis file is generated from [the shared guide source](../frontend/src/help/guide.json). Edit that source and run \`npm run docs:help\` in \`frontend\`. Defaults below describe new drafts or unsaved-setting fallbacks; existing installations can differ.\n\n## Contents\n\n${guide.sections.map(section=>`- [${section.title[0]}](#${section.id})`).join('\n')}\n\n${chapters}\n`
const destination=new URL('../../docs/User_Guide.md',import.meta.url)
if(process.argv.includes('--check')){
  if(readFileSync(destination,'utf8').replace(/\r\n/g,'\n')!==output)throw new Error('User guide is out of date. Run npm run docs:help.')
}else{
  writeFileSync(destination,output)
  console.log(`Updated ${fileURLToPath(destination)}`)
}
