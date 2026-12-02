import {createServer} from 'node:http';
import {readFile} from 'node:fs/promises';
import {resolve,extname,sep} from 'node:path';
const root=resolve(import.meta.dirname,'..'),port=Number(process.env.PORT||4320);
const routes={'/vendor/three/':resolve(root,'node_modules/three'),'/vendor/pdfjs/':resolve(root,'node_modules/pdfjs-dist'),'/':resolve(root,'web')};
const types={'.html':'text/html; charset=utf-8','.mjs':'text/javascript; charset=utf-8','.js':'text/javascript; charset=utf-8','.css':'text/css; charset=utf-8','.wasm':'application/wasm','.json':'application/json','.bcmap':'application/octet-stream'};
createServer(async(req,res)=>{try{const url=new URL(req.url,'http://localhost');const prefix=Object.keys(routes).find(k=>url.pathname.startsWith(k));const base=routes[prefix],name=decodeURIComponent(url.pathname.slice(prefix.length))||'index.html',file=resolve(base,name);if(!file.startsWith(base+sep))throw Error('path');const data=await readFile(file);res.writeHead(200,{'Content-Type':types[extname(file)]||'application/octet-stream','Cache-Control':'no-store','X-Content-Type-Options':'nosniff'});res.end(data);}catch{res.writeHead(404);res.end('Not found');}}).listen(port,'127.0.0.1',()=>console.log(`CabinetFoundry: http://localhost:${port}`));
