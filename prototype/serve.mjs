// PROTOTYPE, THROWAWAY. Serves only this folder on 127.0.0.1. Run: node serve.mjs
import http from 'node:http';import {readFile} from 'node:fs/promises';
const T={'/index.html':'text/html','.woff2':'font/woff2'};
http.createServer(async(q,r)=>{const p=new URL(q.url,'http://x').pathname;const f=p==='/'?'/index.html':p;
 if(!/^\/(index\.html|fonts\/[\w-]+\.woff2)$/.test(f)){r.writeHead(404).end();return}
 r.writeHead(200,{'content-type':T[f]||T['.woff2'],'cache-control':'no-store'}).end(await readFile('.'+f))}).listen(4178,'127.0.0.1',()=>console.log('http://127.0.0.1:4178'));
