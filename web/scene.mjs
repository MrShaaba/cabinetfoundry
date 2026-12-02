import * as THREE from 'three';
import {OrbitControls} from 'three/addons/controls/OrbitControls.js';
export function createStudio(container){
 const renderer=new THREE.WebGLRenderer({antialias:true,alpha:true});renderer.setPixelRatio(Math.min(devicePixelRatio,2));renderer.shadowMap.enabled=true;renderer.shadowMap.type=THREE.PCFSoftShadowMap;renderer.outputColorSpace=THREE.SRGBColorSpace;container.prepend(renderer.domElement);
 const scene=new THREE.Scene(),camera=new THREE.PerspectiveCamera(35,1,.01,100),controls=new OrbitControls(camera,renderer.domElement);controls.enableDamping=true;controls.minDistance=.3;controls.maxDistance=25;controls.maxPolarAngle=Math.PI*.56;
 scene.add(new THREE.HemisphereLight(0xfff5df,0xaab6a3,2.2));const light=new THREE.DirectionalLight(0xfff4de,3.2);light.position.set(3,6,4);light.castShadow=true;light.shadow.mapSize.set(2048,2048);light.shadow.camera.left=-6;light.shadow.camera.right=6;light.shadow.camera.top=6;light.shadow.camera.bottom=-6;light.shadow.bias=-.0001;scene.add(light);
 const ground=new THREE.Mesh(new THREE.PlaneGeometry(30,30),new THREE.ShadowMaterial({opacity:.12}));ground.rotation.x=-Math.PI/2;ground.position.y=-.015;ground.receiveShadow=true;scene.add(ground);
 const grid=new THREE.GridHelper(12,60,0xcbd1bf,0xe0e3d8);grid.position.y=-.02;grid.material.transparent=true;grid.material.opacity=.27;scene.add(grid);
 const group=new THREE.Group();scene.add(group);let parts=[],config=null,fraction=.65,animation=null;
 function wood(color){const canvas=document.createElement('canvas');canvas.width=128;canvas.height=512;const ctx=canvas.getContext('2d');ctx.fillStyle=color;ctx.fillRect(0,0,128,512);for(let i=0;i<45;i++){ctx.strokeStyle=`rgba(70,42,15,${.025+(i%7)*.006})`;ctx.lineWidth=(i%3)*.4+.4;ctx.beginPath();const x=i*3;ctx.moveTo(x,0);for(let y=0;y<=512;y+=16)ctx.lineTo(x+Math.sin(y*.016+i)*1.7,y);ctx.stroke();}const map=new THREE.CanvasTexture(canvas);map.colorSpace=THREE.SRGBColorSpace;return new THREE.MeshStandardMaterial({map,roughness:.77,metalness:0});}
 const materials={side:wood('#bd966b'),horizontal:wood('#bd966b'),shelf:wood('#dfcba8'),back:wood('#809c87'),door:wood('#bd865e')};
 for(const role of ['horizontal','shelf']){materials[role].map.center.set(.5,.5);materials[role].map.rotation=Math.PI/2;}
 function clear(){for(const child of [...group.children]){group.remove(child);child.traverse(x=>{x.geometry?.dispose();if(x.type==='LineSegments')x.material.dispose()});}parts=[];}
 function home(){if(!config)return;const W=config.width/1000,H=config.height/1000,D=config.depth/1000,size=Math.max(W,H,D,.5);camera.position.set(size*1.8,H*.9+size*.9,size*2.6);controls.target.set(0,H*.5,0);controls.update();}
 function build(plan){clear();config=plan.config;const W=config.width/1000,H=config.height/1000,D=config.depth/1000,t=config.thickness/1000,b=config.backThickness/1000;
 for(const [index,p] of plan.parts.entries()){
  const L=p.length/1000,B=p.width/1000,T=p.thickness/1000;let dims,pos,offset;
  if(p.role==='side'){const left=p.id==='left';dims=[T,L,B];pos=[(left?-1:1)*(W-t)/2,H/2,b/2];offset=[left?-.5:.5,.06,0];}
  else if(p.role==='horizontal'){const top=p.id==='top';dims=[L,T,B];pos=[0,top?H-t/2:t/2,b/2];offset=[0,top?.5:-.07,.15];}
  else if(p.role==='shelf'){const i=Number(p.id.split('-')[1]);dims=[L,T,B];pos=[0,t+i*((H-2*t-config.shelves*t)/(config.shelves+1))+(i-.5)*t,b/2];offset=[0,.07,i*.065+.35];}
  else if(p.role==='back'){dims=[B,L,T];pos=[0,H/2,-D/2+b/2];offset=[0,.08,-.6];}
  else{const i=Number(p.id.split('-')[1]);dims=[B,L,T];pos=[config.doors===1?0:(i===1?-1:1)*(B+.002)/2,H/2,D/2+t/2];offset=[config.doors===1?0:(i===1?-.2:.2),.05,.75];}
  const mesh=new THREE.Mesh(new THREE.BoxGeometry(...dims),materials[p.role]);mesh.castShadow=true;mesh.receiveShadow=true;mesh.userData.partId=p.id;const edge=new THREE.LineSegments(new THREE.EdgesGeometry(mesh.geometry),new THREE.LineBasicMaterial({color:0x62523b,transparent:true,opacity:.22}));mesh.add(edge);group.add(mesh);parts.push({mesh,pos:new THREE.Vector3(...pos),offset:new THREE.Vector3(...offset),index});
 }
 home();apply(fraction);renderer.domElement.dataset.parts=String(parts.length);
 }
 function apply(value){fraction=value;for(const p of parts)p.mesh.position.copy(p.pos).addScaledVector(p.offset,value);renderer.domElement.dataset.explode=String(value);}
 const resize=()=>{const w=container.clientWidth,h=container.clientHeight;renderer.setSize(w,h);camera.aspect=w/h;camera.updateProjectionMatrix()};new ResizeObserver(resize).observe(container);resize();
 function animate(now){if(animation){const t=Math.min(1,(now-animation.start)/2500),v=1-(t*t*(3-2*t));apply(v);animation.onChange?.(v);if(t===1){animation.onDone?.();animation=null;}}controls.update();renderer.render(scene,camera);requestAnimationFrame(animate)}requestAnimationFrame(animate);
 return {build,home,setExplosion(v){animation=null;apply(v)},assemble(onChange,onDone){apply(1);animation={start:performance.now(),onChange,onDone}}};
}
