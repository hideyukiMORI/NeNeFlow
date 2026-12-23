use super::escape;
use crate::canvas_text::CanvasText;
use alloc::{format, string::String};

pub(super) fn head(t: &CanvasText) -> String {
    format!(
        r##"<!doctype html>
<html lang="{}"><head><meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; base-uri 'none'; form-action 'none'">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{} ｜ NeNe Flow</title>
"##,
        escape(t.tag),
        escape(t.printing.preview)
    )
}

pub(super) const STYLE: &str = r##"
<style>
*{box-sizing:border-box}
body{margin:0;background:var(--paper);color:var(--ink);font:14px "Yu Gothic UI",Meiryo,sans-serif}
header,aside{background:var(--panel);position:fixed;z-index:1}
header{inset:0 0 auto;height:44px;border-bottom:1px solid var(--rule);display:flex;align-items:center;gap:16px;padding:0 16px}
header b{font-size:15px;color:var(--accent)}
header span{color:var(--muted);overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
aside{inset:44px auto 0 0;width:244px;padding:12px 16px;overflow:auto;border-right:1px solid var(--rule)}
label{display:block;margin:0 0 14px;color:var(--muted);font-size:13px}
select,button{display:block;width:100%;margin-top:5px;padding:6px 8px;border:1px solid var(--rule);border-radius:2px;color:var(--ink);background:var(--paper);font-family:inherit;font-size:14px}
select:focus-visible,button:focus-visible{outline:2px solid var(--accent)}
button{cursor:pointer;border-color:var(--accent);color:var(--accent);font-weight:600;min-height:36px}
button:hover{color:var(--paper);background:var(--accent)}
button:disabled{opacity:.6;cursor:default}
output{display:block;padding:12px 0;border-top:1px solid var(--rule);font-variant-numeric:tabular-nums}
aside p{font-size:12px;color:var(--muted);line-height:1.8}
main{margin:44px 0 0 244px;padding:26px;display:grid;gap:24px;justify-items:center}
article{color:#102843;background:white;position:relative;width:100%;max-width:var(--pw);aspect-ratio:var(--ratio);overflow:hidden}
article>svg{display:block;width:100%;height:100%}
#source{position:absolute;left:0;top:0;overflow:hidden}
svg{font-family:"Yu Gothic UI",Meiryo,sans-serif}
.lane,.parent-lane{stroke:#8194a9;stroke-width:1.2;fill:none}
.node{fill:white;stroke:#203e5a;stroke-width:2}
polyline{stroke:#25415b;stroke-width:1.9;stroke-linejoin:round;fill:none}
text{stroke:none;fill:#122e48}
defs > g text,.map text{text-anchor:middle;dominant-baseline:central;font-weight:600;font-size:15px}
.route text{paint-order:stroke;stroke:white;stroke-width:6;stroke-linejoin:round;fill:#00615d;font-size:14px}
@media(max-width:760px){header,aside{position:static;width:auto}main{margin:0;padding:10px}aside{display:grid;grid-template-columns:1fr 1fr;gap:8px}aside p{grid-column:span 2}label{margin:0}}
@media print{
html,body{background:white;margin:0;padding:0}
header,aside,noscript{display:none}
main{display:block;margin:0;padding:0}
article{width:var(--pw);height:var(--ph);break-inside:avoid;break-after:page;print-color-adjust:exact}
article:last-child{break-after:auto}
}
</style><style id="paper-rule"></style>"##;

pub(super) fn controls(text: &CanvasText) -> String {
    let t = &text.printing;
    format!(
        r##"</head><body>
<aside aria-label="{settings}" data-each="{each}" data-before="{before}"
 data-limit="{limit}" data-notes-limit="{notes_limit}" data-workflow="{workflow}"
 data-section="{section}" data-row="{row}" data-column="{column}" data-appendix="{appendix}" data-pages="{pages}">
<label>{paper}<select id="paper"><option>A4</option><option>A3</option></select></label>
<label>{orientation}<select id="orientation"><option>{landscape}</option><option>{portrait}</option></select></label>
<label>{scale}<select id="scale"><option value="0">{fit}</option><option value=".5">50%</option><option value=".75">75%</option><option value="1">100%</option><option value="1.25">125%</option><option value="1.5">150%</option><option value="2">200%</option></select></label>
<label>{breaks}<select id="breaks"><option value="auto">{automatic}</option></select></label>
<output aria-live="polite">{preparing}</output>
<button id="print" disabled>{action}</button>
<p>{instructions}</p>
<p>{snapshot}</p>
<noscript>{no_script}</noscript></aside>
<header><b>NeNe Flow</b>{preview}<span id="title">"##,
        settings = escape(t.settings),
        each = escape(t.each),
        before = escape(t.before),
        limit = escape(t.too_many),
        notes_limit = escape(t.notes_limit),
        workflow = escape(t.workflow),
        section = escape(t.section),
        row = escape(t.row),
        column = escape(t.column),
        appendix = escape(t.appendix),
        pages = escape(t.pages),
        paper = escape(t.paper),
        orientation = escape(t.orientation),
        landscape = escape(t.landscape),
        portrait = escape(t.portrait),
        scale = escape(t.scale),
        fit = escape(t.fit),
        breaks = escape(t.breaks),
        automatic = escape(t.automatic),
        preparing = escape(t.preparing),
        action = escape(t.action),
        instructions = escape(t.instructions),
        snapshot = escape(t.snapshot),
        no_script = escape(t.no_script),
        preview = escape(t.preview)
    )
}

pub(super) const SCRIPT: &str = r##"
<script>
'use strict'
const $ = id => document.getElementById(id)
const main = document.querySelector('main')
const summary = document.querySelector('output')
const words = document.querySelector('aside').dataset
const diagrams = [...document.querySelectorAll('#source defs > g')]
const NS = 'http://www.w3.org/2000/svg'
const documentName = $('title').textContent.replace(/\.(bpmn|xml)$/i,'')
function prepare(drawing){
const title = drawing.dataset.process ? documentName+'   /   '+drawing.dataset.process : documentName
const notes = []
const lanes = [...drawing.querySelectorAll('.lane')]
const cuts = lanes.slice(1).map(lane=>Number(lane.firstChild.getAttribute('y')))
function svg(parent,tag,attrs,text) {
    const el = document.createElementNS(NS,tag)
    for(const [k,v] of Object.entries(attrs)) el.setAttribute(k,v)
    if(text!==undefined) el.textContent=text
    parent.append(el)
    return el
}
function lines(text,limit) {
    const rows=[]
    let row='',size=0
    for(const ch of text.replace(/\r\n?/g,'\n')){
        const width = ch.codePointAt(0)<128 ? 0.68 : 1
        if(ch==='\n' || size+width>limit){
            rows.push(row)
            row=''
            size=0
        }
        if(ch!=='\n'){row+=ch;size+=width}
    }
    rows.push(row)
    return rows
}
function wrap(t){
    const x=t.getAttribute('x'),y=Number(t.getAttribute('y'))
    const w=Number(t.dataset.w),h=Number(t.dataset.h)
    const name=t.textContent
    const cols=Math.max(1,Math.floor((w-10)/16))
    const max=Math.min(10,Math.max(1,Math.floor((h-5)/19)))
    let rows=lines(name,cols)
    if(rows.length>max){
        const index=notes.push(name)
        rows=rows.slice(0,max)
        rows[max-1]=Array.from(rows[max-1]).slice(0,Math.max(0,cols-6)).join('')+'… ['+index+']'
    }
    t.replaceChildren()
    rows.forEach((row,i)=>svg(t,'tspan',{x,y:y+(i-(rows.length-1)/2)*19},row))
}

    if(cuts.length && $('breaks').options.length===1){
        $('breaks').add(new Option(words.each,'each'))
        if(diagrams.length===1)lanes.slice(1).forEach((lane,i)=>{
            const name=lane.querySelector('text').textContent
            $('breaks').add(new Option(words.before+' '+(i+2)+'  '+Array.from(name).slice(0,32).join(''),String(i)))
        })
    }
    drawing.querySelectorAll('text').forEach(wrap)
    drawing.querySelectorAll('desc').forEach(el=>notes.push(el.textContent))
    return render
function split(start,end,capacity,axis){
    const avoid=[]
    if(end-start>capacity){
        drawing.querySelectorAll('.node,.lane text,.route').forEach(el=>{
            const b=el.getBBox()
            const from=axis==='x'?b.x:b.y
            avoid.push([from-4,from+(axis==='x'?b.width:b.height)+4])
        })
    }
    avoid.sort((a,b)=>b[0]-a[0])
    const parts=[]
    while(start<end && parts.length<121){
        const limit=start+capacity
        let next=limit>=end-1e-6?end:limit
        if(next!==end){
            for(const [a,b] of avoid){
                if(a<next && b>next && a>start+capacity*.35)next=a
            }
        }
        parts.push([start,next-start])
        start=next
    }
    return parts
}
function tilesFor(box,edges,scale,w,h){
    const cols=split(box.x-14,box.x+box.width+14,w/scale,'x')
    const tiles=[]
    for(let i=0;i<edges.length-1;i++){
        const rows=split(edges[i],edges[i+1],h/scale,'y')
        if(tiles.length+rows.length*cols.length>120)return null
        rows.forEach(([y,dy],row)=>cols.forEach(([x,dx],col)=>{
            tiles.push({x,y,dx,dy,col,row,i})
        }))
    }
    return tiles
}
function addMap(page,t,scale,w,h){
    const width=t.dx*scale,height=t.dy*scale
    const view=svg(page,'svg',{x:48+(w-width)/2,y:86+(h-height)/2,width,height,
        viewBox:[t.x,t.y,t.dx,t.dy].join(' '),overflow:'hidden'})
    svg(view,'use',{href:'#'+drawing.id,class:'map'})
}
function addNotes(page,rows,top){
    rows.forEach((line,i)=>svg(page,'text',{x:50,y:top+19+i*24,'font-size':15},line))
}
function render(W,H){
    const w=W-96,h=H-164
    const box=drawing.getBBox()
    const mode=$('breaks').value
    const boundaries=mode==='auto'?[]:mode==='each'?cuts:[cuts[Number(mode)]]
    const edges=[box.y-14,...boundaries,box.y+box.height+14]
    const width=box.width+28
    const height=Math.max(...edges.slice(1).map((end,i)=>end-edges[i]))
    const scale=Number($('scale').value)||Math.min(w/width,h/height,1.5)
    const tiles=tilesFor(box,edges,scale,w,h)
    if(!tiles || !tiles.length){
        summary.textContent=words.limit
        return
    }
    const extra=appendix(w,h)
    const room=h-tiles.at(-1).dy*scale
    const inline=extra.length===1 && extra[0].length*24+26<=room?extra.pop():[]
    const count=tiles.length+extra.length
    if(count+main.childElementCount>120){summary.textContent=words.notesLimit;return}
    tiles.forEach((t,k)=>{
        const info=tiles.length===1?words.workflow:(boundaries.length?words.section+' '+(t.i+1)+'    ':'')+words.row+' '+(t.row+1)+'    '+words.column+' '+(t.col+1)
        const page=frame(W,H,info,k+1,count)
        const space=k===tiles.length-1 && inline.length?inline.length*24+26:0
        addMap(page,t,scale,w,h-space)
        if(space){
            const top=86+h-space+12
            svg(page,'path',{d:'M48 '+top+'H'+(W-48),stroke:'#cbdae5'})
            addNotes(page,inline,top+6)
        }
    })
    extra.forEach((rows,k)=>{
        const page=frame(W,H,words.appendix,tiles.length+k+1,count)
        addNotes(page,rows,86)
    })
    return scale
}
function appendix(w,h){
    const pages=[]
    const max=Math.floor(h/24)
    notes.forEach((name,index)=>{
        const rows=lines(name,Math.floor(w/17)-9)
        rows.forEach((row,i)=>{
            if(!pages.length || pages.at(-1).length>=max)pages.push([])
            pages.at(-1).push((!i||!pages.at(-1).length?'['+(index+1)+']　':'　　')+row)
        })
        if(index<notes.length-1 && pages.at(-1).length<max)pages.at(-1).push('')
    })
    return pages
}
function frame(w,h,info,number,total){
    const sheet=document.createElement('article')
    main.append(sheet)
    const page=svg(sheet,'svg',{viewBox:'0 0 '+w+' '+h,role:'img','aria-label':title+' '+number+' / '+total})
    svg(page,'rect',{x:48,y:40,width:4,height:21,fill:'#0066aa'})
    const heading=svg(page,'text',{x:63,y:57,'font-size':19,'font-weight':700},title)
    if(heading.getComputedTextLength()>w-330){
        heading.setAttribute('textLength',w-330)
        heading.setAttribute('lengthAdjust','spacingAndGlyphs')
    }
    svg(page,'text',{x:w-48,y:56,'font-size':13,'text-anchor':'end'},info)
    svg(page,'path',{d:'M48 72H'+(w-48)+' M48 '+(h-64)+'H'+(w-48),stroke:'#9eb3c4'})
    svg(page,'text',{x:48,y:h-39,'font-size':13,'font-weight':600},'NeNe Flow   /   '+words.workflow)
    svg(page,'text',{x:w-48,y:h-39,'font-size':14,'text-anchor':'end'},number+'  /  '+total)
    return page
}
}
const views=diagrams.map(prepare)
function layout(){
    const portrait=$('orientation').selectedIndex===1
    const paper=$('paper').value
    let [mm,mmH]=paper==='A4'?[297,210]:[420,297]
    if(portrait) [mm,mmH]=[mmH,mm]
    $('paper-rule').textContent='@page{size:'+mm+'mm '+mmH+'mm;margin:0} :root{--pw:'+(mm-.5)+'mm;--ph:'+(mmH-.5)+'mm;--ratio:'+mm+'/'+mmH+'}'
    const unit=96/25.4
    const W=(mm-.5)*unit,H=(mmH-.5)*unit
    main.replaceChildren()
    $('print').disabled=true
    const scales=new Set()
    for(const view of views){
        const scale=view(W,H)
        if(!scale){main.replaceChildren();return}
        scales.add(Math.round(scale*1000)/10)
    }
    const mode=scales.size===1?[...scales][0]+'%':$('scale').selectedOptions[0].textContent
    summary.textContent=paper+'  '+$('orientation').value+'   /   '+mode+'   /   '+words.pages+' '+main.childElementCount
    $('print').disabled=false
}
$('print').onclick=()=>window.print()
document.querySelectorAll('select').forEach(s=>s.onchange=layout)
layout()
</script></body></html>"##;
