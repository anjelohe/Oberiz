// Isolated visual fixture: actual Help component, no API or user library.
import React from 'react'
import { createRoot } from 'react-dom/client'
import { Help } from '../../src/pages/Help'
import { setPortalLanguage, portalLanguages } from '../../src/lib/i18n'
import '../../src/styles.css'
import '../../src/light-theme.css'

setPortalLanguage('es')
createRoot(document.getElementById('root')!).render(<><div style={{display:'flex',gap:12,padding:20,flexWrap:'wrap'}}>{portalLanguages.map(language=><button type="button" key={language} onClick={()=>setPortalLanguage(language)}>{language}</button>)}{(['light','middle','dark'] as const).map(theme=><button type="button" key={theme} onClick={()=>{document.documentElement.dataset.theme=theme}}>{theme}</button>)}</div><div style={{padding:20}}><Help/></div></>)
