/** Deterministic sheet-material estimator for a rectangular, butt-jointed cabinet.
 * Dimensions are mm. This is a fabrication estimate, not structural engineering.
 */
const EPS=1e-7;
const positive=(n,label,max=100000)=>{if(typeof n!=='number'||!Number.isFinite(n)||n<=0||n>max)throw new Error(`${label} must be greater than zero and at most ${max}.`);return n;};
const integer=(n,label,min,max)=>{if(!Number.isInteger(n)||n<min||n>max)throw new Error(`${label} must be an integer from ${min} to ${max}.`);return n;};
const nonnegative=(n,label,max)=>{if(typeof n!=='number'||!Number.isFinite(n)||n<0||n>max)throw new Error(`${label} must be between 0 and ${max}.`);return n;};
const factor=unit=>({mm:1,cm:10,m:1000}[unit.toLowerCase()]);

/** Recognizes explicit labelled dimensions, or a W × H × D sequence with units.
 * A bare photograph or unlabeled numbers never produces invented measurements.
 */
export function parseDimensionText(text){
 if(typeof text!=='string'||text.length>200000)throw new Error('Dimension text must be under 200,000 characters.');
 const normalized=text.replace(/\bmillimet(?:er|re)s?\b/gi,'mm').replace(/\bcentimet(?:er|re)s?\b/gi,'cm').replace(/\bmet(?:er|re)s?\b/gi,'m');
 const values={},matches=[];
 const labelled=/\b(width|height|depth|w|h|d)\s*[:=]?\s*(\d+(?:\.\d+)?)\s*(mm|cm|m)\b/gi;
 for(const match of normalized.matchAll(labelled)){
  const key=({w:'width',h:'height',d:'depth'})[match[1].toLowerCase()]||match[1].toLowerCase();
  const value=Number(match[2])*factor(match[3]);positive(value,key);
  if(values[key]!==undefined&&Math.abs(values[key]-value)>EPS)throw new Error(`Conflicting ${key} dimensions in the text. Confirm the intended measurement.`);
  values[key]=value;matches.push({field:key,value,text:match[0]});
 }
 if(!Object.keys(values).length){
  const suffix=/(\d+(?:\.\d+)?)\s*([WDH])\s*[x×]\s*(\d+(?:\.\d+)?)\s*([WDH])\s*[x×]\s*(\d+(?:\.\d+)?)\s*([WDH])\s*(mm|cm|m)\b/i.exec(normalized);
  if(suffix){
   const keys=[suffix[2],suffix[4],suffix[6]].map(x=>({w:'width',h:'height',d:'depth'})[x.toLowerCase()]);
   if(new Set(keys).size!==3)throw new Error('Dimensions must identify width, height and depth separately.');
   keys.forEach((key,i)=>{const value=Number(suffix[1+i*2])*factor(suffix[7]);positive(value,key);values[key]=value;matches.push({field:key,value,text:suffix[0]});});
  }
 }
 if(!Object.keys(values).length){
  const triple=/(?:(?:width\s*[x×]\s*height\s*[x×]\s*depth|w\s*[x×]\s*h\s*[x×]\s*d)\s*[:=]?\s*)(\d+(?:\.\d+)?)\s*(mm|cm|m)?\s*[x×]\s*(\d+(?:\.\d+)?)\s*(mm|cm|m)?\s*[x×]\s*(\d+(?:\.\d+)?)\s*(mm|cm|m)\b/i.exec(normalized);
  if(triple){for(const [key,num,unit] of [['width',triple[1],triple[2]||triple[6]],['height',triple[3],triple[4]||triple[6]],['depth',triple[5],triple[6]]]){const value=Number(num)*factor(unit);positive(value,key);values[key]=value;matches.push({field:key,value,text:triple[0]});}}
 }
 return {values,matches};
}

/** One board family per line: 5 x 2440 x 1220 x 18 mm @ 45 [grain=none]. */
export function parseStockText(text){
 if(typeof text!=='string'||text.length>20000)throw new Error('Material text must be under 20,000 characters.');
 const lines=text.split(/\r?\n/).map(x=>x.trim()).filter(Boolean);
 if(!lines.length)throw new Error('Enter at least one material line.');
 if(lines.length>50)throw new Error('Use at most 50 material types.');
 return lines.map((line,index)=>{
  const pattern=/^(?:(?<name>[A-Za-z][A-Za-z0-9 _-]{0,39})\s*:\s*)?(?<quantity>\d+)\s*(?:x|×|by)\s*(?<length>\d+(?:\.\d+)?)\s*(?<lu>mm|cm|m)?\s*(?:x|×|by)\s*(?<width>\d+(?:\.\d+)?)\s*(?<wu>mm|cm|m)?\s*(?:x|×|by)\s*(?<thickness>\d+(?:\.\d+)?)\s*(?<tu>mm|cm|m)\s*(?:@\s*[$£€]?\s*(?<cost>\d+(?:\.\d+)?))?\s*(?:[,;|]?\s*grain\s*=\s*(?<grain>length|none))?$/i;
  const m=pattern.exec(line);
  if(!m)throw new Error(`Material line ${index+1}: use quantity x length x width x thickness mm @ price, optionally grain=none.`);
  const g=m.groups, unit=g.tu;
  const stock={id:g.name?.trim()||`stock-${index+1}`,quantity:Number(g.quantity),length:Number(g.length)*factor(g.lu||unit),width:Number(g.width)*factor(g.wu||unit),thickness:Number(g.thickness)*factor(unit),cost:Number(g.cost||0),grain:(g.grain||'length').toLowerCase()};
  validateStock(stock,index);return stock;
 });
}
function validateStock(s,index){
 if(!s||typeof s!=='object')throw new Error(`Material ${index+1} is invalid.`);
 if(typeof s.id!=='string'||!s.id.trim()||s.id.length>80)throw new Error(`Material ${index+1} needs an ID of 1–80 characters.`);
 for(const key of ['length','width','thickness'])positive(s[key],`${s.id} ${key}`);
 integer(s.quantity,`${s.id} quantity`,1,500);nonnegative(s.cost,`${s.id} cost`,1000000);
 if(!['length','none'].includes(s.grain))throw new Error(`${s.id} grain must be length or none.`);
}
export function planCabinet(input){
 if(!input||typeof input!=='object')throw new Error('Enter a cabinet configuration.');
 const c=structuredClone(input);
 for(const key of ['width','height','depth','thickness','backThickness'])positive(c[key],key);
 integer(c.shelves,'Shelf count',0,30);integer(c.doors,'Door count',0,2);nonnegative(c.kerf,'Saw kerf',20);
 if(c.width<=2*c.thickness||c.height<=2*c.thickness||c.depth<=c.backThickness)throw new Error('Cabinet dimensions must leave a positive interior after panel thickness.');
 if(c.shelves*c.thickness>=c.height-2*c.thickness)throw new Error('The shelves occupy the entire interior height; reduce their number or thickness.');
 if(c.doors&& (c.height<=4||c.width<=4+(c.doors-1)*2))throw new Error('Cabinet is too small for 2 mm door gaps.');
 if(!Array.isArray(c.stock)||!c.stock.length||c.stock.length>50)throw new Error('Provide 1–50 material types.');
 c.stock.forEach(validateStock);
 if(new Set(c.stock.map(s=>s.id)).size!==c.stock.length)throw new Error('Material IDs must be unique.');
 if(c.stock.reduce((n,s)=>n+s.quantity,0)>500)throw new Error('Use at most 500 stock boards in one estimate.');
 c.currency=c.currency||'CAD';if(typeof c.currency!=='string'||!/^[A-Z]{3}$/.test(c.currency))throw new Error('Currency must be a three-letter code such as CAD.');
 const parts=[], carcassDepth=c.depth-c.backThickness, insideWidth=c.width-2*c.thickness;
 const add=(id,label,length,width,thickness,role,grain='length')=>parts.push({id,label,length,width,thickness,role,grain,area:length*width});
 add('left','Left side',c.height,carcassDepth,c.thickness,'side');
 add('right','Right side',c.height,carcassDepth,c.thickness,'side');
 add('top','Top',insideWidth,carcassDepth,c.thickness,'horizontal');
 add('bottom','Bottom',insideWidth,carcassDepth,c.thickness,'horizontal');
 for(let i=1;i<=c.shelves;i++)add(`shelf-${i}`,`Shelf ${i}`,insideWidth,carcassDepth,c.thickness,'shelf');
 add('back','Back panel',c.height,c.width,c.backThickness,'back');
 for(let i=1;i<=c.doors;i++)add(`door-${i}`,`Door ${i}`,c.height-4,(c.width-4-(c.doors-1)*2)/c.doors,c.thickness,'door');
 const boards=c.stock.flatMap(s=>Array.from({length:s.quantity},(_,i)=>({...s,id:`${s.id}-${i+1}`,stockId:s.id,opened:false,placements:[],offcuts:[{x:0,y:0,length:s.length,width:s.width}],kerfArea:0})));
 const shortages=[],placements=[];
 for(const part of [...parts].sort((a,b)=>b.area-a.area||a.id.localeCompare(b.id))){
  const choices=[];
  for(let bi=0;bi<boards.length;bi++){
   const b=boards[bi];if(Math.abs(part.thickness-b.thickness)>EPS)continue;
   const orientations=[{length:part.length,width:part.width,rotated:false}];
   if((b.grain==='none'||part.grain==='none')&&part.length!==part.width)orientations.push({length:part.width,width:part.length,rotated:true});
   for(let fi=0;fi<b.offcuts.length;fi++)for(const o of orientations){const f=b.offcuts[fi];if(o.length<=f.length+EPS&&o.width<=f.width+EPS)choices.push({bi,fi,...o,score:[b.opened?0:1,b.opened?0:b.cost,f.length*f.width-part.area,Math.min(f.length-o.length,f.width-o.width),bi,fi,o.rotated?1:0]});}
  }
  choices.sort((a,b)=>{for(let i=0;i<a.score.length;i++){const d=a.score[i]-b.score[i];if(d)return d;}return 0;});
  if(!choices.length){shortages.push({...part,reason:boards.some(b=>Math.abs(b.thickness-part.thickness)<=EPS)?'No remaining grain-compatible rectangle fits this panel.':'No stock with the required thickness.'});continue;}
  const choice=choices[0],b=boards[choice.bi],f=b.offcuts.splice(choice.fi,1)[0],L=choice.length,W=choice.width;
  const kx=Math.min(c.kerf,Math.max(0,f.length-L)),ky=Math.min(c.kerf,Math.max(0,f.width-W));
  const right=f.length-L-kx,bottom=f.width-W-ky;
  if(right>EPS)b.offcuts.push({x:f.x+L+kx,y:f.y,length:right,width:f.width});
  if(bottom>EPS)b.offcuts.push({x:f.x,y:f.y+W+ky,length:L,width:bottom});
  b.kerfArea+=kx*f.width+ky*L;b.opened=true;
  const placement={partId:part.id,label:part.label,sheetId:b.id,stockId:b.stockId,x:f.x,y:f.y,length:L,width:W,thickness:part.thickness,rotated:choice.rotated,grain:part.grain};
  b.placements.push(placement);placements.push(placement);
 }
 const sheets=boards.filter(b=>b.opened).map(({opened,quantity,...b})=>b);
 const sum=(items,fn)=>items.reduce((a,x)=>a+fn(x),0);
 const stockArea=sum(sheets,b=>b.length*b.width),placedArea=sum(placements,p=>p.length*p.width),offcutArea=sum(sheets,b=>sum(b.offcuts,f=>f.length*f.width)),kerfArea=sum(sheets,b=>b.kerfArea);
 const materialCost=sum(sheets,b=>b.cost),inventoryCost=sum(boards,b=>b.cost);
 const warnings=['Rectangular butt joints; rear panel overlays the carcass. Depth includes the rear panel, but excludes overlaid doors.','Grain follows the length dimension of each panel; side, back and door grain is vertical.','A deterministic guillotine heuristic is used; this is a feasible estimate, not proof of minimum waste.','Costs cover allocated whole boards only. Hardware, labour, tax, finishing, edge banding and defects are excluded.'];
 if(shortages.length)warnings.unshift(`${shortages.length} panel(s) cannot be cut from the available stock. This is an incomplete estimate.`);
 if(c.stock.some(s=>s.cost===0))warnings.push('One or more material prices are zero; confirm prices before using the cost estimate.');
 return {config:c,parts,placements,sheets,shortages,offcuts:sheets.flatMap(b=>b.offcuts.map(f=>({...f,sheetId:b.id,stockId:b.stockId,thickness:b.thickness,grain:b.grain}))),summary:{requiredArea:sum(parts,p=>p.area),placedArea,stockArea,offcutArea,kerfArea,utilization:stockArea?placedArea/stockArea:0,materialCost,inventoryCost,unusedInventoryCost:inventoryCost-materialCost,boardsUsed:sheets.length,boardsAvailable:boards.length,unplacedArea:sum(shortages,p=>p.area)},warnings};
}
