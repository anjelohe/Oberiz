import { useRef, useState } from 'react'
import { version } from '../../package.json'
import { Icon } from '../components/Icon'
import { t, useTranslation } from '../lib/i18n'
import guide from '../help/guide.json'
import { helpCopy, helpLanguageIndex, normalizeHelpSearch } from '../help/content'
import './Help.css'

export function Help(){
  useTranslation()
  const language=helpLanguageIndex(), copy=helpCopy()
  const [query,setQuery]=useState('')
  const [selected,setSelected]=useState(guide.sections[0].id)
  const article=useRef<HTMLElement>(null)
  const terms=normalizeHelpSearch(query).split(/\s+/).filter(Boolean)
  const options=guide.options as Record<string,string[]>
  const labels=(id:string)=>(options[id]??[]).map(label=>t(label))
  const matches=guide.sections.filter(section=>{
    const text=normalizeHelpSearch(`${section.title[language]} ${section.body[language]} ${labels(section.id).join(' ')}`)
    return terms.every(term=>text.includes(term))
  })
  const current=matches.find(section=>section.id===selected)??matches[0]
  const position=matches.findIndex(section=>section.id===current?.id)
  function select(id:string){
    setSelected(id)
    // Let keyboard and screen-reader users reach the newly selected chapter.
    article.current?.focus({preventScroll:true})
    article.current?.scrollIntoView({block:'start',behavior:'auto'})
  }
  return <section className="help-page">
    <header className="page-heading help-heading"><div><h1><Icon name="help" size={32}/> {copy.title}</h1><p>{copy.intro}</p></div><div className="help-tools"><span>{copy.version} · {version}</span><button type="button" className="ghost-button" onClick={()=>window.print()}>{copy.print}</button></div></header>
    <div className="help-search card"><Icon name="search" size={20}/><label className="help-search-label"><span className="sr-only">{copy.search}</span><input type="search" value={query} onChange={event=>setQuery(event.target.value)} placeholder={copy.search}/></label>{query&&<button type="button" className="ghost-button" onClick={()=>setQuery('')}>{copy.clear}</button>}<span role="status" aria-live="polite">{matches.length} / {guide.sections.length} {copy.topics}</span></div>
    <p className="help-tip">{copy.tip}</p>
    <div className="help-layout">
      <nav className="help-index card" aria-label={copy.index}><h2>{copy.index}</h2>{matches.map(section=><button type="button" key={section.id} aria-current={current?.id===section.id?'page':undefined} onClick={()=>select(section.id)}>{section.title[language]}</button>)}</nav>
      <article ref={article} className="help-article card" tabIndex={-1} aria-label={copy.title}>
        {!current&&<p role="status">{copy.empty}</p>}
        {guide.sections.map(section=><section className="help-chapter" key={section.id} hidden={current?.id!==section.id}><h2>{section.title[language]}</h2><ul className="help-option-labels">{labels(section.id).map((label,index)=><li key={index}>{label}</li>)}</ul>{section.body[language].split('\n\n').map((paragraph,index)=><p key={index}>{paragraph}</p>)}</section>)}
        {current&&<footer className="help-pagination"><button type="button" className="ghost-button" disabled={position<=0} onClick={()=>select(matches[position-1].id)}>← {copy.previous}</button><span>{position+1} / {matches.length}</span><button type="button" className="ghost-button" disabled={position>=matches.length-1} onClick={()=>select(matches[position+1].id)}>{copy.next} →</button></footer>}
        <p className="help-offline">{copy.offline}</p>
      </article>
    </div>
  </section>
}
