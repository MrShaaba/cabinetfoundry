import test from 'node:test';
import assert from 'node:assert/strict';
import {planCabinet,parseDimensionText,parseStockText} from './engine.mjs';
const base=()=>({width:800,height:1200,depth:400,thickness:18,backThickness:6,shelves:2,doors:2,kerf:3,currency:'CAD',stock:[{id:'ply',length:2440,width:1220,thickness:18,quantity:3,cost:65,grain:'length'},{id:'back',length:2440,width:1220,thickness:6,quantity:1,cost:30,grain:'none'}]});
const near=(a,b)=>assert.ok(Math.abs(a-b)<1e-5,`${a} ≠ ${b}`);
// Independent geometry oracle examines every placement/offcut pair and derives
// material conservation from output rectangles, never using planner predicates.
function verify(p){
 const ids=new Set();
 for(const s of p.sheets){
  const inventory=p.config.stock.find(x=>x.id===s.stockId);assert.ok(inventory);
  const rects=[...s.placements,...s.offcuts];
  for(const r of rects){assert.ok(r.x>=-1e-7&&r.y>=-1e-7&&r.length>0&&r.width>0);assert.ok(r.x+r.length<=s.length+1e-7&&r.y+r.width<=s.width+1e-7);}
  for(let i=0;i<rects.length;i++)for(let j=i+1;j<rects.length;j++){
   const a=rects[i],b=rects[j];const overlapX=Math.min(a.x+a.length,b.x+b.length)-Math.max(a.x,b.x),overlapY=Math.min(a.y+a.width,b.y+b.width)-Math.max(a.y,b.y);
   assert.ok(overlapX<=1e-7||overlapY<=1e-7,'rectangles overlap');
  }
  for(const r of s.placements){assert.ok(!ids.has(r.partId));ids.add(r.partId);const part=p.parts.find(x=>x.id===r.partId);near(r.length*r.width,part.length*part.width);near(r.thickness,s.thickness);if(s.grain==='length')assert.equal(r.rotated,false);}
  near(rects.reduce((n,r)=>n+r.length*r.width,0)+s.kerfArea,s.length*s.width);
 }
 for(const stock of p.config.stock)assert.ok(p.sheets.filter(x=>x.stockId===stock.id).length<=stock.quantity);
 assert.equal(ids.size+p.shortages.length,p.parts.length);
 near(p.summary.placedArea+p.summary.offcutArea+p.summary.kerfArea,p.summary.stockArea);
 near(p.summary.materialCost+p.summary.unusedInventoryCost,p.summary.inventoryCost);
}
test('cabinet BOM and stock conservation with grain and whole-board cost',()=>{
 const p=planCabinet(base());assert.equal(p.parts.length,9);assert.equal(p.shortages.length,0);assert.equal(p.parts.find(x=>x.id==='left').length,1200);assert.equal(p.parts.find(x=>x.id==='top').length,764);assert.equal(p.parts.find(x=>x.id==='left').width,394);assert.equal(p.parts.find(x=>x.id==='door-1').width,397);verify(p);
 assert.ok(p.summary.materialCost>0);assert.ok(p.summary.unusedInventoryCost>0);assert.deepEqual(planCabinet(base()),p);
});
test('no doors and no shelves; back thickness allocated separately',()=>{
 const c={...base(),doors:0,shelves:0};const p=planCabinet(c);assert.equal(p.parts.length,5);assert.equal(p.sheets.find(x=>x.stockId==='back').placements.length,1);verify(p);
});
test('missing thickness and insufficient material produce explicit shortages',()=>{
 const c=base();c.stock=c.stock.slice(0,1);c.stock[0].quantity=1;const p=planCabinet(c);assert.ok(p.shortages.find(x=>x.id==='back'));assert.ok(p.shortages.length>1);assert.ok(p.warnings[0].includes('incomplete'));verify(p);
});
test('grain-constrained panels cannot rotate into a narrow stock length',()=>{
 const c={...base(),doors:0,shelves:0};c.stock=[{id:'small',length:500,width:1300,thickness:18,quantity:4,cost:10,grain:'length'},{id:'back',length:1300,width:900,thickness:6,quantity:1,cost:5,grain:'none'}];
 const blocked=planCabinet(c);assert.ok(blocked.shortages.find(x=>x.id==='left'));c.stock[0].grain='none';const rotated=planCabinet(c);assert.ok(rotated.placements.find(x=>x.partId==='left').rotated);verify(blocked);verify(rotated);
});
test('zero kerf, oversized panels, fractional dimensions, thin remaining strips conserve area',()=>{
 for(const kerf of [0,.1,3,20]){const c=base();c.width=800.25;c.height=1200.1;c.kerf=kerf;verify(planCabinet(c));}
 const p=planCabinet({...base(),height:9000});assert.ok(p.shortages.length>0);verify(p);
});
test('invalid dimensions, impossible interior, invalid inventory and counts rejected',()=>{
 for(const patch of [{width:0},{depth:-1},{height:NaN},{thickness:Infinity},{width:20},{shelves:100},{doors:3},{kerf:-1},{kerf:21},{shelves:30,height:400},{currency:'$'}])assert.throws(()=>planCabinet({...base(),...patch}));
 for(const patch of [{quantity:0},{quantity:1.5},{quantity:501},{cost:-1},{grain:'across'},{thickness:0},{id:''}]){const c=base();Object.assign(c.stock[0],patch);assert.throws(()=>planCabinet(c));}
 const duplicate=base();duplicate.stock[1].id='ply';assert.throws(()=>planCabinet(duplicate),/unique/);
});
test('independent rectangle oracle over 80 deterministic dimension cases',()=>{
 for(let i=0;i<80;i++){const c=base();c.width=300+(i*179)%1700;c.height=400+(i*137)%2100;c.depth=180+(i*73)%600;c.shelves=i%6;c.doors=i%3;c.kerf=(i%5)*.75;c.stock[0].grain=i%2?'none':'length';verify(planCabinet(c));}
});
test('explicit dimensions support units and labelled order; ambiguous dimensions remain unset',()=>{
 assert.deepEqual(parseDimensionText('width 80 cm, height 1.2 m, depth 400 mm').values,{width:800,height:1200,depth:400});
 assert.deepEqual(parseDimensionText('W x H x D: 80 x 120 x 40 cm').values,{width:800,height:1200,depth:400});
 assert.deepEqual(parseDimensionText('0.89D x 3.8W x 0.84H meters').values,{depth:890,width:3800,height:840});
 assert.deepEqual(parseDimensionText('Width 89 centimetres and height 84 centimeters').values,{width:890,height:840});
 assert.deepEqual(parseDimensionText('88.9 x 380 x 84 centimetres').values,{});
 assert.deepEqual(parseDimensionText('image cabinet 200 300').values,{});
 assert.throws(()=>parseDimensionText('Width 80 cm; width 90 cm'),/Conflicting/);
});
test('stock lines parse quantity dimensions price grain and mixed explicit units',()=>{
 assert.deepEqual(parseStockText('5 x 2440 x 1220 x 18 mm @ 45')[0],{id:'stock-1',quantity:5,length:2440,width:1220,thickness:18,cost:45,grain:'length'});
 assert.deepEqual(parseStockText('Plywood: 2 × 244 cm × 122 cm × 1.8 cm @ $65 | grain=none')[0],{id:'Plywood',quantity:2,length:2440,width:1220,thickness:18,cost:65,grain:'none'});
 assert.throws(()=>parseStockText('5 planks'),/line 1/);assert.throws(()=>parseStockText('0 x 100 x 100 x 18 mm @ 1'),/quantity/);assert.throws(()=>parseStockText('5 x 2440 x 1220 x 18'),/line 1/);
});
