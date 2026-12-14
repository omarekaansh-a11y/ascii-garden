var ts=Object.defineProperty;var es=(t,e,s)=>e in t?ts(t,e,{enumerable:!0,configurable:!0,writable:!0,value:s}):t[e]=s;var S=(t,e,s)=>es(t,typeof e!="symbol"?e+"":e,s);(function(){const e=document.createElement("link").relList;if(e&&e.supports&&e.supports("modulepreload"))return;for(const n of document.querySelectorAll('link[rel="modulepreload"]'))i(n);new MutationObserver(n=>{for(const a of n)if(a.type==="childList")for(const o of a.addedNodes)o.tagName==="LINK"&&o.rel==="modulepreload"&&i(o)}).observe(document,{childList:!0,subtree:!0});function s(n){const a={};return n.integrity&&(a.integrity=n.integrity),n.referrerPolicy&&(a.referrerPolicy=n.referrerPolicy),n.crossOrigin==="use-credentials"?a.credentials="include":n.crossOrigin==="anonymous"?a.credentials="omit":a.credentials="same-origin",a}function i(n){if(n.ep)return;n.ep=!0;const a=s(n);fetch(n.href,a)}})();const At={blur:3.5,refraction:40,ripple:.007,tint:0,edge:.55,radius:24,width:720},de="ascii-animals:tweaks-open";function ss(t){try{return JSON.parse(localStorage.getItem(t)??"{}")}catch{return{}}}function Bt(t,e){const s={};for(const i of Object.keys(e))t[i]!==e[i]&&(s[i]=t[i]);return s}let _ztComp=null,_ztDisp=null,_ztTurb=null,_ztQueried=!1;const _ztPrev={blur:NaN,radius:NaN,width:NaN,tint:NaN,edge:NaN,refraction:NaN,ripple:NaN};function zt(t){if(!_ztQueried||(_ztComp&&!_ztComp.isConnected)){_ztQueried=!0;_ztComp=document.querySelector(".composer");_ztDisp=document.querySelector("#liquid-glass feDisplacementMap");_ztTurb=document.querySelector("#liquid-glass feTurbulence");}const e=_ztComp;if(e){const s=e.style;t.blur!==_ztPrev.blur&&(_ztPrev.blur=t.blur,s.setProperty("--blur",`${t.blur}px`)),t.radius!==_ztPrev.radius&&(_ztPrev.radius=t.radius,s.borderRadius=`${t.radius}px`),t.width!==_ztPrev.width&&(_ztPrev.width=t.width,s.width=`min(${t.width}px, calc(100vw - 32px))`);}const r=document.documentElement.style;t.tint!==_ztPrev.tint&&(_ztPrev.tint=t.tint,r.setProperty("--tint",String(t.tint))),t.edge!==_ztPrev.edge&&(_ztPrev.edge=t.edge,r.setProperty("--edge",String(t.edge))),t.refraction!==_ztPrev.refraction&&(_ztPrev.refraction=t.refraction,_ztDisp&&_ztDisp.setAttribute("scale",String(t.refraction))),t.ripple!==_ztPrev.ripple&&(_ztPrev.ripple=t.ripple,_ztTurb&&_ztTurb.setAttribute("baseFrequency",`${t.ripple} ${t.ripple*1.5}`))}const ns=t=>t>=1?0:Math.min(3,Math.ceil(-Math.log10(t)));function G(t,e,s){const i=document.createElement(t);return e&&(i.className=e),s&&(i.textContent=s),i}const _SH_KEYS=new Set(["fps","hueShift","shimmer","sparkle","fog","trail","trailFade","grid","detail"]),_SH_KEY="ascii-animals:tweaks:shared";function _getSh(){return ss(_SH_KEY)}function _savSh(p){const c=_getSh();try{localStorage.setItem(_SH_KEY,JSON.stringify({...c,...p}))}catch{}}function qe(t,e,s,{storageKey:i="tweaks",onChange:n}={}){const a=t.tuning,o=ss(i),_sh=_getSh(),_shT=_sh.tuning??{},_shG=_sh.glass??{},r={...At,..._shG,...o.glass};for(const[A,_]of Object.entries(o.tuning??{}))A in e&&!_SH_KEYS.has(A)&&t.set(A,_);for(const[A,_]of Object.entries(_shT))A in e&&_SH_KEYS.has(A)&&t.set(A,_);zt(r);let _saveTimer=0,_openSaveTimer=0,_dirtySave=false;const _flushSave=()=>{if(_saveTimer){clearTimeout(_saveTimer);_saveTimer=0;}if(!_dirtySave)return;_dirtySave=false;try{const d=Bt(a,e),anT={},curSh=(ss(_SH_KEY).tuning)||{};for(const[k,v]of Object.entries(d)){if(_SH_KEYS.has(k))curSh[k]=v;else anT[k]=v;}for(const k of _SH_KEYS){if(a[k]!==undefined)curSh[k]=a[k];}localStorage.setItem(i,JSON.stringify({tuning:anT}));_savSh({tuning:curSh,glass:r});}catch{}n==null||n();};const _schedSave=()=>{_dirtySave=true;if(_saveTimer)clearTimeout(_saveTimer);_saveTimer=setTimeout(_flushSave,150);};const h=_schedSave;const l={knob:(A,_,U,I,T,O)=>({kind:"range",label:_,min:U,max:I,step:T,hint:O,def:e[A],get:()=>a[A],set:H=>t.set(A,H)}),toggle:(A,_,U)=>({kind:"toggle",label:_,hint:U,def:e[A],get:()=>a[A],set:I=>t.set(A,I)}),choice:(A,opts,O)=>({kind:"choice",label:A,options:opts,hint:O,def:"12",get:()=>{try{return localStorage.getItem("ascii-animals:clock-format")||"12"}catch{return"12"}},set:val=>{try{localStorage.setItem("ascii-animals:clock-format",val);if(typeof chrome!=="undefined"&&chrome.storage&&chrome.storage.local){chrome.storage.local.set({"ascii-animals:clock-format":val})}}catch{}window.dispatchEvent(new CustomEvent("ascii-animals:clock-change",{detail:{format:val}}))}})};const c=(A,_,U,I,T,O)=>({kind:"range",label:_,min:U,max:I,step:T,hint:O,def:At[A],get:()=>r[A],set:H=>{r[A]=H,zt(r)}});const d=[...s(l),["Chat glass",[c("blur","Blur (px)",0,30,.5,"How frosted the chat box is: how much it blurs what's behind it."),c("refraction","Refraction",0,150,1,"How strongly the glass bends what's behind it, like liquid glass (Chrome and Edge only)."),c("ripple","Ripple",.001,.04,.001,"Size of the refraction ripples: higher is finer and busier, lower is broad and smooth."),c("tint","Tint",0,3,.05,"How milky the glass is. 0 is perfectly clear."),c("edge","Edge",0,2,.05,"How strong the glass borders and their bright rims are, on the chat box, the animal bar at the top and this panel. 0 hides them."),c("radius","Corner radius",0,48,1,"How rounded the chat box's corners are."),c("width","Width",320,960,10,"How wide the chat box is.")]]];const u=G("aside","tweaks glass");u.setAttribute("aria-label","Tweaks");const b=G("header","tweaks-head"),g=G("h2","","Tweaks"),p=G("button","tweaks-action","Copy"),k=G("button","tweaks-action","Reset"),M=G("button","tweaks-close");M.setAttribute("aria-label","Close tweaks"),M.innerHTML='<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" aria-hidden="true"><path d="M6 6l12 12M18 6 6 18"/></svg>',b.append(g,k,M);const y=G("div","tweaks-body"),foot=G("footer","tweaks-foot"),footCredit=G("span","tweaks-foot-credit","made by ekaansh.");foot.append(footCredit),u.append(b,y,foot);const f=G("button","tweaks-open glass");f.innerHTML='<svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M4 6h10M18 6h2M4 12h4M12 12h8M4 18h12M20 18h0"/><circle cx="16" cy="6" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="18" cy="18" r="2"/></svg><span>Tweaks</span>';const w=window.__gardenWasm,rp=(w&&w.TweaksPanel)?new w.TweaksPanel():null;const knobs=[],otherSync=[],rows=[];let rowTops=null,rowHeights=null,lastVisMask=-1,scrollRaf=0,enterTimer=0;let valsBuf=null,fillView=null,lastWasmBuf=null,hasDisabled=false,lastDisMask=0;const _getFills=()=>{if(!rp)return null;const mem=w.memory.buffer;if(mem!==lastWasmBuf||!fillView){lastWasmBuf=mem;fillView=new Float32Array(mem,rp.fill_pcts_ptr(),knobs.length);}return fillView;};const E=()=>{for(let j=0;j<otherSync.length;j++)otherSync[j]();if(!knobs.length)return;if(rp&&knobs.length<=32){if(!valsBuf)valsBuf=new Float32Array(knobs.length);let disMask=0;for(let j=0;j<knobs.length;j++){const kb=knobs[j];valsBuf[j]=kb.get();if(kb.disabledFn&&kb.disabledFn())disMask|=(1<<j);}let dirty=rp.sync_knobs(valsBuf,disMask);const disDiff=lastDisMask^disMask;lastDisMask=disMask;const fills=_getFills();while(dirty){const lsb=dirty&-dirty,j=31-Math.clz32(lsb);dirty&=dirty-1;const kb=knobs[j],val=valsBuf[j],sv=String(val),stxt=val.toFixed(kb.dec),spct=fills[j].toFixed(2)+"%";if(kb._lv!==sv){kb._lv=sv;kb.inEl.value=sv;}if(kb._lt!==stxt){kb._lt=stxt;kb.outEl.textContent=stxt;}if(kb._lp!==spct){kb._lp=spct;kb.inEl.style.setProperty("--fill",spct);}if(disDiff&(1<<j)){const off=(disMask&(1<<j))!==0;kb.inEl.disabled=off;kb.rowEl.classList.toggle("off",off);}}}else{for(let j=0;j<knobs.length;j++){const kb=knobs[j],val=kb.get(),sv=String(val),stxt=val.toFixed(kb.dec),spct=((val-kb.min)*kb.invSpan).toFixed(2)+"%";if(kb._lv!==sv){kb._lv=sv;kb.inEl.value=sv;}if(kb._lt!==stxt){kb._lt=stxt;kb.outEl.textContent=stxt;}if(kb._lp!==spct){kb._lp=spct;kb.inEl.style.setProperty("--fill",spct);}if(kb.disabledFn){const off=!!kb.disabledFn();if(kb.inEl.disabled!==off){kb.inEl.disabled=off;kb.rowEl.classList.toggle("off",off);}}}}};const x=G("div","tweaks-tip");x.setAttribute("role","tooltip"),x.hidden=!0;const tipSpan=G("span","",""),tipSmall=G("small","","Double-click the name to reset it.");x.append(tipSpan,tipSmall);const rowHints=new WeakMap();let drawerLeft=0,tipW=220,tipH=54,activeTipRow=null,lastTipTxt="",lastTx=-1,lastTy=-1;const v=(A,_)=>{if(!_)return;if(!drawerLeft)drawerLeft=u.getBoundingClientRect().left;const U=A.getBoundingClientRect();let tx,ty;if(rp&&rp.compute_tooltip_pos){const packed=rp.compute_tooltip_pos(U.top,U.height,drawerLeft,tipW,tipH,window.innerHeight);tx=packed&0xffff;ty=(packed>>>16)&0xffff;}else{tx=Math.max(8,Math.round(drawerLeft-10-tipW));ty=Math.round(Math.max(8,Math.min(window.innerHeight-tipH-8,U.top+U.height/2-tipH/2)));}if(lastTipTxt!==_){lastTipTxt=_;tipSpan.textContent=_;}if(x.hidden)x.hidden=!1;if(tx!==lastTx){lastTx=tx;x.style.setProperty("--tx",tx+"px");}if(ty!==lastTy){lastTy=ty;x.style.setProperty("--ty",ty+"px");}};const L=()=>{activeTipRow=null;if(!x.hidden)x.hidden=!0;};const _onTipOver=ev=>{const T=ev.target.closest&&ev.target.closest(".tweaks-row");if(!T||T===activeTipRow)return;const hint=rowHints.get(T);if(hint){activeTipRow=T;v(T,hint);}};const _onTipOut=ev=>{if(!activeTipRow)return;const rel=ev.relatedTarget;if(!rel||!activeTipRow.contains(rel))L();};y.addEventListener("pointerover",_onTipOver);y.addEventListener("pointerout",_onTipOut);y.addEventListener("focusin",_onTipOver);y.addEventListener("focusout",_onTipOut);const frag=document.createDocumentFragment();for(const[A,_]of d){const U=G("section","tweaks-group");U.append(G("h3","",A));for(const I of _){const T=G("label",`tweaks-row ${I.kind}`),O=G("span","tweaks-label",I.label);rows.push(T);if(I.hint)rowHints.set(T,I.hint);if(I.kind==="toggle"){const H=G("input");H.type="checkbox",H.checked=I.get();H.addEventListener("change",()=>{I.set(H.checked),E(),_schedSave()});otherSync.push(()=>{const nv=!!I.get();if(H.checked!==nv)H.checked=nv});O.addEventListener("dblclick",P=>{P.preventDefault(),I.set(I.def),H.checked=I.get(),E(),_schedSave()});T.append(O,H);}else if(I.kind==="choice"){const Wp=G("div","tweaks-choices"),btns=[];let lastCur=null;for(const opt of I.options){const btn=G("button","tweaks-choice-btn",opt.label);btn.type="button",btn.dataset.val=opt.value;btn.addEventListener("click",()=>{btn.classList.add("pulse-success"),setTimeout(()=>btn.classList.remove("pulse-success"),350),I.set(opt.value),E(),_schedSave()});Wp.append(btn);btns.push(btn);}const syncC=()=>{const cur=I.get();if(cur===lastCur)return;lastCur=cur;for(let j=0;j<btns.length;j++){const act=btns[j].dataset.val===cur;btns[j].classList.toggle("active",act),btns[j].setAttribute("aria-checked",String(act));}};syncC();otherSync.push(syncC);O.addEventListener("dblclick",P=>{P.preventDefault(),I.set(I.def),syncC(),E(),_schedSave()});T.append(O,Wp);}else{const H=G("output","tweaks-value"),P=G("input");P.type="range",P.min=String(I.min),P.max=String(I.max),P.step=String(I.step);const dec=ns(I.step),span=I.max-I.min,invSpan=span>1e-9?100/span:0,initVal=I.get();const kIdx=knobs.length;if(I.disabled)hasDisabled=true;const pct=rp?rp.register_knob(I.min,I.max,I.def,initVal):0;const initPct=rp?pct:(initVal-I.min)*invSpan;const dis=I.disabled?!!I.disabled():false;if(dis)lastDisMask|=(1<<kIdx);const initStr=String(initVal),initTxt=initVal.toFixed(dec),initPctStr=initPct.toFixed(2)+"%";P.value=initStr;H.textContent=initTxt;P.style.setProperty("--fill",initPctStr);if(dis){P.disabled=!0;T.classList.add("off");}const kb={get:I.get,outEl:H,inEl:P,rowEl:T,dec,min:I.min,invSpan,disabledFn:I.disabled||null,_lv:initStr,_lt:initTxt,_lp:initPctStr};knobs.push(kb);P.addEventListener("input",()=>{const val=Number(P.value);I.set(val);const p2=rp?rp.set_knob(kIdx,val):(val-kb.min)*kb.invSpan;const txt=val.toFixed(dec),pctStr=p2.toFixed(2)+"%";kb._lv=P.value;if(kb._lt!==txt){kb._lt=txt;H.textContent=txt;}if(kb._lp!==pctStr){kb._lp=pctStr;P.style.setProperty("--fill",pctStr);}if(hasDisabled)E();_schedSave();});O.addEventListener("dblclick",Q=>{Q.preventDefault();I.set(I.def);const val=I.get(),p2=rp?rp.set_knob(kIdx,val):(val-kb.min)*kb.invSpan;const sv=String(val),txt=val.toFixed(dec),pctStr=p2.toFixed(2)+"%";if(kb._lv!==sv){kb._lv=sv;P.value=sv;}if(kb._lt!==txt){kb._lt=txt;H.textContent=txt;}if(kb._lp!==pctStr){kb._lp=pctStr;P.style.setProperty("--fill",pctStr);}if(hasDisabled)E();_schedSave();});T.append(O,H,P);}U.append(T);}frag.append(U);}y.append(frag);p.addEventListener("click",async()=>{const A=JSON.stringify({tuning:Bt(a,e),glass:Bt(r,At)},null,2);try{await navigator.clipboard.writeText(A),p.textContent="Copied",p.classList.add("pulse-success"),setTimeout(()=>p.classList.remove("pulse-success"),350)}catch{console.log(A),p.textContent="In console"}setTimeout(()=>p.textContent="Copy",1400)});let C=0;const D=()=>{clearTimeout(C),C=0,k.textContent="Reset",k.classList.remove("confirm")};k.addEventListener("click",()=>{if(!C){k.textContent="Reset all?",k.classList.add("confirm"),C=window.setTimeout(D,3e3);return}D(),k.classList.add("pulse-success"),setTimeout(()=>k.classList.remove("pulse-success"),350);for(const A of Object.keys(e))t.set(A,e[A]);Object.assign(r,At),zt(r);if(rp)rp.reset_all();E();if(_saveTimer){clearTimeout(_saveTimer);_saveTimer=0;}_dirtySave=false;try{localStorage.removeItem(i);localStorage.removeItem(_SH_KEY)}catch{}n==null||n();});let cachedVh=0,rowVis=null,rowIdx=null;const _measureRows=()=>{if(u.hidden)return!1;const n=Math.min(rows.length,32);if(!rowTops){const yr=y.getBoundingClientRect(),st0=y.scrollTop;cachedVh=y.clientHeight||600;rowTops=new Float32Array(n);rowHeights=new Float32Array(n);if(!rowVis){rowVis=new Int8Array(n);rowVis.fill(-1);rowIdx=new Int16Array(n);rowIdx.fill(-1);}for(let j=0;j<n;j++){const rr=rows[j].getBoundingClientRect();rowTops[j]=(rr.top-yr.top)+st0;rowHeights[j]=rr.height||40;}}return!0};const _updVis=(stagger)=>{if(!rows.length||!_measureRows())return;const st=y.scrollTop,vh=cachedVh||y.clientHeight||600,n=rowTops.length;let mask=0;if(rp&&rp.compute_visible_mask){mask=rp.compute_visible_mask(st,vh,24,rowTops,rowHeights);}else{const minY=st-24,maxY=st+vh+24;for(let j=0;j<n;j++){if(rowTops[j]+rowHeights[j]>=minY&&rowTops[j]<=maxY)mask|=(1<<j);}}if(mask===lastVisMask&&!stagger)return;const diff=lastVisMask===-1?(n>=32?-1:((1<<n)-1)):(mask^lastVisMask);lastVisMask=mask;let vIdx=0;for(let j=0;j<n;j++){const vis=(mask&(1<<j))!==0,rEl=rows[j];if(stagger){if(vis){const idx=vIdx<8?vIdx++:8;if(rowIdx[j]!==idx){rowIdx[j]=idx;rEl.style.setProperty("--vis-idx",String(idx));}if(rowVis[j]!==1){rowVis[j]=1;rEl.classList.add("is-vis");rEl.classList.remove("is-off");}}else if(rowVis[j]!==0){rowVis[j]=0;rEl.classList.remove("is-vis");rEl.classList.add("is-off");}}else if(diff&(1<<j)){const nv=vis?1:0;if(rowVis[j]!==nv){rowVis[j]=nv;rEl.classList.toggle("is-off",!vis);rEl.classList.toggle("is-vis",vis);}}}};const _onScroll=()=>{if(!scrollRaf)scrollRaf=requestAnimationFrame(()=>{scrollRaf=0;_updVis(false);});};y.addEventListener("scroll",_onScroll,{passive:!0});let _closeTimer=null,isOpenState=false;let _openDirty=false;const _flushOpen=()=>{_openSaveTimer=0;if(!_openDirty)return;_openDirty=false;try{localStorage.setItem(de,isOpenState?"1":"0")}catch{}};const _schedOpenSave=()=>{_openDirty=true;};const N=(A,instant=!1)=>{isOpenState=!!A;if(A){_closeTimer&&(clearTimeout(_closeTimer),_closeTimer=null);enterTimer&&(clearTimeout(enterTimer),enterTimer=0);u.hidden=!1,u.classList.remove("is-closing");drawerLeft=0;if(instant){u.classList.add("is-open"),f.classList.add("is-hidden")}else{u.classList.add("is-open","is-entering"),f.classList.add("is-hidden");enterTimer=setTimeout(()=>{u.classList.remove("is-entering");enterTimer=0;},320);_schedOpenSave();}_updVis(!instant);}else{if(u.hidden||u.classList.contains("is-closing"))return;enterTimer&&(clearTimeout(enterTimer),enterTimer=0);L();if(instant){u.hidden=!0,u.classList.remove("is-open","is-entering","is-closing"),f.classList.remove("is-hidden")}else{u.classList.remove("is-open","is-entering"),u.classList.add("is-closing"),f.classList.remove("is-hidden"),_closeTimer=setTimeout(()=>{u.hidden=!0,u.classList.remove("is-closing"),_closeTimer=null},115);_schedOpenSave();}}};M.addEventListener("click",()=>N(!1)),f.addEventListener("click",()=>N(!0));const _clTweaks=()=>{u.hidden||(L(),N(!1))};const _onDocPointerDown=wEv=>{u.hidden||u.contains(wEv.target)||f.contains(wEv.target)||_clTweaks()};const _onWinBlur=()=>_clTweaks();const _onResize=()=>{drawerLeft=0;rowTops=null;if(!u.hidden)_updVis(false);};const _onPageHide=()=>{_flushSave();if(_openSaveTimer){clearTimeout(_openSaveTimer);_flushOpen();}};document.addEventListener("pointerdown",_onDocPointerDown);window.addEventListener("blur",_onWinBlur);window.addEventListener("resize",_onResize);const _onVis=()=>{if(document.hidden)_onPageHide();};document.addEventListener("visibilitychange",_onVis);window.addEventListener("pagehide",_onPageHide);window.__closeTweaks=_clTweaks;document.body.append(u,f,x);const _preVis=()=>{if(!u.hidden)_updVis(false)};if(window.requestIdleCallback)requestIdleCallback(_preVis,{timeout:300});else setTimeout(_preVis,60);let J=!1;try{J=localStorage.getItem(de)==="1"}catch{}const _onClockChange=()=>E();window.addEventListener("ascii-animals:clock-change",_onClockChange);return N(J,!0),{sync(){E(),_schedSave()},destroy(){_onPageHide();document.removeEventListener("pointerdown",_onDocPointerDown);window.removeEventListener("blur",_onWinBlur);window.removeEventListener("resize",_onResize);document.removeEventListener("visibilitychange",_onVis);window.removeEventListener("pagehide",_onPageHide);window.removeEventListener("ascii-animals:clock-change",_onClockChange);y.removeEventListener("pointerover",_onTipOver);y.removeEventListener("pointerout",_onTipOut);y.removeEventListener("focusin",_onTipOver);y.removeEventListener("focusout",_onTipOut);y.removeEventListener("scroll",_onScroll);if(scrollRaf)cancelAnimationFrame(scrollRaf);if(enterTimer)clearTimeout(enterTimer);rp&&rp.free&&rp.free();u.remove(),f.remove(),x.remove();}}}const B=Math.PI*2,R=(t,e,s)=>t<e?e:t>s?s:t,F=(t,e)=>t+Math.random()*(e-t),Z=t=>t-Math.floor(t),nt=(t,e,s)=>t+(e-t)*s;function ht(t,e,s){const i=R((s-t)/(e-t),0,1);return i*i*(3-2*i)}function dt(t,e){let s=(e-t)%B;return s>Math.PI&&(s-=B),s<-Math.PI&&(s+=B),s}function W(t,e,s){let i=Math.imul(t|0,374761393)^Math.imul(e|0,668265263)^Math.imul(s|0,1442695041);return i=Math.imul(i^i>>>13,1274126177),i^=i>>>16,(i>>>0)/4294967296}const gt={density:1,corner:!1,direction:49,speed:1,sway:.04,spread:.06,size:1,farthest:.45,farBias:1.6,grip:2,separation:300,hueShift:0,shimmer:.3,sparkle:.12,fog:.75,trail:1,trailFade:1.3,grid:1.05,detail:1.3,fps:60},ue={movement:[{key:"density",label:"Density",min:.1,max:4,step:.05,hint:"How many are on screen."},{key:"corner",label:"Corner to corner",toggle:!0,hint:"Cross from the bottom-left corner to the top-right, whatever the window's shape. Turn off to set Direction yourself."},{key:"direction",label:"Direction (°)",min:0,max:360,step:1,disabledWhen:"corner",hint:"Which way they travel, in degrees: 0 is right, 90 is up. Only used when Corner to corner is off."},{key:"speed",label:"Speed",min:.1,max:3,step:.05,hint:"How fast they travel."},{key:"sway",label:"Sway",min:0,max:.6,step:.01,hint:"How much the whole group slowly drifts left and right off course. 0 is a dead-straight line."},{key:"spread",label:"Spread",min:0,max:.8,step:.01,hint:"How far each one's own path can stray from the group's. 0 means everyone keeps exactly the same line."},{key:"size",label:"Size",min:.3,max:2.5,step:.05,hint:"How big they are."},{key:"farthest",label:"Farthest depth",min:.1,max:1,step:.01,hint:"How small and faint the farthest ones get. 1 makes them all equally close."},{key:"farBias",label:"Far bias",min:.3,max:3,step:.05,hint:"How many sit far away versus close. Higher puts more of them in the distance."},{key:"grip",label:"Hold course",min:.2,max:5,step:.05,hint:"How hard they steer back onto course after drifting. Higher is stricter."},{key:"separation",label:"Separation",min:0,max:1e3,step:10,hint:"How strongly neighbours keep their distance from each other."}],look:[{key:"fps",label:"Max FPS",min:30,max:144,step:5,hint:"Target frame rate limit (default 60). Set to 60 or 120+ for high-refresh screens, or lower to save battery."},{key:"hueShift",label:"Hue shift (°)",min:-180,max:180,step:1,hint:"Turns the animal's colour around the colour wheel, in degrees. Find one you like and tell me the number to make it permanent."},{key:"shimmer",label:"Shimmer",min:0,max:1,step:.01,hint:"How much iridescent surfaces roll brighter and darker as the animal turns."},{key:"sparkle",label:"Sparkle",min:0,max:.5,step:.01,hint:"How often cells flash white, like light catching scales or wings."},{key:"fog",label:"Distance fade",min:0,max:1,step:.01,hint:"How much far-away ones fade into the background."},{key:"trail",label:"Trail",min:0,max:4,step:.05,hint:"How much they leave behind: scales, ripples, footprints or glow."},{key:"trailFade",label:"Trail fade",min:.05,max:6,step:.05,hint:"How quickly that trail fades. Lower lingers longer."},{key:"grid",label:"Grid",min:0,max:4,step:.05,hint:"How visible the background grid lines are."},{key:"detail",label:"ASCII detail",min:.5,max:2,step:.05,hint:"ASCII resolution. Higher means smaller characters and finer animals."}]},pe=240,is=160;const _SP_IDS={butterflies:0,koi:1,jellyfish:2,dragonflies:3,frogs:4,cranes:5,crabs:6,turtles:7,fireflies:8};function _getSpeciesId(e){if(!e)return-1;if(e.key&&e.key in _SP_IDS)return _SP_IDS[e.key];if(e===gs)return 0;if(e===Jn)return 1;if(e===Nn)return 2;if(e===rn)return 3;if(e===En)return 4;if(e===Rs)return 5;if(e===vs)return 6;if(e===G_turtle)return 7;if(e===G_firefly)return 8;return-1}class ge{constructor(e,s,i){S(this,"width",0);S(this,"height",0);S(this,"time",0);S(this,"creatures",[]);S(this,"events",[]);S(this,"base",120);S(this,"acc",{x:0,y:0});S(this,"nextId",1);this.animal=e,this.tuning=s,this.count=i;this._wasmSim=null;this._speciesId=-1;this._tuningBuf=null;this._lastTuning=null;this._tuningSynced=!1;this._lastFocused=!0;this._lastMouseActive=!1;this._lastMouseX=-1e3;this._lastMouseY=-1e3;this._themeDark=null;this._lastThemeDark=null;const w=window.__gardenWasm,sp=_getSpeciesId(e);if(w&&w.GardenSim&&sp>=0){this._speciesId=sp;const seed=((Math.random()*4294967295)>>>0)||1;this._wasmSim=new w.GardenSim(sp,seed);this._wasmSim.set_count_override(i===void 0||i===null?-1:i);this._tuningBuf=new Float32Array(26);this._lastTuning=new Float32Array(26);this._syncTuning()}}destroy(){if(this._wasmSim){this._wasmSim.free();this._wasmSim=null}}
_syncTuning(){if(!this._wasmSim)return;const t=this.tuning,b=this._tuningBuf,last=this._lastTuning,sp=this._speciesId;b[0]=t.density??1;b[1]=t.corner?1:0;b[2]=t.direction??49;b[3]=t.speed??1;b[4]=t.sway??.04;b[5]=t.spread??.06;b[6]=t.size??1;b[7]=t.farthest??.45;b[8]=t.farBias??1.6;b[9]=t.grip??2;b[10]=t.separation??300;b[11]=t.hueShift??0;b[12]=t.shimmer??.3;b[13]=t.sparkle??.12;b[14]=t.fog??.75;b[15]=t.trail??1;b[16]=t.trailFade??1.3;b[17]=t.grid??1.05;b[18]=t.detail??1.3;b[19]=t.fps??60;let p0=0,p1=0,p2=0,p3=0,p4=0,f0=0;switch(sp){case 0:p0=t.flutter??0;p1=t.glide??0;p2=t.flapRate??1;break;case 1:p0=t.meander??.4;p1=t.tailBeat??1;p2=t.foodRange??200;break;case 2:p0=t.pulseRate??1;p1=t.pulsePower??1;p2=t.pulseGlow??1;p3=t.tentacles??1;break;case 3:p0=t.hover??1.3;p1=t.cruising??.5;p2=t.dart??1.5;p3=t.wingbeat??1;break;case 4:p0=t.hop??1;p1=t.leap??.45;p2=t.height??1;break;case 5:p0=t.wingbeat??1;p1=t.glide??1;f0=t.foldFlap?1:0;break;case 6:p0=t.burst??1;p1=t.rest??1;p2=t.legSpeed??1;p3=t.scare??.55;break;case 7:p0=t.paddleRate??1;p1=t.glide??1.4;p2=t.scuteDetail??1;break;case 8:p0=t.flashRate??1;p1=t.synchrony||0;p2=t.glowRadius??1.3;p3=t.hoverPause??1.2;p4=t.clickScatter??1;break}b[20]=p0;b[21]=p1;b[22]=p2;b[23]=p3;b[24]=p4;b[25]=f0;let dirty=!this._tuningSynced;if(!dirty){for(let k=0;k<26;k++){if(b[k]!==last[k]){dirty=!0;break}}}if(dirty){last.set(b);this._tuningSynced=!0;this._wasmSim.set_tuning_f32(b)}}
_syncMouseFocus(){if(!this._wasmSim)return;const focused=typeof document==="undefined"||typeof document.hasFocus!=="function"||document.hasFocus();if(!focused&&fireflyMouse.active){fireflyMouse.active=!1;fireflyMouse.x=-1e3;fireflyMouse.y=-1e3}if(focused!==this._lastFocused){this._lastFocused=focused;this._wasmSim.set_focused(focused);if(!focused){this._lastMouseActive=!1;this._lastMouseX=-1e3;this._lastMouseY=-1e3}}if(focused){const act=!!fireflyMouse.active,mx=fireflyMouse.x,my=fireflyMouse.y;if(act!==this._lastMouseActive||(act&&(mx!==this._lastMouseX||my!==this._lastMouseY))){this._lastMouseActive=act;this._lastMouseX=mx;this._lastMouseY=my;this._wasmSim.set_mouse(mx,my,act)}}}
_syncCreatureCount(){const n=this._wasmSim.creature_count();if(this.creatures.length!==n)this.creatures.length=n}
resize(e,s){const i=this.width===0;this.width=e,this.height=s,this.base=R(Math.min(e,s)*.2,80,190)*this.animal.scale;if(this._wasmSim){this._syncTuning();this._wasmSim.resize(e,s);this._syncCreatureCount();return}i&&this.populate(!0)}get course(){const e=this.tuning;return e.corner?Math.atan2(-this.height,this.width):-e.direction*Math.PI/180}get heading(){const e=this.time;return this.course+this.tuning.sway*(Math.sin(e*.13)+.5*Math.sin(e*.31+1.7))}get target(){const{width:e,height:s,animal:i}=this,n=(this.base/i.scale/is)**2;return this.count??R(Math.round(e*s/(i.area*n)*this.tuning.density),1,i.max??200)}depthOf(e){const s=this.tuning;return s.farthest+(1-s.farthest)*Math.pow(e,s.farBias)}cruise(e){return this.animal.speed*(.55+.45*e.depth)*this.tuning.speed}startle(e,s){if(this._wasmSim){this._syncTuning();this._syncMouseFocus();if(this._themeDark!==null&&this._themeDark!==this._lastThemeDark){this._lastThemeDark=this._themeDark;this._wasmSim.set_theme(this._themeDark)}this._wasmSim.startle(e,s);return}if(this.animal.tap){this.animal.tap(e,s,this);return}this.events.push({x:e,y:s,radius:6,amount:1.4});for(const i of this.creatures){const n=i.x-e,a=i.y-s,o=Math.hypot(n,a)||1;if(o>pe)continue;const r=1-o/pe;if(this.animal.startle)this.animal.startle(i,n/o,a/o,r,this);else{const h=r*420*i.depth;i.vx+=n/o*h,i.vy+=a/o*h,i.startledUntil=this.time+F(.6,1.2)}}}step(e){if(this._wasmSim){this.time+=e;this._syncTuning();this._syncMouseFocus();this._wasmSim.step(e);this._syncCreatureCount();return}var s,i;this.time+=e,this.populate(!1);for(const n of this.creatures)n.depth=this.depthOf(n.roll),n.span=this.base*n.depth*this.tuning.size;if(window.__gardenWasm&&window.__gardenWasm.rust_flock_separate&&this.creatures.length>=50){const count=this.creatures.length;if(!this._bXs||this._bXs.length<count){this._bXs=new Float32Array(count);this._bYs=new Float32Array(count);this._bDepths=new Float32Array(count);this._bSpans=new Float32Array(count);this._bAccXs=new Float32Array(count);this._bAccYs=new Float32Array(count);}for(let k=0;k<count;k++){const c=this.creatures[k];this._bXs[k]=c.x;this._bYs[k]=c.y;this._bDepths[k]=c.depth;this._bSpans[k]=c.span;this._bAccXs[k]=0;this._bAccYs[k]=0;}window.__gardenWasm.rust_flock_separate(this._bXs.subarray(0,count),this._bYs.subarray(0,count),this._bDepths.subarray(0,count),this._bSpans.subarray(0,count),this._bAccXs.subarray(0,count),this._bAccYs.subarray(0,count),this.tuning.separation,0.42);for(let k=0;k<count;k++){this.creatures[k]._rustAccX=this._bAccXs[k];this.creatures[k]._rustAccY=this._bAccYs[k];}}else{for(let k=0;k<this.creatures.length;k++)this.creatures[k]._rustAccX=void 0;}(i=(s=this.animal).prepare)==null||i.call(s,this,e);for(const n of this.creatures)this.animal.update(n,this,e)}populate(e){var i,n;const s=this.target;for(;this.creatures.length>s;){const[a]=this.creatures.splice(Math.floor(Math.random()*this.creatures.length),1);a.gone=!0}for(;this.creatures.length<s;){const a=this.spawn();(e||Math.random()<.5)&&(a.x=F(0,this.width),a.y=F(0,this.height),(n=(i=this.animal).enter)==null||n.call(i,a,this)),this.insert(a)}}insert(e){const s=this.creatures.findIndex(i=>i.roll>e.roll);this.creatures.splice(s<0?this.creatures.length:s,0,e)}spawn(){const e={id:this.nextId++,roll:Math.random(),depth:1,span:0,x:0,y:0,vx:0,vy:0,heading:0,bias:0,startledUntil:0,gone:!1};e.depth=this.depthOf(e.roll),e.span=this.base*e.depth*this.tuning.size;const s=this.animal.create(e,this);return this.reenter(s),s}reenter(e){var d,u;const{width:s,height:i,course:n}=this,a=e.span*.6,o=Math.cos(n),r=Math.sin(n),h=i*Math.abs(o),l=s*Math.abs(r);Math.random()*(h+l)<h?(e.x=o>=0?-a:s+a,e.y=F(0,i)):(e.x=F(0,s),e.y=r<=0?i+a:-a);const c=this.cruise(e);e.heading=n,e.vx=o*c,e.vy=r*c,e.bias=F(-1,1),(u=(d=this.animal).enter)==null||u.call(d,e,this)}passed(e,s=e.span){const{width:i,height:n,course:a}=this,o=Math.cos(a),r=Math.sin(a),h=o>.05&&e.x>i+s||o<-.05&&e.x<-s||r<-.05&&e.y<-s||r>.05&&e.y>n+s,l=e.x<-3*s||e.x>i+3*s||e.y<-3*s||e.y>n+3*s;return h||l}begin(){return this.acc.x=0,this.acc.y=0,this.acc}steer(e,s,i,n){this.acc.x+=(Math.cos(s)*i-e.vx)*n,this.acc.y+=(Math.sin(s)*i-e.vy)*n}separate(e,s=this.tuning.separation,i=.42){if(e._rustAccX!==undefined){this.acc.x+=e._rustAccX;this.acc.y+=e._rustAccY;return;}if(!(s<=0))for(const n of this.creatures){if(n===e||Math.abs(n.depth-e.depth)>.18)continue;const a=e.x-n.x,o=e.y-n.y,r=Math.hypot(a,o),h=(e.span+n.span)*i;if(r<h&&r>.001){const l=(1-r/h)*s;this.acc.x+=a/r*l,this.acc.y+=o/r*l}}}move(e,s,i){e.vx+=this.acc.x*s,e.vy+=this.acc.y*s;let n=Math.hypot(e.vx,e.vy);const a=i+(this.time<e.startledUntil?300:0);return n>a&&(e.vx*=a/n,e.vy*=a/n,n=a),e.x+=e.vx*s,e.y+=e.vy*s,n}face(e,s,i=7,n=Math.atan2(e.vy,e.vx)){const a=i*s;e.heading+=R(dt(e.heading,n),-a,a)}}const xt=0,V=1,Ye=2,wt=3,Dt=4,pt=5,ze=6,X=7;function w(t,e,s,i,n=xt,a=null){return t.r=e,t.g=s,t.b=i,t.kind=n,t.glyphs=a,!0}const ut={from:-.3,to:1,reach:.56,peak:.55,round:.5,scallop:0},as={from:-1.45,to:.15,reach:.44,peak:.48,round:.42,scallop:.04},me=.06,os=-.02,rs=[30,30,42],hs=2.6,ls=.35,cs=1.3;function ds(t,e,s=(e-t.from)/(t.to-t.from)){if(s<=0||s>=1)return 0;const i=s<t.peak?s/t.peak*.5:.5+(s-t.peak)/(1-t.peak)*.5,n=t.reach*Math.pow(Math.sin(Math.PI*i),t.round);return t.scallop?n*(1-t.scallop*(.5+.5*Math.cos(s*Math.PI*14))):n}function us(t){return t>.17||t<-.32?0:t>.11?Math.sqrt(Math.max(0,.03*.03-(t-.14)**2)):t>-.04?.034:.03*(1-.6*((-.04-t)/.28))}const se={t:0,r:0};function fe(t,e,s){const i=Math.atan2(e,s),n=(i-t.from)/(t.to-t.from),a=ds(t,i,n),o=Math.hypot(e,s);return o>a?!1:(se.t=n,se.r=o/a,!0)}const ps={...gt,density:1.05,speed:1.05,sway:0,spread:0,size:1.25,farthest:.18,farBias:1.7,grip:5,separation:700,trail:1.55,trailFade:.15,flutter:0,glide:2.75,flapRate:1},gs={key:"butterflies",label:"Butterfly",swatch:[50,135,255],defaults:ps,controls:[["Flight",[{key:"flutter",label:"Flutter",min:0,max:3,step:.05,hint:"How much their path zigzags."},{key:"glide",label:"Glide",min:0,max:4,step:.05,hint:"How often they stop flapping and glide with wings held flat."},{key:"flapRate",label:"Flap rate",min:.2,max:3,step:.05,hint:"How fast their wings beat."}]]],area:48e3,scale:1,speed:90,trail:{light:[70,118,226],dark:[96,156,255]},create:t=>({...t,phase:F(0,B),open:1,glide:0,glideUntil:0,flutterX:0,flutterY:0}),enter(t){t.flutterX=0,t.flutterY=0},update(t,e,s){const i=e.tuning,n=e.time,a=e.cruise(t),o=e.begin();e.steer(t,e.heading+t.bias*i.spread,a,i.grip);const r=Math.sqrt(s)*520*cs*i.flutter*(1-.8*t.glide)*(.5+.5*t.depth);t.flutterX+=-t.flutterX*3*s+(Math.random()*2-1)*r,t.flutterY+=-t.flutterY*3*s+(Math.random()*2-1)*r,o.x+=t.flutterX,o.y+=t.flutterY;const h=Math.max(0,-Math.sin(t.phase))*(1-t.glide);o.x+=Math.cos(t.heading)*h*a*1.4,o.y+=Math.sin(t.heading)*h*a*1.4,e.separate(t);const l=e.move(t,s,a*2.2);e.passed(t)&&e.reenter(t),l>12&&e.face(t,s),t.glide<.5&&n>t.glideUntil&&l>a*.5&&Math.random()<ls*i.glide*s&&(t.glideUntil=n+F(.5,1.4)),t.glide+=((n<t.glideUntil?1:0)-t.glide)*Math.min(1,s*6);const c=R(l/(a*2),0,1);t.phase+=s*B*hs*i.flapRate*(.8+.6*c)*(1-.9*t.glide);const d=Math.pow(.5+.5*Math.cos(t.phase),.8);t.open=.1+.9*(d*(1-t.glide)+.96*t.glide)},startle(t,e,s,i,n){const a=i*420*t.depth;t.vx+=e*a,t.vy+=s*a,t.startledUntil=n.time+F(.6,1.2),t.glideUntil=0},draw(t,e){const s=t.span,i=Math.max(.08,t.open),n=e.ink,a={x:t.x,y:t.y,heading:t.heading+.06*Math.sin(t.phase),span:s,depth:t.depth,id:t.id},o=e.cw*.4;e.shape(a,.75,(b,g)=>{const p=Math.abs(g),k=us(b);if(k>0&&p*s<=Math.max(k*s,o))return w(n,...rs,ze),!0;const M=p/i;let y;if(fe(ut,b-me,M))y=0;else if(fe(as,b-os,M))y=1;else return!1;const{t:f,r:m}=se;return m>.86?y===0&&m<.95&&Math.abs(Z(f*5)-.5)<.14?w(n,236,240,255,Ye):w(n,22,28,62,V):m<.08?w(n,26,44,110,V):y===0&&f>.9?w(n,30,50,120,V):w(n,50+70*m,135+60*m,255,wt),!0},{light:.6+.4*t.open,tilt:t.open*3});const r=.012*Math.sin(e.t*3+t.id);for(const b of[-1,1])e.lineBody(a,.16,.012*b,.37+r,(.12+r)*b,e.contrast,s>120?"o":void 0);const h=Math.max(0,-Math.sin(t.phase))*(1-t.glide),l=ut.from+(ut.to-ut.from)*ut.peak,c=me+Math.sin(l)*ut.reach*.95,d=Math.cos(l)*ut.reach*.95*t.open,u={x:0,y:0};for(const b of[-1,1])e.toWorld(a,c,d*b,u),e.shed(u.x,u.y,(.02+.1*h)*t.depth)}},Ot={t:0};function Ke(t,e,s,i,n,a){const o=n-s,r=a-i,h=R(((t-s)*o+(e-i)*r)/(o*o+r*r||1),0,1);return Ot.t=h,Math.hypot(t-s-o*h,e-i-r*h)}function ne(t,e,s,i,n,a){const o=(t-s)/n,r=(e-i)/a;return o*o+r*r<=1}function ie(t,e,s,i,n){const a=t/s,o=e/s,r=Math.floor(a),h=Math.floor(o),l=.25+.5*W(r,h,n),c=.25+.5*W(r,h,n+11),d=i/s*(.6+.6*W(r,h,n+23));return(a-r-l)**2+(o-h-c)**2<d*d}const ms=[14,10,10],fs=[255,252,246],ys={...gt,detail:1.7,fog:.12,density:1.8,sway:0,spread:0,farthest:.25,farBias:.7,grip:3,separation:400,trail:1.2,trailFade:.35,shimmer:.1,sparkle:.03,burst:1,rest:1,legSpeed:1,scare:.55},Ms=[204,82,52],ws=[232,132,92],ye=[140,46,32],Me=[214,92,56],xs=[60,30,30],we=[186,72,44],bs=[.07,-.01,-.08,-.14],vs={key:"crabs",label:"Crab",swatch:[204,82,52],defaults:ys,controls:[["Scuttling",[{key:"burst",label:"Burst length",min:.2,max:4,step:.05,hint:"How long each scuttle lasts."},{key:"rest",label:"Pause length",min:0,max:4,step:.05,hint:"How long they pause between scuttles. 0 means they never stop."},{key:"legSpeed",label:"Leg speed",min:.2,max:3,step:.05,hint:"How fast the legs step."},{key:"scare",label:"Scare",min:0,max:3,step:.05,hint:"How fast and far crabs bolt away when you tap near them."}]]],area:7e4,scale:.8,speed:95,trail:{light:[176,146,104],dark:[206,178,136]},create:t=>({...t,running:!0,until:0,facing:Math.random()<.5?1:-1,gait:F(0,B),alarm:0,fleeDir:0,fleeSpeed:0,fleeFrom:0}),enter(t,e){t.running=!0,t.until=e.time+F(.3,1.2),t.heading=e.course-t.facing*Math.PI/2},update(t,e,s){const i=e.tuning,n=e.time;n>=t.until&&(t.running=!t.running||i.rest<=0,t.until=n+(t.running?F(.5,1.6)*i.burst:F(.3,1.4)*i.rest));const a=e.cruise(t),o=e.heading+t.bias*i.spread,r=n<t.startledUntil,h=r?(n-t.fleeFrom)/(t.startledUntil-t.fleeFrom):1,l=r?t.fleeDir:o;e.begin(),r?e.steer(t,t.fleeDir,Math.max(a,t.fleeSpeed*(1-h*h)),8):e.steer(t,o,t.running?a:0,i.grip*2),e.separate(t);const c=e.move(t,s,r?Math.max(a*2,t.fleeSpeed):a*2);e.passed(t)&&e.reenter(t);const d=r&&Math.abs(dt(t.heading+t.facing*Math.PI/2,l))>Math.PI/2?-t.facing:t.facing,u=l-d*Math.PI/2,b=(r?10:3)*s;t.heading+=Math.max(-b,Math.min(b,dt(t.heading,u))),t.gait+=s*c*i.legSpeed/Math.max(4,t.span*.09),t.alarm=Math.max(0,t.alarm-s*.7)},startle(t,e,s,i,n){const a=n.tuning;a.scare<=0||(t.fleeDir=Math.atan2(s,e)+F(-.35,.35),t.fleeSpeed=n.cruise(t)*(2.5+3*i)*a.scare,t.fleeFrom=n.time,t.startledUntil=n.time+(1+1.5*i)*Math.sqrt(a.scare),t.vx=Math.cos(t.fleeDir)*t.fleeSpeed,t.vy=Math.sin(t.fleeDir)*t.fleeSpeed,t.running=!0,t.until=t.startledUntil+F(.3,1),t.alarm=1)},draw(t,e){const s=t.span,i=e.ink,n={x:t.x,y:t.y,heading:t.heading,span:s,depth:t.depth,id:t.id},a={x:0,y:0};for(const h of[-1,1])bs.forEach((l,c)=>{const d=t.gait+c*Math.PI*.5+(h>0?Math.PI:0),u=Math.max(0,Math.sin(d)),b=.04*Math.cos(d),g=(c-1.5)*.06,p=l+g*.6,k=(.36-.03*u)*h,M=l+g*1.4+b,y=(.52+.03*Math.cos(d)-.06*u)*h;e.lineBody(n,l,.22*h,p,k,we),e.lineBody(n,p,k,M,y,we),u<.05&&Math.cos(d)>.9&&(e.toWorld(n,M,y,a),e.shed(a.x,a.y,.12*t.depth))});const o=t.alarm;e.shape(n,.62,(h,l)=>{const c=Math.abs(l),d=Math.abs(h/.17),u=c/.27,b=h>.06?.06*(.5+.5*Math.cos(u*Math.PI*7)):0;if(Math.pow(d,2.2)+Math.pow(u,2.4)<=1-b)return ie(h,l,.05,.012,t.id)?w(i,...ye,V):Math.abs(c-.08)<.01&&h>-.08&&h<.05?w(i,...ye,V,"|"):ne(h,c,.01,0,.1,.13)?w(i,...ws):w(i,...Ms);const g=.26+.07*o,p=.25+.05*o;if(Ke(h,c,.12,.17,g,p)<.034)return w(i,...Me,xt);const k=.34+.08*o,M=.19+.04*o,y=1+.15*o,f=.55,m=((h-k)*Math.cos(f)-(c-M)*Math.sin(f))/y,E=((h-k)*Math.sin(f)+(c-M)*Math.cos(f))/y;if((m/.09)**2+(E/.055)**2<=1){const x=.15+.55*o;return m>.02&&Math.abs(E)<x*(m-.02)?!1:m>.06?w(i,...xs,V):w(i,...Me,xt)}return!1});const r=Math.min(.14,Math.max(.06,e.cw*.55/s));for(const h of[-1,1])e.toWorld(n,.2,r*h,a),e.spot(a.x,a.y,"●",fs,ms,t.depth)}},Ss={...gt,detail:1.7,density:.8,speed:1.5,sway:0,spread:0,farthest:.35,farBias:1.3,grip:3,separation:150,trail:0,shimmer:.1,sparkle:.04,wingbeat:1,glide:1,foldFlap:!1},lt=.045,xe=.25,be=.5,ft=[236,238,242],ve=[32,32,38],ks=[78,78,92],Es=[226,36,36],Is=[14,12,16],As=[255,252,246],Ls=[196,196,150],Fs=[60,60,66],yt={x:0,y:0},Rt={s:0,q:0};function Ts(t,e){if(e<lt||e>be)return!1;const s=(e-lt)/(be-lt),i=.12+.03*s-.09*s*s;let n=(-.075+.03*s)*1.2;s<.78&&(n+=.012*(.5+.5*Math.cos(s*B*9)));const a=s>.72?nt(n,i-.015,Math.pow((s-.72)/.28,1.4)):n;if(t>i||t<a)return!1;const o=(t-a)/(i-a);return s>.78&&o<.92&&Z(o*6)<.24?!1:(Rt.s=s,Rt.q=o,!0)}const Y={arm:1,hand:1,sweep:0,lift:0},Wt=.6,Se=.85,ke=-.6;function Hs(t){const e=Math.pow(.5+.5*Math.cos(t.phase),.8),s=Math.max(.12,.25+.75*(e*(1-t.glide)+t.glide));Y.arm=s,Y.hand=s,Y.sweep=0,Y.lift=0}function Ps(t){const e=Z(t.phase/B),s=r=>.5-.5*Math.cos(Math.PI*r);let i,n,a;if(e<Wt){const r=e/Wt;i=nt(Se,ke,s(r)),n=-.12*Math.sin(Math.PI*r),a=0,Y.lift=Math.sin(Math.PI*r)}else{const r=(e-Wt)/(1-Wt);i=nt(ke,Se,s(r)),n=1.05*Math.sin(Math.PI*r),a=.45*Math.sin(Math.PI*r),Y.lift=0}const o=t.glide;i=nt(i,.1,o),Y.sweep=nt(n,0,o),Y.arm=Math.cos(i),Y.hand=Math.max(.2,Math.cos(i+Math.sign(i||1)*a*(1-o))),Y.lift*=1-o}const Lt={u:0,v:0};function Os(t,e){const s=lt+(xe-lt)*Y.arm,i=.03,n=t-i,a=e-s,o=Math.cos(Y.sweep),r=Math.sin(Y.sweep),h=-n*r+a*o;return e<=s||h<0?(Lt.u=t,Lt.v=lt+(e-lt)/Y.arm):(Lt.u=i+n*o+a*r,Lt.v=xe+h/Y.hand),Lt}const Rs={key:"cranes",label:"Crane",swatch:[214,220,238],defaults:Ss,controls:[["Flight",[{key:"wingbeat",label:"Wingbeat",min:.3,max:2.5,step:.05,hint:"How fast they flap."},{key:"glide",label:"Glide",min:0,max:4,step:.05,hint:"How often they stop flapping and glide."},{key:"foldFlap",label:"Folding flap",toggle:!0,hint:"Off: the wings open and close evenly from the body. On: a slow downstroke and a quick upstroke that folds the wings back at the wrist."}]]],area:55e3,scale:1.45,speed:85,trail:{light:[150,152,170],dark:[200,204,226]},create:t=>({...t,phase:F(0,B),pace:.8+.4*W(t.id,5,9),glide:0,glideUntil:0}),update(t,e,s){const i=e.tuning,n=e.time,a=e.cruise(t),o=e.heading+t.bias*i.spread;e.begin(),e.steer(t,o,a,i.grip),e.separate(t,i.separation,.45),e.move(t,s,a*1.6),e.passed(t)&&e.reenter(t),e.face(t,s,2,o),t.glide<.5&&n>t.glideUntil&&Math.random()<.25*i.glide*s&&(t.glideUntil=n+F(1,2.5)),t.glide+=((n<t.glideUntil?1:0)-t.glide)*Math.min(1,s*3),t.phase+=s*B*1.25*i.wingbeat*t.pace*(1-.92*t.glide)},draw(t,e,s){s.tuning.foldFlap?Ps(t):Hs(t);const i=t.span*(1+.025*Y.lift),n=e.ink,a={x:t.x,y:t.y,heading:t.heading,span:i,depth:t.depth,id:t.id},o=Math.max(.018,e.cw*.45/i),r=Math.max(.032,e.cw*.6/i);for(const h of[-1,1])e.lineBody(a,-.2,.014*h,-.62,.022*h,Fs);if(e.lineBody(a,.47,0,.6,0,Ls),e.shape(a,.66,(h,l)=>{const c=Math.abs(l);if(Math.hypot(h-.44,c)<r)return w(n,...ve,V);if(h>.12&&h<.43&&c<o)return h>.28?w(n,...ks,V):w(n,...ft);if(ne(h,c,-.19,0,.08,.045+.4*Math.max(0,-.12-h)**1.2))return w(n,...ft);if(ne(h,c,0,0,.16,.055))return w(n,...ft);if(c<=lt)return!1;const{u:d,v:u}=Os(h,c);if(!Ts(d,u))return!1;if(Rt.q<.42&&Rt.s<.7)return w(n,...ve,V);const b=.9+.1*Rt.q;return w(n,ft[0]*b,ft[1]*b,ft[2]*b,xt)},{light:.82+.18*Y.arm}),e.toWorld(a,.445,0,yt),e.spot(yt.x,yt.y,"@",[255,214,200],Es,t.depth),.064*i>=e.cw*1.2){const h=Math.max(.032,e.cw/i);for(const l of[-1,1])e.toWorld(a,.44,h*l,yt),e.spot(yt.x,yt.y,"●",As,Is,t.depth)}}},Ft=6,Ee={light:{background:[246,243,236],grid:[30,34,60,.07],trailAlpha:.7,ink:[42,42,59]},dark:{background:[6,7,12],grid:[255,255,255,.055],trailAlpha:.85,ink:[150,160,200]}},Ie=".:;+=*%#",Cs="#%@",Ds="o*",$s="8#@",Ns=".:+*",Bs=":;",Ws=".',`",Mt=[[255,255,255],[228,246,255],[200,244,255]],_MtP=Mt.map(c=>c[0]<<16|c[1]<<8|c[2]),_s=0,rt=1,_t=2,Kt=[.25,.3,.75,.3,.25,.72,.75,.72];function Ae(t){const o=new Float32Array(9),w=window.__gardenWasm;if(w&&w.rust_compute_hue_matrix){w.rust_compute_hue_matrix(t,o);return o}const e=Math.cos(t*Math.PI/180),s=Math.sin(t*Math.PI/180);o[0]=.213+e*.787-s*.213;o[1]=.715-e*.715-s*.715;o[2]=.072-e*.072+s*.928;o[3]=.213-e*.213+s*.143;o[4]=.715+e*.285+s*.14;o[5]=.072-e*.072-s*.283;o[6]=.213-e*.213-s*.787;o[7]=.715-e*.715+s*.715;o[8]=.072+e*.928+s*.072;return o}function Us(t,e,s,i,n,a,o="rgba(30,34,60,0.07)"){t.setTransform(1,0,0,1,0,0),t.strokeStyle=o,t.lineWidth=1,t.beginPath();for(let r=0;r<=Math.ceil(e/i);r++){const h=Math.round(r*i*a)+.5;t.moveTo(h,0),t.lineTo(h,s*a)}for(let r=0;r<=Math.ceil(s/n);r++){const h=Math.round(r*n*a)+.5;t.moveTo(0,h),t.lineTo(e*a,h)}t.stroke()}const Xt=(t,e,s)=>`rgb(${R(Math.round(t),0,255)},${R(Math.round(e),0,255)},${R(Math.round(s),0,255)})`,Tt=(t,e,s)=>R(Math.round(t),0,255)<<16|R(Math.round(e),0,255)<<8|R(Math.round(s),0,255);function ae(t){let e=t%Math.PI;return e<0&&(e+=Math.PI),e<Math.PI/8||e>=7*Math.PI/8?"-":e<3*Math.PI/8?"\\":e<5*Math.PI/8?"|":"/"}class Gs{constructor(e){S(this,"ink",{r:0,g:0,b:0,kind:0,glyphs:null,au:0,av:0});S(this,"t",0);S(this,"theme","light");S(this,"a",{x:0,y:0});S(this,"b",{x:0,y:0});this.r=e}get cw(){return this.r.cw}get ch(){return this.r.ch}get cols(){return this.r.cols}get rows(){return this.r.rows}get contrast(){return this.r.palette.ink}toWorld(e,s,i,n){const a=Math.cos(e.heading),o=Math.sin(e.heading);return n.x=e.x+(s*a-i*o)*e.span,n.y=e.y+(s*o+i*a)*e.span,n}fogFor(e){return(1-e)*this.r.tuning.fog}shape(e,s,i,n={}){this.r.shape(e,s,i,n)}line(e,s,i,n,a,o,r,h=this.fogFor(o)){this.r.line(e,s,i,n,a,h,r)}lineBody(e,s,i,n,a,o,r){const h=this.toWorld(e,s,i,this.a),l=this.toWorld(e,n,a,this.b);this.r.line(h.x,h.y,l.x,l.y,o,this.fogFor(e.depth),r)}dot(e,s,i,n,a,o=this.fogFor(a)){this.r.dot(e,s,i,n,o)}spot(e,s,i,n,a,o){this.r.spot(e,s,i,n,a,this.fogFor(o))}shed(e,s,i){this.r.shed(e,s,i)}cellIndex(e,s){return this.r.cellIndex(e,s)}}class qs{constructor(e,s){S(this,"cw",12);S(this,"ch",18);S(this,"cols",0);S(this,"rows",0);S(this,"palette",Ee.light);S(this,"pen",new Gs(this));S(this,"ctx",null);S(this,"gl",null);S(this,"bg",null);S(this,"dpr",1);S(this,"width",0);S(this,"height",0);S(this,"fontFamily","ui-monospace, Menlo, monospace");S(this,"theme","light");S(this,"animal",null);S(this,"energy",new Float32Array(0));S(this,"energyTmp",new Float32Array(0));S(this,"trailStyles",[]);S(this,"trailColor",[150,160,200]);S(this,"hue",Ae(0));S(this,"hueOn",!1);S(this,"cellFlag",new Uint8Array(0));S(this,"cellFill",new Uint32Array(0));S(this,"cellColor",new Uint32Array(0));S(this,"cellGlyph",new Uint16Array(0));S(this,"wasmGrid",null);S(this,"_wasmBuf",null);S(this,"_texCells",null);S(this,"_texFills",null);this.canvas=e,this.tuning=s;const g=window.__gardenWasm;if(g&&g.GardenGrid){this.wasmGrid=new g.GardenGrid(0,0)}const gl=this.wasmGrid?e.getContext("webgl2",{antialias:!1,alpha:!1,premultipliedAlpha:!1}):null;if(gl){this.gl=gl,this._initWebGL(),console.info("[ASCII Garden] WebGL2 + zero-copy Rust/WASM renderer active")}else{const i=e.getContext("2d",{alpha:!1});if(!i)throw new Error("2D canvas unavailable");this.ctx=i,this.bg=document.createElement("canvas")}this.setTheme("light")}
_syncWasmViews(){if(!this.wasmGrid)return;const mem=window.__gardenWasm.memory.buffer,len=this.cols*this.rows;this._wasmBuf=mem;if(len===0){this.energy=new Float32Array(0);this.energyTmp=new Float32Array(0);this.cellFlag=new Uint8Array(0);this.cellFill=new Uint32Array(0);this.cellColor=new Uint32Array(0);this.cellGlyph=new Uint16Array(0);this._texCells=new Uint8Array(0);this._texFills=new Uint8Array(0);return}const g=this.wasmGrid;this.energy=new Float32Array(mem,g.energy_ptr(),len);this.energyTmp=new Float32Array(mem,g.energy_tmp_ptr(),len);this.cellFlag=new Uint8Array(mem,g.cell_flag_ptr(),len);this.cellFill=new Uint32Array(mem,g.cell_fill_ptr(),len);this.cellColor=new Uint32Array(mem,g.cell_color_ptr(),len);this.cellGlyph=new Uint16Array(mem,g.cell_glyph_ptr(),len);this._texCells=new Uint8Array(mem,g.tex_cells_ptr(),len*4);this._texFills=new Uint8Array(mem,g.tex_fills_ptr(),len*4)}
_initWebGL(){const gl=this.gl;const comp=(t,src)=>{const sh=gl.createShader(t);gl.shaderSource(sh,src);gl.compileShader(sh);if(!gl.getShaderParameter(sh,gl.COMPILE_STATUS))throw new Error(gl.getShaderInfoLog(sh));return sh};const vs=`#version 300 es
precision highp float;
void main(){vec2 p=vec2(float((gl_VertexID&1)*4)-1.0,float((gl_VertexID>>1)*4)-1.0);gl_Position=vec4(p,0.0,1.0);}`;
const fs=`#version 300 es
precision highp float;
uniform sampler2D uCells;
uniform sampler2D uFills;
uniform sampler2D uAtlas;
uniform vec2 uRes;
uniform vec2 uGrid;
uniform vec2 uCellPx;
uniform float uDpr;
uniform float uNumGlyphs;
uniform vec3 uBg;
uniform vec4 uGridCol;
uniform vec3 uTrailCol;
uniform vec2 uTrailGeom;
out vec4 fragColor;
void main(){
  vec2 fragPx=vec2(floor(gl_FragCoord.x),floor(uRes.y-gl_FragCoord.y));
  vec2 cellIdx=floor((fragPx+0.01)/uCellPx);
  vec2 pxInCell=fragPx-cellIdx*uCellPx;
  vec2 cellFrac=(pxInCell+0.5)/uCellPx;
  vec3 col=uBg;
  if(pxInCell.x<0.5||pxInCell.y<0.5){col=mix(col,uGridCol.rgb,uGridCol.a);}
  vec2 cellUv=(cellIdx+0.5)/uGrid;
  vec4 fill=texture(uFills,cellUv);
  if(fill.a>0.8){
    if(pxInCell.x>=0.5&&pxInCell.y>=0.5){col=fill.rgb;}
  }else if(fill.a>0.3){
    float p=(fill.g>0.5?uTrailGeom.x+1.0:uTrailGeom.x)*uDpr;
    vec2 center=floor(uCellPx*vec2(0.5,0.6))+0.5;
    vec2 halfP=vec2(p*0.5);
    if(abs((pxInCell.x+0.5)-center.x)<=halfP.x&&abs((pxInCell.y+0.5)-center.y)<=halfP.y){
      col=mix(col,uTrailCol,fill.r);
    }
  }
  vec4 cell=texture(uCells,cellUv);
  float gi1=floor(cell.r*255.0+0.5);
  if(gi1>0.5){
    float gi=gi1-1.0;
    float a=texture(uAtlas,vec2((gi+cellFrac.x)/uNumGlyphs,cellFrac.y)).r;
    col=mix(col,cell.gba,a);
  }
  fragColor=vec4(col,1.0);
}`;
const prog=gl.createProgram();gl.attachShader(prog,comp(gl.VERTEX_SHADER,vs));gl.attachShader(prog,comp(gl.FRAGMENT_SHADER,fs));gl.linkProgram(prog);if(!gl.getProgramParameter(prog,gl.LINK_STATUS))throw new Error(gl.getProgramInfoLog(prog));this._glProg=prog;this._glVao=gl.createVertexArray();gl.bindVertexArray(this._glVao);gl.pixelStorei(gl.UNPACK_ALIGNMENT,1);const mkTex=()=>{const t=gl.createTexture();gl.bindTexture(gl.TEXTURE_2D,t);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.NEAREST);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.NEAREST);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);return t};this._texCellsGl=mkTex();this._texFillsGl=mkTex();this._texAtlasGl=mkTex();gl.useProgram(prog);this._glActiveProg=prog;gl.uniform1i(gl.getUniformLocation(prog,"uCells"),0);gl.uniform1i(gl.getUniformLocation(prog,"uFills"),1);gl.uniform1i(gl.getUniformLocation(prog,"uAtlas"),2);gl.uniform1f(gl.getUniformLocation(prog,"uNumGlyphs"),100);this._uRes=gl.getUniformLocation(prog,"uRes");this._uGrid=gl.getUniformLocation(prog,"uGrid");this._uCellPx=gl.getUniformLocation(prog,"uCellPx");this._uDpr=gl.getUniformLocation(prog,"uDpr");this._uBg=gl.getUniformLocation(prog,"uBg");this._uGridCol=gl.getUniformLocation(prog,"uGridCol");this._uTrailCol=gl.getUniformLocation(prog,"uTrailCol");this._uTrailGeom=gl.getUniformLocation(prog,"uTrailGeom");this._atlasKey="";this._glState={vpW:-1,vpH:-1,resW:-1,resH:-1,cols:-1,rows:-1,cellPxW:-1,cellPxH:-1,dpr:-1,trailW:-1,bgR:-1,bgG:-1,bgB:-1,gridR:-1,gridG:-1,gridB:-1,gridA:-1,tcR:-1,tcG:-1,tcB:-1};this._glActiveUnit=-1;this._glTex0=null;this._glTex1=null;this._glTex2=null}
_buildAtlas(){if(!this.gl||this.cw<=0||this.ch<=0)return;const cwPx=this.cellPhysW||Math.max(1,Math.round(this.cw*this.dpr)),chPx=this.cellPhysH||Math.max(1,Math.round(this.ch*this.dpr)),key=cwPx+"_"+chPx+"_"+this.dpr+"_"+this.fontFamily;if(this._atlasKey===key)return;this._atlasKey=key;const num=100,w=num*cwPx,h=chPx,cv=document.createElement("canvas");cv.width=w;cv.height=h;const cx=cv.getContext("2d");cx.font=`600 ${Math.round(chPx*.74)}px ${this.fontFamily}`;cx.textAlign="center";cx.textBaseline="middle";cx.fillStyle="#fff";const extra=[176,167,183,8226,9679];for(let i=0;i<95;i++)cx.fillText(String.fromCharCode(32+i),i*cwPx+cwPx/2,chPx/2+this.dpr);for(let i=0;i<extra.length;i++)cx.fillText(String.fromCharCode(extra[i]),(95+i)*cwPx+cwPx/2,chPx/2+this.dpr);const img=cx.getImageData(0,0,w,h).data,alpha=new Uint8Array(w*h);for(let i=0;i<w*h;i++)alpha[i]=img[i*4+3];const gl=this.gl;if(this._glActiveUnit!==2){gl.activeTexture(gl.TEXTURE2);this._glActiveUnit=2}if(this._glTex2!==this._texAtlasGl){gl.bindTexture(gl.TEXTURE_2D,this._texAtlasGl);this._glTex2=this._texAtlasGl}gl.texImage2D(gl.TEXTURE_2D,0,gl.R8,w,h,0,gl.RED,gl.UNSIGNED_BYTE,alpha)}
setFontFamily(e){e&&(this.fontFamily=e,this._buildAtlas())}
setTheme(e){this.theme=e,this.pen.theme=e,this.palette=Ee[e],this.restyle()}
setAnimal(e,s){this.animal=e,this.tuning=s,this.wasmGrid?this.wasmGrid.clear_energy():this.energy.fill(0),this.restyle()}
restyle(){var o;const e=this.palette,s=((o=this.animal)==null?void 0:o.trail[this.theme])??e.ink;this.hue=Ae(this.tuning.hueShift),this.hueOn=this.tuning.hueShift%360!==0;const[i,n,a]=this.turn(s[0],s[1],s[2]);this.trailColor=[i,n,a];this.trailStyles=[];for(let r=0;r<Ft;r++)this.trailStyles.push(`rgba(${i},${n},${a},${(e.trailAlpha*(r+1)/Ft).toFixed(3)})`);this.paintBackground()}
turn(e,s,i){if(!this.hueOn)return[e,s,i];const n=this.hue;return[n[0]*e+n[1]*s+n[2]*i,n[3]*e+n[4]*s+n[5]*i,n[6]*e+n[7]*s+n[8]*i]}
fade(e,s,i,n){const bg=this.palette.background;return Tt(e+(bg[0]-e)*n,s+(bg[1]-s)*n,i+(bg[2]-i)*n)}
resize(e,s,i){const n=this.cols,a=this.rows;this.width=e,this.height=s,this.dpr=i;const physW=Math.max(5,Math.round(R(e/124/this.tuning.detail,5,24)*i)),physH=Math.max(7,Math.round(physW*1.45));this.cellPhysW=physW,this.cellPhysH=physH,this.cw=physW/i,this.ch=physH/i;const wPx=Math.round(e*i),hPx=Math.round(s*i);if(this.canvas.width!==wPx)this.canvas.width=wPx;if(this.canvas.height!==hPx)this.canvas.height=hPx;this.cols=Math.ceil(wPx/physW),this.rows=Math.ceil(hPx/physH);if(this.bg){if(this.bg.width!==wPx)this.bg.width=wPx;if(this.bg.height!==hPx)this.bg.height=hPx}if(this.cols!==n||this.rows!==a){if(this.wasmGrid){this.wasmGrid.resize(this.cols,this.rows),this._syncWasmViews();if(this.gl){const gl=this.gl;if(this._glActiveUnit!==0){gl.activeTexture(gl.TEXTURE0);this._glActiveUnit=0}if(this._glTex0!==this._texCellsGl){gl.bindTexture(gl.TEXTURE_2D,this._texCellsGl);this._glTex0=this._texCellsGl}gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA8,this.cols,this.rows,0,gl.RGBA,gl.UNSIGNED_BYTE,null);if(this._glActiveUnit!==1){gl.activeTexture(gl.TEXTURE1);this._glActiveUnit=1}if(this._glTex1!==this._texFillsGl){gl.bindTexture(gl.TEXTURE_2D,this._texFillsGl);this._glTex1=this._texFillsGl}gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA8,this.cols,this.rows,0,gl.RGBA,gl.UNSIGNED_BYTE,null)}}else{const o=this.cols*this.rows;this.energy=new Float32Array(o),this.energyTmp=new Float32Array(o),this.cellFlag=new Uint8Array(o),this.cellFill=new Uint32Array(o),this.cellColor=new Uint32Array(o),this.cellGlyph=new Uint16Array(o)}}this._buildAtlas(),this.paintBackground()}
paintBackground(){if(this.gl){const gl=this.gl,bg=this.palette.background,[r,h,l,c]=this.palette.grid,tc=this.trailColor,st=this._glState;if(this._glActiveProg!==this._glProg){gl.useProgram(this._glProg);this._glActiveProg=this._glProg}const bgR=bg[0]/255,bgG=bg[1]/255,bgB=bg[2]/255;if(st.bgR!==bgR||st.bgG!==bgG||st.bgB!==bgB){st.bgR=bgR;st.bgG=bgG;st.bgB=bgB;gl.uniform3f(this._uBg,bgR,bgG,bgB)}const gR=r/255,gG=h/255,gB=l/255,gA=c*this.tuning.grid;if(st.gridR!==gR||st.gridG!==gG||st.gridB!==gB||st.gridA!==gA){st.gridR=gR;st.gridG=gG;st.gridB=gB;st.gridA=gA;gl.uniform4f(this._uGridCol,gR,gG,gB,gA)}const tcR=tc[0]/255,tcG=tc[1]/255,tcB=tc[2]/255;if(st.tcR!==tcR||st.tcG!==tcG||st.tcB!==tcB){st.tcR=tcR;st.tcG=tcG;st.tcB=tcB;gl.uniform3f(this._uTrailCol,tcR,tcG,tcB)}return}const e=this.bg&&this.bg.getContext("2d");if(!e)return;const{width:s,height:i,dpr:n,cw:a,ch:o}=this;e.setTransform(n,0,0,n,0,0),e.fillStyle=Xt(...this.palette.background),e.fillRect(0,0,s,i);const[r,h,l,c]=this.palette.grid;Us(e,s,i,a,o,n,`rgba(${r},${h},${l},${(c*this.tuning.grid).toFixed(3)})`)}
render(e,s){const{dpr:n,cols:a,rows:rw,cw:cw,ch:o}=this;if(a===0||rw===0)return;if(e._wasmSim&&this.wasmGrid){e._syncTuning();const dark=this.theme==="dark";e._themeDark=dark;if(e._lastThemeDark!==dark){e._lastThemeDark=dark;e._wasmSim.set_theme(dark)}e._wasmSim.render_into_grid(this.wasmGrid,s,cw,o,e.time,cw,o,!!this.gl);if(window.__gardenWasm.memory.buffer!==this._wasmBuf)this._syncWasmViews()}else{if(this.wasmGrid&&window.__gardenWasm.memory.buffer!==this._wasmBuf)this._syncWasmViews();this.pen.t=e.time;for(const h of e.events)this.stamp(h.x,h.y,h.radius,h.amount);e.events.length=0,this.diffuse(s);this.wasmGrid?this.wasmGrid.clear_flags():this.cellFlag.fill(_s);const r=e.animal;if(r.drawAll)r.drawAll(e,this.pen);else if(r.draw)for(const h of e.creatures)r.draw(h,this.pen,e);if(this.wasmGrid&&window.__gardenWasm.memory.buffer!==this._wasmBuf)this._syncWasmViews();if(this.gl)this.wasmGrid.pack_webgl(e.time,this.palette.trailAlpha)}if(this.gl){const gl=this.gl,st=this._glState,wPx=this.canvas.width,hPx=this.canvas.height,cwPx=this.cellPhysW||Math.round(cw*n),chPx=this.cellPhysH||Math.round(o*n),tw=Math.max(2,Math.round(cw*.19));if(st.vpW!==wPx||st.vpH!==hPx){st.vpW=wPx;st.vpH=hPx;gl.viewport(0,0,wPx,hPx)}if(this._glActiveProg!==this._glProg){gl.useProgram(this._glProg);this._glActiveProg=this._glProg}if(st.resW!==wPx||st.resH!==hPx){st.resW=wPx;st.resH=hPx;gl.uniform2f(this._uRes,wPx,hPx)}if(st.cols!==a||st.rows!==rw){st.cols=a;st.rows=rw;gl.uniform2f(this._uGrid,a,rw)}if(st.cellPxW!==cwPx||st.cellPxH!==chPx){st.cellPxW=cwPx;st.cellPxH=chPx;gl.uniform2f(this._uCellPx,cwPx,chPx)}if(st.dpr!==n){st.dpr=n;gl.uniform1f(this._uDpr,n)}if(st.trailW!==tw){st.trailW=tw;gl.uniform2f(this._uTrailGeom,tw,0)}if(this._glActiveUnit!==0){gl.activeTexture(gl.TEXTURE0);this._glActiveUnit=0}if(this._glTex0!==this._texCellsGl){gl.bindTexture(gl.TEXTURE_2D,this._texCellsGl);this._glTex0=this._texCellsGl}gl.texSubImage2D(gl.TEXTURE_2D,0,0,0,a,rw,gl.RGBA,gl.UNSIGNED_BYTE,this._texCells);if(this._glActiveUnit!==1){gl.activeTexture(gl.TEXTURE1);this._glActiveUnit=1}if(this._glTex1!==this._texFillsGl){gl.bindTexture(gl.TEXTURE_2D,this._texFillsGl);this._glTex1=this._texFillsGl}gl.texSubImage2D(gl.TEXTURE_2D,0,0,0,a,rw,gl.RGBA,gl.UNSIGNED_BYTE,this._texFills);if(this._glTex2!==this._texAtlasGl){gl.activeTexture(gl.TEXTURE2);this._glActiveUnit=2;gl.bindTexture(gl.TEXTURE_2D,this._texAtlasGl);this._glTex2=this._texAtlasGl}gl.drawArrays(gl.TRIANGLES,0,3);return}const i=this.ctx;i.setTransform(1,0,0,1,0,0),i.drawImage(this.bg,0,0),i.setTransform(n,0,0,n,0,0),this.drawTrail(e.time),i.font=`600 ${Math.round(o*.74)}px ${this.fontFamily}`,i.textAlign="center",i.textBaseline="middle",this.drawCells()}
cellIndex(e,s){const i=Math.floor(e/this.cw),n=Math.floor(s/this.ch);return i<0||n<0||i>=this.cols||n>=this.rows?-1:n*this.cols+i}
shed(e,s,i){if(this.wasmGrid){this.wasmGrid.shed(e,s,i,this.cw,this.ch,this.tuning.trail);return}const n=this.cellIndex(e,s);n>=0&&(this.energy[n]=Math.min(1.6,this.energy[n]+i*this.tuning.trail))}
stamp(e,s,i,n){if(this.wasmGrid){this.wasmGrid.stamp(e,s,i,n,this.cw,this.ch);return}const a=this.energy,o=Math.floor(e/this.cw),r=Math.floor(s/this.ch);for(let h=r-i;h<=r+i;h++)for(let l=o-i;l<=o+i;l++){if(l<0||h<0||l>=this.cols||h>=this.rows)continue;const c=Math.hypot(l-o,(h-r)*1.4);if(c>i+.5)continue;const d=h*this.cols+l;a[d]=Math.min(1.6,a[d]+n*(1-c/(i+1)))}}
diffuse(e){if(this.wasmGrid){this.wasmGrid.diffuse(e,this.tuning.trailFade);return}const{cols:s,rows:i,energy:n,energyTmp:a}=this,o=Math.exp(-e*this.tuning.trailFade);for(let r=0;r<i;r++)for(let h=0;h<s;h++){const l=r*s+h,c=h>0?n[l-1]:n[l],d=h<s-1?n[l+1]:n[l],u=r>0?n[l-s]:n[l],b=r<i-1?n[l+s]:n[l];a[l]=(n[l]*4+c+d+u+b)*.125*o}this.energy=a,this.energyTmp=n}
drawTrail(e){const{ctx:s,cols:i,cw:n,ch:a,energy:o,cellFlag:r}=this,h=Math.max(2,Math.round(n*.19));for(let l=0;l<Ft;l++){s.fillStyle=this.trailStyles[l];for(let c=0;c<o.length;c++){const d=o[c];if(d<.12||r[c]===rt)continue;const u=c%i,b=c/i|0,g=.75+.25*Math.sin(e*5+W(u,b,3)*40);if(R(Math.floor(d*g*4*Ft)-1,0,Ft-1)!==l)continue;const p=d>.6?h+1:h;s.fillRect(Math.round(u*n+n*.5-p/2),Math.round(b*a+a*.6-p/2),p,p)}}}
probe(e,s,i,n,a,o){const r=this.pen.ink,h=a-s.x,l=o-s.y,c=(h*i+l*n)/s.span,d=(l*i-h*n)/s.span;return r.glyphs=null,r.au=c,r.av=d,e(c,d,a,o)}shape(e,s,i,{light:n=1,tilt:a=0,fog:o=(1-e.depth)*this.tuning.fog}){const{cellFlag:r,cellFill:h,cellColor:l,cellGlyph:c,cw:d,ch:u,cols:b,rows:g}=this,p=this.pen.ink,k=this.pen.t,{shimmer:M,sparkle:y}=this.tuning,f=e.span,m=Math.cos(e.heading),E=Math.sin(e.heading),x=s*f,v=Math.max(0,Math.floor((e.x-x)/d)),L=Math.min(b-1,Math.floor((e.x+x)/d)),C=Math.max(0,Math.floor((e.y-x)/u)),D=Math.min(g-1,Math.floor((e.y+x)/u)),hOn=this.hueOn,hm=this.hue;for(let N=C;N<=D;N++)for(let J=v;J<=L;J++){const A=J*d,_=N*u,U=this.probe(i,e,m,E,A+d/2,_+u/2);let I=U?1:0,T=p.r,O=p.g,H=p.b;const P=p.kind,z=p.glyphs,Q=p.au,at=p.av;for(let st=0;st<Kt.length;st+=2)this.probe(i,e,m,E,A+Kt[st]*d,_+Kt[st+1]*u)&&(I===0&&(T=p.r,O=p.g,H=p.b),I++);if(I===0)continue;const it=I/5,$=N*b+J,ot=U&&it>=.6;if(!ot&&r[$]===rt)continue;if(hOn){const r0=hm[0]*T+hm[1]*O+hm[2]*H,g0=hm[3]*T+hm[4]*O+hm[5]*H,b0=hm[6]*T+hm[7]*O+hm[8]*H;T=r0;O=g0;H=b0;}let $t=n*(1+(W(J,N,Math.floor(k*6))-.5)*.06);ot&&P===wt&&($t*=1-.4*M+M*Math.sin(k*2.2+Q*9+at*6+a+e.heading*2)),T*=$t,O*=$t,H*=$t;const et=W(Math.round(Q*f/(d*.9)),Math.round(at*f/(d*.9)),e.id)*4294967295>>>0;if(!ot){const st=it>=.5?Bs:Ws;r[$]=_t,l[$]=this.fade(T,O,H,Math.min(1,o+.55-.45*it)),c[$]=st.charCodeAt((et>>>8)%st.length);continue}if(P===pt){if(r[$]===rt)continue;const st=(.3*T+.59*O+.11*H)/255,mt=z??Ns;r[$]=_t,l[$]=this.fade(T,O,H,o),c[$]=mt.charCodeAt(z?(et>>>8)%mt.length:R(Math.floor(st*mt.length),0,mt.length-1));continue}r[$]=rt;const qt=W(et,Math.floor(k*2.4+et%997/97),7);let K,bt,vt,St;if(P===Dt){h[$]=this.fade(T,O,H,Math.min(1,.62+o*.38)),K=z??Ie,l[$]=qt<y?_MtP[et%_MtP.length]:this.fade(T,O,H,o),c[$]=K.charCodeAt((et>>>8)%K.length);continue}if(P===X){h[$]=this.fade(T*.58,O*.58,H*.58,o),K=z??".:*",l[$]=qt<y?_MtP[et%_MtP.length]:this.fade(Math.min(255,T*1.05+50),Math.min(255,O*1.05+50),Math.min(255,H*1.05+50),o),c[$]=K.charCodeAt((et>>>8)%K.length);continue}const Nt=this.fade(T,O,H,o);h[$]=Nt;const kt=Nt>>>16,Et=Nt>>>8&255,It=Nt&255;if(P===ze){K=z??$s;bt=kt*1.6+44;vt=Et*1.6+40;St=It*1.6+36}else if(P===V){K=z??Cs;bt=kt*1.7+34;vt=Et*1.7+30;St=It*1.7+30}else if(P===Ye){K=z??Ds;bt=kt*.4;vt=Et*.4;St=It*.4}else{K=z??Ie;bt=kt*.42;vt=Et*.42;St=It*.42}let Yt;if(z||P!==xt&&P!==wt)Yt=K.charCodeAt((et>>>8)%K.length);else{const st=(.3*kt+.59*Et+.11*It)/255,mt=(et>>>4)%3-1;Yt=K.charCodeAt(R(Math.floor((1-st)*(K.length-.01))+mt,0,K.length-1))}c[$]=Yt;const je=P===wt?y:P===xt?y/3:0;l[$]=qt<je?_MtP[et%_MtP.length]:Tt(bt,vt,St)}}line(e,s,i,n,a,o,r){const{cellFlag:h,cellColor:l,cellGlyph:c,cw:d}=this;let u=a[0],b=a[1],g=a[2];if(this.hueOn){const hm=this.hue;u=hm[0]*a[0]+hm[1]*a[1]+hm[2]*a[2];b=hm[3]*a[0]+hm[4]*a[1]+hm[5]*a[2];g=hm[6]*a[0]+hm[7]*a[1]+hm[8]*a[2];}const p=this.fade(u,b,g,o),k=ae(Math.atan2(n-s,i-e)).charCodeAt(0),M=Math.max(1,Math.ceil(Math.hypot(i-e,n-s)/(d*.5)));let y=-1;for(let f=1;f<=M;f++){const m=this.cellIndex(e+(i-e)*f/M,s+(n-s)*f/M);m<0||h[m]===rt||(h[m]=_t,l[m]=p,c[m]=k,y=m)}r&&y>=0&&(c[y]=r.charCodeAt(0))}dot(e,s,i,n,a){const o=this.cellIndex(e,s);if(o<0||this.cellFlag[o]===rt)return;let r=n[0],h=n[1],l=n[2];if(this.hueOn){const hm=this.hue;r=hm[0]*n[0]+hm[1]*n[1]+hm[2]*n[2];h=hm[3]*n[0]+hm[4]*n[1]+hm[5]*n[2];l=hm[6]*n[0]+hm[7]*n[1]+hm[8]*n[2];}this.cellFlag[o]=_t,this.cellColor[o]=this.fade(r,h,l,a),this.cellGlyph[o]=i.charCodeAt(0)}spot(e,s,i,n,a,o){const r=this.cellIndex(e,s);if(r<0)return;let h=n[0],l=n[1],c=n[2],d=a[0],u=a[1],b=a[2];if(this.hueOn){const hm=this.hue;h=hm[0]*n[0]+hm[1]*n[1]+hm[2]*n[2];l=hm[3]*n[0]+hm[4]*n[1]+hm[5]*n[2];c=hm[6]*n[0]+hm[7]*n[1]+hm[8]*n[2];d=hm[0]*a[0]+hm[1]*a[1]+hm[2]*a[2];u=hm[3]*a[0]+hm[4]*a[1]+hm[5]*a[2];b=hm[6]*a[0]+hm[7]*a[1]+hm[8]*a[2];}this.cellFlag[r]=rt,this.cellFill[r]=this.fade(d,u,b,o),this.cellColor[r]=this.fade(h,l,c,o),this.cellGlyph[r]=i.charCodeAt(0)}drawCells(){const{ctx:e,cols:s,rows:i,cw:n,ch:a,cellFlag:o,cellFill:r,cellColor:h,cellGlyph:l}=this,c=s*i;for(let d=0;d<c;d++){const u=o[d];if(!u)continue;const b=d%s*n,g=(d/s|0)*a;if(u===rt){const k=r[d];e.fillStyle=Xt(k>>>16,k>>>8&255,k&255),e.fillRect(b+1,g+1,n-1,a-1)}const p=h[d];e.fillStyle=Xt(p>>>16,p>>>8&255,p&255),e.fillText(String.fromCharCode(l[d]),b+n/2,g+a/2+1)}}}const Ys={...gt,fog:.26,density:2.1,sway:0,spread:0,farthest:.32,farBias:3,grip:5,separation:720,trail:.6,trailFade:1.2,sparkle:.18,hover:1.3,cruising:.5,dart:1.5,wingbeat:1},zs={u:.11,v:.02,angle:.08,length:.5,width:.062,broad:0},Ks={u:.06,v:.02,angle:-.05,length:.48,width:.07,broad:.5},oe={s:0,x:0};function Xs(t,e,s){const i=e-t.u,n=s-t.v,a=Math.sin(t.angle),o=Math.cos(t.angle),r=(i*a+n*o)/t.length;if(r<0||r>1)return!1;const h=i*o-n*a,l=t.width*Math.pow(Math.sin(Math.PI*(.1+.9*r)),.45)*(1+t.broad*(1-r)*(1-r));return Math.abs(h)>l?!1:(oe.s=r,oe.x=h/l,!0)}const Xe=[50,220,120],Vs=[240,240,232],Js=[10,10,12],Vt={x:0,y:0},Zs=[96,232,130],Qs=[28,70,44],Le=[40,60,44],js=[24,72,46],tn=[200,255,220],en=[18,40,28],sn=[236,168,70],Jt=[226,236,214],nn=[90,220,140],an=[176,70,40],on=[255,255,255],rn={key:"dragonflies",label:"Dragonfly",swatch:Xe,defaults:Ys,hide:["shimmer"],controls:[["Flight",[{key:"hover",label:"Hover time",min:.1,max:4,step:.05,hint:"How long they hang in place, on average. Each hover varies a lot: mostly brief, now and then a long one."},{key:"cruising",label:"Cruising",min:0,max:1,step:.01,hint:"How often they fly on along the course for a few seconds instead of stopping to hover. Higher means fewer hovers."},{key:"dart",label:"Dart speed",min:.2,max:3,step:.05,hint:"How fast each dart is."},{key:"wingbeat",label:"Wingbeat",min:.2,max:2,step:.05,hint:"How fast the wings flicker."}]]],area:15e4,scale:2.1,speed:70,trail:{light:[40,160,100],dark:[140,255,190]},create:t=>({...t,phase:F(0,B),mode:"hover",until:0,aim:0}),enter(t,e){t.mode="hover",t.until=e.time+F(0,.6),t.aim=e.course},update(t,e,s){const i=e.tuning,n=e.time,a=e.cruise(t);if(n>=t.until){const r=t.mode,h=r==="hover"?"dart":r==="dart"?Math.random()<i.cruising?"cruise":"hover":Math.random()<.35?"dart":"hover";t.mode=h,h==="dart"?(t.until=n+F(.15,.45),r==="cruise"&&(t.aim=t.heading+F(-.4,.4)*(i.spread+.2))):h==="cruise"?(t.until=n+F(1.2,4.5),t.aim=e.heading+t.bias*i.spread+F(-.5,.5)*i.spread):(t.until=n+Math.min(3,Math.max(.15,-Math.log(1-Math.random())*.7))*i.hover,t.aim=e.heading+t.bias*i.spread*.5+F(-1,1)*i.spread*1.6)}const o=e.begin();t.mode==="dart"?e.steer(t,t.aim,a*4*i.dart,10):t.mode==="cruise"?(t.aim+=F(-1,1)*s*1.2,t.aim+=(e.heading+t.bias*i.spread-t.aim)*Math.min(1,s*.8),e.steer(t,t.aim,a*1.8,3)):(e.steer(t,e.heading,a*.25,4*i.grip),o.x+=Math.cos(n*3+t.id)*40,o.y+=Math.sin(n*4.3+t.id*2)*40),e.separate(t),e.move(t,s,a*4.5*i.dart),e.passed(t)&&e.reenter(t),t.mode==="cruise"?e.face(t,s,4):e.face(t,s,t.mode==="dart"?14:2.5,t.aim),t.phase+=s*B*7*i.wingbeat},startle(t,e,s,i,n){t.mode="dart",t.aim=n.heading+t.bias*n.tuning.spread,t.until=n.time+.25+.3*i,t.startledUntil=t.until},draw:(t,e)=>hn(t,e)};function hn(t,e){const s=t.span,i={x:t.x,y:t.y,heading:t.heading,span:s,depth:t.depth,id:t.id},n=e.ink,a=.86+.14*Math.cos(t.phase),o=.86+.14*Math.cos(t.phase+1.7),r=e.cw*.38,h=Z(t.phase/B),l=Math.floor(e.t*24);for(const c of[-1,1])e.lineBody(i,.14,.03*c,.2,.07*c,Le),e.lineBody(i,.1,.03*c,.12,.08*c,Le);if(e.shape(i,.74,(c,d)=>{const u=Math.abs(d),b=(c-.12)/.07,g=u/.046;if(b*b+g*g<=1)return w(n,...Z((c+u)*22)<.5?Zs:Qs,X,"#8");if(c<.06&&c>-.74){const p=Math.max(.017-.006*((.06-c)/.8),r/s);if(u<=p){if(c<-.66)return w(n,...en,V);const k=Z(c*20);return k<.1?w(n,...tn,X,"-"):k<.45?w(n,...Xe,X,"="):w(n,...js,X,":=")}}for(const[p,k]of[[zs,a],[Ks,o]]){if(!Xs(p,c,u/k))continue;const M=d>=0?1:-1,y=ae(t.heading+Math.atan2(M*Math.cos(p.angle),Math.sin(p.angle))),f=ae(t.heading+Math.atan2(-M*Math.sin(p.angle),Math.cos(p.angle))),{s:m,x:E}=oe;if(m>.82&&m<.9&&E>.35)return w(n,...an,X,"#");if(E>.72)return w(n,...sn,pt,y);if(Math.abs(m-h)<.05&&W(Math.round(c*60),Math.round(d*60),l)>.45)return w(n,...on,pt,"*+");const x=Math.abs(E+.15)<.09||Math.abs(E-.35)<.07||E<-.85||m>.97,v=Z(m*9)<.09;return x?w(n,...Jt,pt,v?"+":y):v?w(n,...Jt,pt,f):m<.18?w(n,...nn,Dt,"."):W(Math.round(c*50),Math.round(d*50),t.id)>.6&&w(n,...Jt,pt,".")}return!1},{light:.92+.08*a}),.068*s>=e.cw)for(const c of[-1,1])e.toWorld(i,.2,.034*c,Vt),e.spot(Vt.x,Vt.y,"●",Js,Vs,t.depth);t.mode==="dart"&&e.shed(t.x,t.y,.06*t.depth)}const ln={...gt,fog:0,size:1.2,density:1.3,sway:0,spread:0,farthest:.35,farBias:1.4,separation:450,trail:3.45,trailFade:.4,shimmer:.15,sparkle:.05,hop:1,leap:.45,height:1},Ut=[104,184,76],cn=[92,164,66],dn=[30,70,30],un=[190,222,130],pn=[206,226,150],gn=[36,80,32],mn=[240,240,228],fn=[16,16,12],yn=[20,30,16],Fe=[120,190,90],Mn=[[-.16,.11],[0,.22],[-.19,.25],[-.04,.31]],wn=[[-.17,.09],[-.38,.15],[-.56,.13],[-.68,.15]],xn=[.056,.04,.026],Te=[[.06,.1],[.09,.19],[.18,.2]],He=[[.06,.1],[.02,.16],[-.06,.15]],bn=[[.08,.11],[.16,.19],[.27,.19]],vn=[.028,.022],Pe=[.18,.1],Zt=(t,e,s)=>t.map(([i,n],a)=>[nt(i,e[a][0],s),nt(n,e[a][1],s)]);function Sn(t,e){const s=.155*Math.sqrt(Math.max(0,1-((t+.1)/.18)**2));let i=.15*e*Math.sqrt(Math.max(0,1-((t-.12)/.18)**2));return t>.18&&(i*=1-.5*((t-.18)/.12)**2),Math.max(s,i)}function Oe(t,e,s,i){for(let n=0;n<t.length-1;n++){const[a,o]=t[n],[r,h]=t[n+1];if(Ke(s,i,a,o,r,h)<=e[n]*(1-.25*Ot.t))return Ot.t=(n+Ot.t)/(t.length-1),!0}return!1}const Ht={x:0,y:0},Re=.35,kn=[1,.8,1.2,.65,1.35],En={key:"frogs",label:"Frog",swatch:[104,184,76],defaults:ln,hide:["grip"],controls:[["Leaping",[{key:"hop",label:"How often",min:.2,max:4,step:.05,hint:"How often they leap."},{key:"leap",label:"Leap length",min:.3,max:2.5,step:.05,hint:"How far each leap goes."},{key:"height",label:"Leap height",min:0,max:2.5,step:.05,hint:"How high each leap arcs: they draw bigger at the top and the shadow slides further away."}]]],area:75e3,scale:.95,speed:80,trail:{light:[80,150,170],dark:[110,200,220]},create:t=>({...t,leaping:!1,until:0,aim:0,s:0,dur:.5,fromX:0,fromY:0,toX:0,toY:0}),enter(t,e){t.leaping=!1,t.s=0,t.vx=0,t.vy=0,t.aim=e.heading+t.bias*e.tuning.spread,t.heading=t.aim,t.until=e.time+F(0,1.5)},update(t,e,s){const i=e.tuning,n=e.time;if(!t.leaping){t.vx=0,t.vy=0,e.face(t,s,2.5,t.aim),n>=t.until&&Ce(t,e,t.aim,1);return}if(t.s+=s/t.dur,t.s>=1){t.leaping=!1,t.x=t.toX,t.y=t.toY,t.vx=0,t.vy=0,t.until=n+F(.5,2.2)/(i.hop*i.speed),t.aim=e.heading+(t.bias+F(-.7,.7))*i.spread,e.events.push({x:t.x,y:t.y,radius:2,amount:.7*t.depth*i.trail}),e.passed(t)&&e.reenter(t);return}t.x=nt(t.fromX,t.toX,t.s),t.y=nt(t.fromY,t.toY,t.s)},startle(t,e,s,i,n){t.leaping||(Ce(t,n,Math.atan2(s,e),1+i,!1),t.startledUntil=n.time+t.dur)},draw:(t,e,s)=>In(t,e,s)};function Ce(t,e,s,i,n=!0){const a=e.tuning;n&&(s=e.heading+R(dt(e.heading,s),-Re,Re));const o=Math.cos(s),r=Math.sin(s),h=t.span*F(2.4,3.6)*a.leap*a.speed*i;let l=h;if(n&&a.separation>0){let c=-1;for(const d of kn){const u=t.x+o*h*d,b=t.y+r*h*d;let g=1/0;for(const p of e.creatures){if(p===t||Math.abs(p.depth-t.depth)>.2)continue;const k=p.leaping?p.toX:p.x,M=p.leaping?p.toY:p.y;g=Math.min(g,Math.hypot(u-k,b-M)/(t.span+p.span))}if(g>c&&(c=g,l=h*d),g>=.6*(a.separation/300))break}}t.leaping=!0,t.s=0,t.dur=F(.42,.55)*Math.sqrt(a.leap)*(i>1?.8:1),t.heading=s,t.fromX=t.x,t.fromY=t.y,t.toX=t.x+o*l,t.toY=t.y+r*l,t.vx=(t.toX-t.fromX)/t.dur,t.vy=(t.toY-t.fromY)/t.dur}function In(t,e,s){const i=s.tuning,n=t.leaping?t.s:0,a=4*n*(1-n)*i.height,o=t.span*(1+.35*a),r={x:t.x,y:t.y,heading:t.heading,span:o,depth:t.depth,id:t.id},h=e.ink,l=t.leaping?ht(0,.16,n)*(1-ht(.72,1,n)):0,c=Zt(Mn,wn,l),d=t.leaping?n<.6?Zt(Te,He,ht(0,.2,n)):Zt(He,bn,ht(.6,.95,n)):Te,u=t.leaping?1:1+.045*Math.sin(e.t*6+t.id),b=!t.leaping&&Z(e.t*.21+t.id*.37)<.035;for(const g of[-1,1]){const p=(k,M,y,f,m)=>{const E=Math.atan2(M[1]-k[1],M[0]-k[0]);for(let x=0;x<y;x++){const v=E+(x/(y-1)-.5)*m;e.lineBody(r,M[0],M[1]*g,M[0]+Math.cos(v)*f,(M[1]+Math.sin(v)*f)*g,Fe)}};p(c[2],c[3],4,.075,1.2),p(d[1],d[2],3,.045,1.1)}e.shape(r,.9,(g,p)=>{const k=Math.abs(p),M=Sn(g,u);if(k<=M&&g>-.29&&g<.3){if(Math.abs(k-.11)<.012&&g>-.22&&g<.14)return w(h,...pn,X);if(g<.1){if(ie(g,p,.085,.024,t.id))return w(h,...dn,V);if(ie(g,p,.085,.036,t.id))return w(h,...un,X)}const L=.9+.2*(1-k/Math.max(M,.001));return w(h,Ut[0]*L,Ut[1]*L,Ut[2]*L,X)}const[y,f]=c[3],[m,E]=c[2],x=Math.atan2(f-E,y-m),v=Math.atan2(k-f,g-y)-x;return Math.hypot(g-y,k-f)<.06&&Math.abs(Math.atan2(Math.sin(v),Math.cos(v)))<.5?w(h,...Fe,Dt,"."):Oe(c,xn,g,k)||Oe(d,vn,g,k)?Z(Ot.t*4.5)<.3?w(h,...gn,V):w(h,...cn,X):!1},{light:1+.15*a});for(const g of[-1,1])e.toWorld(r,Pe[0],Pe[1]*g,Ht),b?e.spot(Ht.x,Ht.y,"-",yn,Ut,t.depth):e.spot(Ht.x,Ht.y,"●",fn,mn,t.depth)}const An={...gt,speed:1.05,sway:.04,spread:.08,farthest:.3,farBias:1.4,grip:1.4,trail:.8,trailFade:.6,sparkle:.1,pulseRate:1,pulsePower:1,pulseGlow:1,tentacles:1},Ln=[255,168,230],Fn=[232,56,182],Qt=[255,200,240],Tn=[255,214,244],Hn=[255,240,250],Pn=[255,214,240],On=[204,56,172],Rn=[232,100,204],Cn=[255,170,226],Dn=6e3,j={x:0,y:0},jt={x:0,y:0},$n=(t,e,s)=>[t[0]+(e[0]-t[0])*s,t[1]+(e[1]-t[1])*s,t[2]+(e[2]-t[2])*s],Nn={key:"jellyfish",label:"Jellyfish",swatch:[232,56,182],defaults:An,hide:["shimmer"],controls:[["Swimming",[{key:"pulseRate",label:"Pulse rate",min:.2,max:3,step:.05,hint:"How often the bell pulses."},{key:"pulsePower",label:"Pulse power",min:.2,max:3,step:.05,hint:"How far each pulse pushes it forward."},{key:"pulseGlow",label:"Pulse glow",min:0,max:3,step:.05,hint:"How much the bell lights up on each pulse. 0 turns it off."},{key:"tentacles",label:"Arm length",min:0,max:2.5,step:.05,hint:"Length of the frilly arms and the thin tentacles."}]]],area:95e3,scale:1.6,speed:55,trail:{light:[200,80,170],dark:[255,130,214]},create:t=>({...t,phase:F(0,B),squeeze:0,turn:0}),update(t,e,s){const i=e.tuning;t.phase+=s*B*.6*i.pulseRate*(.9+.2*t.roll);const n=Z(t.phase/B);t.squeeze=n<.22?ht(0,.22,n):1-ht(.22,1,n);const a=e.heading+t.bias*i.spread,o=t.heading;t.heading+=R(dt(t.heading,a),-.6*i.grip*s,.6*i.grip*s),t.turn+=(dt(o,t.heading)/s-t.turn)*Math.min(1,s*3);const r=e.cruise(t),h=e.begin(),l=n<.22?6.2*r*i.pulsePower:0;h.x+=Math.cos(t.heading)*l-t.vx*1.4,h.y+=Math.sin(t.heading)*l-t.vy*1.4,e.separate(t,i.separation,.5),e.move(t,s,r*3),e.passed(t,t.span*1.4)&&e.reenter(t)},startle(t,e,s,i,n){t.phase=Math.floor(t.phase/B)*B+B;const a=260*i*t.depth;t.vx+=Math.cos(t.heading)*a,t.vy+=Math.sin(t.heading)*a,t.startledUntil=n.time+.8},drawAll(t,e){_n(t,e);for(const s of t.creatures)Wn(s,e,t)}};function Bn(t){const e=Z(t.phase/B);return e<.16?ht(0,.16,e):Math.exp(-(e-.16)*4.5)}function Wn(t,e,s){const i=s.tuning,n=t.span,a=t.squeeze,o=e.t,r={x:t.x,y:t.y,heading:t.heading,span:n,depth:t.depth,id:t.id},h=i.tentacles,l=e.fogFor(t.depth),c=.32*(1+.14*a),d=.3*(1-.2*a),u=-.04,b=R(-t.turn*.5,-.5,.5),g=Bn(t)*i.pulseGlow;for(let M=0;M<8;M++){const y=(M/7-.5)*2*d*.6;let f=u-.02,m=y;const E=14,x=1.5*h*(.75+.35*W(t.id,M,4));for(let v=1;v<=E;v++){const L=v/E,C=u-.02-L*x*(1-.12*a),D=y*(1-.3*L)+.04*Math.sin(t.phase-L*3.5+M*1.3)*L+b*L*L*.4;e.toWorld(r,f,m,j),e.toWorld(r,C,D,jt),e.line(j.x,j.y,jt.x,jt.y,Rn,t.depth,void 0,Math.min(.95,l+.45+.35*L)),f=C,m=D}}for(let M=0;M<4;M++){const y=(M/3-.5)*.11,f=26,m=1.05*h*(.8+.3*W(t.id,M,7));for(let E=1;E<=f;E++){const x=E/f,v=u-x*m,L=y*(1-.4*x)+.05*Math.sin(t.phase*.9-x*4.5+M*1.7)*x+b*x*.25,C=.055*(1-.5*x)*Math.cos(x*9+M*1.3+o*.6),D=Math.min(.95,l+.3*x);e.toWorld(r,v,L,j),e.dot(j.x,j.y,E%3?":":"|",On,t.depth,Math.min(.95,D+.15));for(const N of[-1,1])e.toWorld(r,v,L+C*N,j),e.dot(j.x,j.y,"{}~§"[(E+M+(N>0?1:0))%4],Pn,t.depth,D)}e.toWorld(r,u-m,y,j),e.shed(j.x,j.y,.015*t.depth)}const p=e.ink,k=1.3*(1+.18*g);e.shape(r,.32*k+.1,(M,y)=>Math.hypot((M-u)/(c*k),y/(d*k))<1&&M>u-.08&&w(p,...Qt,pt,"."),{fog:R(l+.55-.3*g,0,.95)}),e.shape(r,.42,(M,y)=>{const f=(M-u)/c,m=y/d,E=f*f+m*m,x=u-.04*m*m;if(E>1||M<x){if(Math.abs(m)>1||M>x||M<x-.04)return!1;const N=.04*Math.sin(Z((m+1)*5.5)*Math.PI);return M>x-N&&w(p,...Tn,X,"o")}const v=Math.sqrt(E);if(v>.88)return w(p,...Qt,X,":;");const L=Math.atan2(m,f);if(f>.3){const N=Math.round(f*11),J=Math.round(m*13);if(Math.hypot(f*11-N,m*13-J)<.32&&W(N,J,t.id)>.45)return w(p,...Hn,X,".'")}if(v>.35&&Z(L/Math.PI*6)<.1)return w(p,...Qt,X,"|");const C=.75+.25*Math.max(R(f,0,1),v*v),D=$n(Fn,Ln,R(f,0,1)*.8);return w(p,D[0]*C,D[1]*C,D[2]*C,X," .")},{light:(.92+.18*a)*(1+.6*g)})}function _n(t,e){const{width:s,height:i}=t,n=Math.round(s*i/Dn),a=e.t;for(let o=0;o<n;o++){const r=3+9*W(o,3,1),h=W(o,1,1)*s+Math.sin(a*.25+o)*6,l=((W(o,2,1)*i-a*r)%i+i)%i,c=.5+.5*Math.sin(a*(.8+1.6*W(o,4,1))+o),d=W(o,5,1)>.92;e.dot(h,l,d?"*":".",Cn,1,Math.min(.95,.35+.5*(1-c)+(d?0:.15)))}}const q=14,Un={...gt,fog:.64,density:1.6,speed:1.6,spread:0,sway:0,farthest:.33,farBias:1.3,grip:2.65,separation:780,trail:4,trailFade:.4,shimmer:.35,sparkle:.08,meander:.4,foodRange:200,tailBeat:1},Gn=[244,240,230],te=[222,66,40],De=[34,34,40],qn=[238,182,64],ee=[236,124,44],Yn=[236,226,214],Ve=["kohaku","sanke","showa","ogon","chagoi"];function $e(t){return t<.12?.1*Math.pow(Math.sin(t/.12*Math.PI/2),.6):t<.35?.1+.016*Math.sin((t-.12)/.23*(Math.PI/2)):t<.82?.116-.088*ht(.35,.82,t):.028+(t-.82)/.18*.1}function Ne(t,e,s){return Math.sin(t*11+s)*Math.cos(e*22+s*1.3)+.6*Math.sin(t*23+e*15+s*2.1)+.35*Math.sin(t*5-s*.7)}const Je=14,zn=[232,178,104],Kn=[14,12,16],Xn=[255,252,246],Be=new WeakMap,Ct=t=>{let e=Be.get(t);return e||Be.set(t,e=[]),e};let Ze=0;function Vn(t,e,s){let i=null,n=s;for(const a of Ct(e)){const o=Math.hypot(a.x-t.x,a.y-t.y);o<n&&(n=o,i=a)}return Ze=i?1-n/s:0,i}const Jn={key:"koi",label:"Koi",swatch:[244,196,44],defaults:Un,controls:[["Swimming",[{key:"meander",label:"Meander",min:0,max:3,step:.05,hint:"How much they weave in lazy S-curves."},{key:"tailBeat",label:"Tail beat",min:.2,max:3,step:.05,hint:"How fast and wide the tail swishes."}]],["Feeding",[{key:"foodRange",label:"Food range",min:0,max:500,step:10,hint:"How close a koi has to be to notice food you drop. The closer it is, the harder it turns and the faster it swims over."}]]],area:75e3,scale:1.15,speed:50,trail:{light:[90,140,190],dark:[110,170,220]},create:t=>({...t,nodes:new Float32Array(q*2),phase:F(0,B),variety:Math.floor(W(t.id,7,3)*Ve.length)}),enter(t){const e=t.span/(q-1);for(let s=0;s<q;s++)t.nodes[s*2]=t.x-Math.cos(t.heading)*e*s,t.nodes[s*2+1]=t.y-Math.sin(t.heading)*e*s},prepare(t,e){const s=Ct(t);for(const n of s)n.vx*=Math.exp(-e*.8),n.vy*=Math.exp(-e*.8),n.x+=n.vx*e,n.y+=n.vy*e;const i=t.time;for(let n=s.length-1;n>=0;n--)i-s[n].born>Je&&s.splice(n,1)},tap(t,e,s){const i=Ct(s),n=7+Math.floor(Math.random()*5);for(let a=0;a<n;a++){const o=F(0,B),r=70*Math.sqrt(Math.random()),h={x:t+Math.cos(o)*r,y:e+Math.sin(o)*r,vx:Math.cos(o)*F(4,14),vy:Math.sin(o)*F(4,14),born:s.time};i.push(h),s.events.push({x:h.x,y:h.y,radius:1,amount:.5})}i.length>60&&i.splice(0,i.length-60)},update(t,e,s){const i=e.tuning,n=e.time,a=Vn(t,e,i.foodRange),o=a?.25+.75*Ze:0;let r=a?Math.atan2(a.y-t.y,a.x-t.x):e.heading+t.bias*i.spread+i.meander*.6*Math.sin(n*.35+t.id*1.7);const h=e.begin();if(e.separate(t,i.separation,.5),h.x||h.y){const g=e.cruise(t);r=Math.atan2(Math.sin(r)*g+h.y*.3,Math.cos(r)*g+h.x*.3)}const l=nt(.9*i.grip,2.6,o)*s;t.heading+=R(dt(t.heading,r),-l,l);const c=e.cruise(t)*nt(.85+.25*Math.sin(n*.5+t.id),1.8,o);t.vx=Math.cos(t.heading)*c,t.vy=Math.sin(t.heading)*c,t.x+=t.vx*s,t.y+=t.vy*s,t.phase+=s*(2+c/25)*i.tailBeat;const d=t.nodes,u=t.span/(q-1);d[0]=t.x,d[1]=t.y;let b=t.heading+Math.PI;for(let g=1;g<q;g++){let p=Math.atan2(d[g*2+1]-d[g*2-1],d[g*2]-d[g*2-2]);p=b+R(dt(b,p),-.22,.22),d[g*2]=d[g*2-2]+Math.cos(p)*u,d[g*2+1]=d[g*2-1]+Math.sin(p)*u,b=p}if(a&&Math.hypot(a.x-t.x,a.y-t.y)<t.span*.1+6){const g=Ct(e);g.splice(g.indexOf(a),1),e.events.push({x:a.x,y:a.y,radius:1,amount:.7})}e.passed(t,t.span*1.3)&&e.reenter(t)},drawAll(t,e){Zn(t,e);for(const s of t.creatures)Qn(s,e,t)}};function Zn(t,e){const s=t.time;for(const i of Ct(t)){const n=(s-i.born)/Je;e.dot(i.x,i.y,n<.7?"o":".",zn,1,Math.min(.9,Math.max(0,n-.5)*1.6))}}function Qn(t,e,s){const i=s.tuning,n=t.span,a=t.nodes,o=e.ink,r=Ve[t.variety],h=t.id*1.37,l=e.theme==="light"?[222,217,206]:Gn,c=e.theme==="light"?[206,196,182]:Yn,d=new Float32Array(q*2),u=new Float32Array(q);for(let y=0;y<q;y++){const f=y/(q-1),m=Math.max(0,y-1),E=Math.min(q-1,y+1);let x=a[m*2]-a[E*2],v=a[m*2+1]-a[E*2+1];const L=Math.hypot(x,v)||1;x/=L,v/=L;const C=n*.06*Math.pow(f,1.6)*Math.sin(t.phase-f*4.5)*Math.min(1.5,i.tailBeat);d[y*2]=a[y*2]-v*C,d[y*2+1]=a[y*2+1]+x*C,y>0&&(u[y]=u[y-1]+Math.hypot(d[y*2]-d[y*2-2],d[y*2+1]-d[y*2-1]))}const b=u[q-1]||1,g=q/2|0,p={x:d[g*2],y:d[g*2+1],heading:t.heading,span:n,depth:t.depth,id:t.id},k=.8+.2*Math.sin(t.phase*.7);e.shape(p,.72,(y,f,m,E)=>{let x=1/0,v=0,L=0,C=0;for(let I=0;I<q-1;I++){const T=d[I*2],O=d[I*2+1],H=d[I*2+2]-T,P=d[I*2+3]-O,z=H*H+P*P||1,Q=((m-T)*H+(E-O)*P)/z,at=R(Q,0,1),it=Math.sqrt(z);if(I===q-2&&Q>1){const ot=Math.abs(H*(E-O)-P*(m-T))/it;ot*ot<x&&(x=ot*ot,v=1,C=(Q-1)*it/n,L=ot/n*(H*(E-O)-P*(m-T)>=0?1:-1));continue}const $=(m-T-H*at)**2+(E-O-P*at)**2;$<x&&(x=$,v=(u[I]+at*it)/b,L=Math.sqrt($)/n*(H*(E-O)-P*(m-T)>=0?1:-1),C=0)}const D=Math.abs(L),N=$e(v);if(o.au=v,o.av=L,C>0)return!1;const J=v>.17&&v<.34&&D<N+.1*k*Math.sin((v-.17)/.17*Math.PI),A=v>.48&&v<.6&&D<N+.05*Math.sin((v-.48)/.12*Math.PI);if(D>N)return(J||A)&&w(o,...c,Dt,"-=");if(v>.82)return v>.93&&D<(v-.93)/.07*.06?!1:w(o,...c,Dt,v>.9?"/\\":"=");const _=Ne(v,L,h)>.25,U=D/N;switch(r){case"kohaku":return _&&v<.8?w(o,...te):w(o,...l);case"sanke":return W(Math.round(v*30),Math.round(L*60),t.id)>.9&&v>.15?w(o,...De,V):_&&v<.8?w(o,...te):w(o,...l);case"showa":return Ne(v,L,h+4)>.55?w(o,...l):_?w(o,...te):w(o,...De,V,"%#");case"ogon":return w(o,...qn,wt);default:return w(o,ee[0]*(1-.15*U),ee[1]*(1-.15*U),ee[2],wt)}});const M=$e(.09)*.55*n;if(2*M>=e.cw){const y=.09*b;let f=0;for(;f<q-2&&u[f+1]<y;)f++;const m=u[f+1]-u[f]||1,E=(y-u[f])/m,x=(d[f*2+2]-d[f*2])/m,v=(d[f*2+3]-d[f*2+1])/m,L=d[f*2]+x*E*m,C=d[f*2+1]+v*E*m;for(const D of[-1,1])e.spot(L-v*M*D,C+x*M*D,"●",Xn,Kn,t.depth)}e.shed(d[(q-2)*2],d[(q-2)*2+1],.02*t.depth)}
const turtleEye = {x: 0, y: 0}, turtleTip = {x: 0, y: 0}, turtleRipples = [];
function distSeg(px, py, ax, ay, bx, by) {
  const vx = bx - ax, vy = by - ay;
  const l2 = vx * vx + vy * vy || 1;
  const t = Math.max(0, Math.min(1, ((px - ax) * vx + (py - ay) * vy) / l2));
  const dx = px - (ax + vx * t), dy = py - (ay + vy * t);
  return Math.sqrt(dx * dx + dy * dy);
}
const turtleDefaults = {
  ...gt,
  density: 1.15,
  speed: 0.9,
  sway: 0.04,
  spread: 0.06,
  size: 1.35,
  farthest: 0.32,
  farBias: 1.45,
  grip: 1.8,
  separation: 550,
  trail: 1.5,
  trailFade: 0.9,
  shimmer: 0.28,
  sparkle: 0.08,
  paddleRate: 1,
  glide: 1.4,
  scuteDetail: 1
};
const G_turtle = {
  key: "turtles",
  label: "Sea Turtle",
  swatch: [210, 175, 80],
  defaults: turtleDefaults,
  controls: [
    ["Swimming", [
      { key: "paddleRate", label: "Paddle rate", min: 0.2, max: 3, step: 0.05, hint: "How fast the flippers stroke through the water." },
      { key: "glide", label: "Glide duration", min: 0.2, max: 4, step: 0.05, hint: "How long they glide between power strokes." },
      { key: "scuteDetail", label: "Shell pattern", min: 0, max: 2, step: 0.1, hint: "Contrast of the scute mosaic pattern on the shell." }
    ]]
  ],
  area: 75e3,
  scale: 1.35,
  speed: 46,
  trail: { light: [140, 115, 60], dark: [210, 180, 95] },
  create: (t) => ({ ...t, phase: F(0, B), stroke: 0, startledUntil: 0 }),
  update(t, e, s) {
    const i = e.tuning;
    const now = e.time;
    const isStartled = now < t.startledUntil;

    // 1. Reset per-creature force accumulator to prevent force pollution across flock
    const o = e.begin();

    // 2. Flipper propulsion
    const rate = (i.paddleRate || 1) * (isStartled ? 1.8 : 1);
    t.phase += s * 2.8 * rate;
    const stroke = Math.sin(t.phase);
    const power = isStartled ? 2.4 : 1;
    const surge = Math.max(0, stroke) * 26 * (i.speed || 1) * power;
    o.x += Math.cos(t.heading) * surge;
    o.y += Math.sin(t.heading) * surge;

    // 3. Steering along course / swimming path (like jellyfish)
    const a = e.cruise(t);
    const sway = Math.sin(t.phase) * 0.035;
    const targetHeading = e.heading + t.bias * (i.spread || 0) + sway;
    const targetSpeed = a * (isStartled ? 2.2 : 1);
    const grip = (i.grip || 1.8);

    e.steer(t, targetHeading, targetSpeed, grip);

    // 4. Separation
    e.separate(t, i.separation || 450, 0.45);

    // 5. Integrate motion with speed limits
    const maxSpd = a * (isStartled ? 2.5 : 1.8);
    const spd = e.move(t, s, maxSpd);
    e.passed(t, t.span * 1.5) && e.reenter(t);

    // 6. Smooth directional banking along trajectory
    if (spd > 6) {
      e.face(t, s, isStartled ? 4.5 : 2.5, targetHeading);
    }
  },
  startle(t, e, s, i, n) {
    t.phase = Math.floor(t.phase / B) * B + Math.PI * 0.5;
    const a = 240 * i * t.depth;
    // Surge forward along swimming path (like jellyfish)
    t.vx += Math.cos(t.heading) * a;
    t.vy += Math.sin(t.heading) * a;
    t.startledUntil = n.time + 1.0;
  },
  draw(t, e, s) {
    const i = s.tuning;
    const span = t.span;
    const obj = { x: t.x, y: t.y, heading: t.heading, span, depth: t.depth, id: t.id };
    const n = e.ink;
    const phase = t.phase;
    const flipperAngle = Math.sin(phase) * 0.42;

    e.shape(obj, 0.78, (c, d) => {
      const ad = Math.abs(d);

      // 1. Carapace (Shell) - Step 4 scute mosaic matching Stephen's color scheme
      const sx = (c + 0.03) / 0.35;
      const sy = d / (0.27 * (1 - c * 0.25));
      const r2 = sx * sx + sy * sy;
      if (r2 <= 1.0) {
        // Outer shell rim: olive-bronze with light edge characters
        if (r2 > 0.82) return w(n, 75, 75, 45, V, "o:");
        // Scute tessellation: golden scutes with darker grooves
        const scute = Math.cos(c * 20) * Math.cos(d * 24 + Math.sin(c * 9) * 0.35);
        const threshold = 0.22 * (2 - (i.scuteDetail ?? 1));
        if (scute > threshold + 0.28) {
          // Bright illuminated golden-cream center (#, @)
          return w(n, 215, 210, 155, X, "#@");
        } else if (scute > threshold) {
          // Warm amber-gold scute body (%, o)
          return w(n, 175, 145, 80, xt, "%o");
        }
        // Dark olive-amber base/grooves between scutes (:, .)
        return w(n, 65, 55, 30, V, ":.");
      }

      // 2. Head and Neck: khaki / olive-bronze
      if (c >= 0.26 && c <= 0.40 && ad < 0.08) return w(n, 68, 70, 44, xt, "o:");
      const hx = (c - 0.46) / 0.12, hy = d / 0.08;
      if (hx * hx + hy * hy <= 1.0) return w(n, 85, 85, 52, xt, "#%");

      // 3. Front Flippers (Sweeping wings with olive-khaki tone)
      const tipX = 0.16 - flipperAngle * 0.28;
      const tipY = 0.58 + flipperAngle * 0.08;
      const fDist = distSeg(c, ad, 0.20, 0.16, tipX, tipY);
      const tProg = Math.max(0, Math.min(1, (ad - 0.16) / 0.42));
      if (fDist < 0.065 * (1 - tProg * 0.45) && ad >= 0.14) {
        if (fDist < 0.035 * (1 - tProg * 0.45)) return w(n, 75, 78, 48, xt, "#%");
        return w(n, 52, 55, 36, V, "o.");
      }

      // 4. Rear Flippers (Rudder-like paddles)
      const rx = (c + 0.36) / 0.11, ry = (ad - 0.18) / 0.055;
      if (rx * rx + ry * ry <= 1.0) return w(n, 60, 62, 40, xt, "%o");

      // 5. Tail
      if (c < -0.32 && c > -0.42 && ad < (0.42 + c) * 0.4) return w(n, 50, 52, 34, V, ".:");

      return false;
    });

    // Eyes: bright warm amber spot
    for (const side of [-1, 1]) {
      e.toWorld(obj, 0.46, 0.075 * side, turtleEye);
      e.spot(turtleEye.x, turtleEye.y, "●", [255, 218, 120], [25, 25, 15], t.depth);
    }

    // Water bubbles from flipper tips
    for (const side of [-1, 1]) {
      e.toWorld(obj, 0.16 - flipperAngle * 0.28, (0.58 + flipperAngle * 0.08) * side, turtleTip);
      e.shed(turtleTip.x, turtleTip.y, 0.02 * t.depth);
    }
  },
  prepare(flock, dt) {
    const now = flock.time;
    for (let i = turtleRipples.length - 1; i >= 0; i--) {
      if (now - turtleRipples[i].born > turtleRipples[i].duration || Math.abs(now - turtleRipples[i].born) > 30) {
        turtleRipples.splice(i, 1);
      }
    }
  },
  tap(x, y, flock) {
    turtleRipples.push({
      x,
      y,
      born: flock.time,
      duration: 2.2,
      maxRadius: 260
    });
    if (turtleRipples.length > 8) turtleRipples.splice(0, turtleRipples.length - 8);

    for (const c of flock.creatures) {
      const dx = c.x - x, dy = c.y - y, dist = Math.hypot(dx, dy) || 1;
      if (dist > pe) continue;
      const r = 1 - dist / pe;
      G_turtle.startle(c, dx / dist, dy / dist, r, flock);
    }
  },
  drawAll(flock, pen) {
    const now = flock.time;
    const rippleColor = pen.theme === "dark" ? [135, 230, 255] : [35, 140, 185];
    const cw = pen.cw || 12;
    const waveSpeed = 130;
    const offsets = [0, 0.20, 0.40];

    for (let ri = 0; ri < turtleRipples.length; ri++) {
      const rip = turtleRipples[ri];
      const elapsed = now - rip.born;
      if (elapsed < 0 || elapsed > rip.duration) continue;

      // 1. Central impact droplet right at origin (first 0.24s)
      if (elapsed < 0.24) {
        const centerAmp = Math.sin((elapsed / 0.24) * Math.PI);
        const fog = Math.max(0.0, 1 - centerAmp * 1.15);
        pen.dot(rip.x, rip.y, "·", rippleColor, 1, fog);
      }

      // 2. Concentric water rings originating directly from center
      for (let wi = 0; wi < offsets.length; wi++) {
        const waveAge = elapsed - offsets[wi];
        if (waveAge <= 0) continue;
        const r = waveAge * waveSpeed;
        if (r > rip.maxRadius) continue;

        const decay = Math.pow(Math.max(0, 1 - r / rip.maxRadius), 1.05);
        const easeIn = Math.min(1, waveAge / 0.05);
        const amp = easeIn * decay * (1 - wi * 0.18);
        if (amp <= 0.02) continue;
        const fog = Math.max(0.0, 1 - amp * 1.05);

        if (r < 7) {
          pen.dot(rip.x - r, rip.y, "·", rippleColor, 1, fog);
          pen.dot(rip.x + r, rip.y, "·", rippleColor, 1, fog);
          pen.dot(rip.x, rip.y - r * 0.72, "·", rippleColor, 1, fog);
          pen.dot(rip.x, rip.y + r * 0.72, "·", rippleColor, 1, fog);
        } else {
          const count = Math.max(8, Math.floor((2 * Math.PI * r) / (cw * 1.25)));
          for (let k = 0; k < count; k++) {
            const theta = (k / count) * Math.PI * 2;
            const px = rip.x + Math.cos(theta) * r;
            const py = rip.y + Math.sin(theta) * (r * 0.72);
            const sinT = Math.abs(Math.sin(theta));
            const glyph = sinT < 0.38 ? "~" : (Math.abs(Math.cos(theta)) < 0.38 ? (k % 2 === 0 ? "-" : "~") : (k % 2 === 0 ? "·" : "."));
            pen.dot(px, py, glyph, rippleColor, 1, fog);
          }
        }
      }
    }

    for (const c of flock.creatures) {
      G_turtle.draw(c, pen, flock);
    }
  }
};
const fireflyMouse = { x: -1000, y: -1000, active: false };
if (typeof window !== "undefined") {
  const deactivateMouse = () => {
    fireflyMouse.active = false;
    fireflyMouse.x = -1000;
    fireflyMouse.y = -1000;
  };

  const handlePointer = (e) => {
    // 1. Offscreen boundary check (immediately deactivate if touching or outside window border)
    if (e.clientX <= 0 || e.clientY <= 0 || e.clientX >= window.innerWidth || e.clientY >= window.innerHeight) {
      deactivateMouse();
      return;
    }

    // 2. Window focus check
    if (typeof document !== "undefined" && typeof document.hasFocus === "function" && !document.hasFocus()) {
      deactivateMouse();
      return;
    }

    // 3. UI element check: Fireflies cannot see pointer directly over mode switching bar buttons, tweaks menu, search bar, bookmarks, clock, etc.
    // Zero buffer: only when cursor is directly over a UI element (not canvas). As soon as cursor is 1px off on canvas, they react.
    const target = e.target;
    const el = (target && target.closest) ? target : (document.elementFromPoint ? document.elementFromPoint(e.clientX, e.clientY) : null);
    if (!el || (el.tagName && el.tagName.toLowerCase() !== "canvas")) {
      deactivateMouse();
      return;
    }
    if (el.closest && el.closest(".top-bar, .choices, .choice, .modes-tip, .bookmarks-bar, .bm-menu, .tweaks, .tweaks-open, .composer, .stage, .clock, .greeting, .masthead, button, input, textarea, a")) {
      deactivateMouse();
      return;
    }

    // 4. Canvas coordinates
    const c = document.querySelector("canvas");
    if (!c) {
      deactivateMouse();
      return;
    }
    const r = c.getBoundingClientRect();
    const mx = e.clientX - r.left;
    const my = e.clientY - r.top;

    if (mx < 0 || my < 0 || mx > r.width || my > r.height) {
      deactivateMouse();
      return;
    }

    fireflyMouse.x = mx;
    fireflyMouse.y = my;
    fireflyMouse.active = true;
  };

  window.addEventListener("pointermove", handlePointer, { passive: true });
  window.addEventListener("pointerdown", handlePointer, { passive: true });
  window.addEventListener("pointerleave", deactivateMouse);
  document.addEventListener("pointerleave", deactivateMouse);
  window.addEventListener("mouseleave", deactivateMouse);
  document.addEventListener("mouseleave", deactivateMouse);
  window.addEventListener("mouseout", (e) => {
    if (!e.relatedTarget && !e.toElement) deactivateMouse();
  });
  document.addEventListener("mouseout", (e) => {
    if (!e.relatedTarget && !e.toElement) deactivateMouse();
  });
  window.addEventListener("blur", deactivateMouse);
  window.addEventListener("pointercancel", deactivateMouse);
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) deactivateMouse();
  });
}
const fireflyRipples = [];
const fireflyDefaults = {
  ...gt,
  density: 4,
  speed: 3,
  sway: 0.06,
  spread: 0.10,
  size: 0.85,
  farthest: 0.20,
  farBias: 2.0,
  grip: 3.0,
  separation: 110,
  trail: 2.2,
  trailFade: 0.6,
  shimmer: 0.2,
  sparkle: 0.15,
  flashRate: 1.0,
  synchrony: 0,
  glowRadius: 1.3,
  hoverPause: 1.2,
  clickScatter: 1.0
};
const G_firefly = {
  key: "fireflies",
  label: "Firefly",
  swatch: [225, 230, 55],
  defaults: fireflyDefaults,
  knobLimits: {
    speed: { min: 0.5, max: 6, step: 0.1 },
    density: { min: 0.5, max: 10, step: 0.1 }
  },
  controls: [
    ["Bioluminescence", [
      { key: "flashRate", label: "Flash rate", min: 0.2, max: 3, step: 0.05, hint: "How fast their bioluminescent lanterns cycle and pulse." },
      { key: "glowRadius", label: "Glow radius", min: 0.2, max: 3, step: 0.05, hint: "Size and intensity of the ambient glowing light halo cast onto surrounding grid cells." },
      { key: "hoverPause", label: "Hover pause", min: 0, max: 3, step: 0.05, hint: "How often and long fireflies pause in mid-air to hover while flashing." },
      { key: "clickScatter", label: "Click scatter", min: 0, max: 3, step: 0.1, hint: "How strongly fireflies scatter and dart away when you tap or click (0 = calm, 3 = explosive panic)." }
    ]]
  ],
  area: 24000,
  scale: 0.35,
  speed: 62,
  max: 360,
  trail: { light: [190, 180, 45], dark: [225, 240, 65] },
  create: (t) => ({
    ...t,
    phase: F(0, B),
    flash: 0,
    hovering: false,
    until: F(0, 1.5),
    startledUntil: 0
  }),
  enter(t, flock) {
    t.hovering = false;
    t.until = flock.time + F(0.5, 2.0);
    t.heading = flock.course;
  },
  update(t, flock, dt) {
    const i = flock.tuning;
    const now = flock.time;
    const isStartled = now < t.startledUntil;

    // 1. Reset per-creature force accumulator
    const o = flock.begin();

    // 2. Individual natural flash cycling (independent organic twinkling)
    const omega = B * 0.85 * (i.flashRate || 1.0) * (0.9 + 0.2 * t.roll);
    t.phase = (t.phase + dt * omega) % B;

    // Flash intensity: smooth natural photinus pulse curve
    const sPhase = Math.sin(t.phase);
    const rawFlash = sPhase > 0.05 ? Math.pow((sPhase - 0.05) / 0.95, 1.8) : 0;
    t.flash = isStartled ? Math.max(rawFlash, 0.95) : rawFlash;

    // 3. Hover pause state machine
    if (now >= t.until && !isStartled) {
      t.hovering = !t.hovering;
      if (t.hovering) {
        t.until = now + F(0.6, 1.8) * (i.hoverPause ?? 1.2);
      } else {
        t.until = now + F(1.0, 3.0);
      }
    }

    // 4. Movement, Course, Group Cohesion & Mouse Phototaxis
    const a = flock.cruise(t);
    const targetHeading = flock.heading + t.bias * (i.spread || 0);

    if (isStartled) {
      // Gentle scatter flit in opposite direction away from click
      flock.steer(t, t.heading, a * 1.6, 5.0);
    } else {
      // High-performance flock cohesion: sample 14 neighbors evenly across swarm (prevents O(N^2) bottleneck)
      let groupX = 0, groupY = 0, groupCount = 0;
      const clen = flock.creatures.length;
      const stride = Math.max(1, (clen / 14) | 0);
      const startIdx = (t.id * 7) % clen;
      for (let step = 0; step < 14; step++) {
        const j = (startIdx + step * stride) % clen;
        const other = flock.creatures[j];
        if (other === t) continue;
        const cdx = other.x - t.x, cdy = other.y - t.y;
        const cd2 = cdx * cdx + cdy * cdy;
        if (cd2 < 48400) { // within 220px
          groupX += cdx;
          groupY += cdy;
          groupCount++;
          if (groupCount >= 4) break;
        }
      }
      if (groupCount > 0) {
        o.x += (groupX / groupCount) * 0.32;
        o.y += (groupY / groupCount) * 0.32;
      }

      // Check mouse pointer attraction (phototaxis with fast dist2 check)
      let attracted = false;
      if (typeof document !== "undefined" && typeof document.hasFocus === "function" && !document.hasFocus()) {
        fireflyMouse.active = false;
        fireflyMouse.x = -1000;
        fireflyMouse.y = -1000;
      }
      if (fireflyMouse.active) {
        const mdx = fireflyMouse.x - t.x;
        const mdy = fireflyMouse.y - t.y;
        const md2 = mdx * mdx + mdy * mdy;
        const attractRadius = 400;
        const attractRadius2 = attractRadius * attractRadius; // 160000

        if (md2 < attractRadius2) {
          attracted = true;
          const mdist = Math.sqrt(md2);
          const mAngle = Math.atan2(mdy, mdx);

          if (mdist < 75) {
            // Locked around cursor: permanent lively buzzing and swirling orbit (inward pull prevents drift away)
            const inwardPull = mdist > 45 ? 0.28 : -0.15;
            const swirlDirection = (t.id % 2 === 0 ? 1 : -1);
            const swirl = mAngle + Math.PI * 0.5 * swirlDirection + inwardPull;
            flock.steer(t, swirl, a * 0.45, 4.5);
            o.x += Math.sin(now * 3.6 + t.id) * 22;
            o.y += Math.cos(now * 3.1 + t.id * 1.3) * 22;
          } else {
            // Strongly fly towards mouse pointer without leaking downstream
            const pull = Math.min(1.0, 1.2 - mdist / attractRadius);
            flock.steer(t, mAngle, a * (1.1 + pull * 0.5), 4.0);
            o.x += (mdx / mdist) * 18 * pull;
            o.y += (mdy / mdist) * 18 * pull;
          }
        }
      }

      if (!attracted) {
        if (t.hovering) {
          // Gentle hovering sway
          o.x += Math.sin(now * 2.8 + t.id) * 16;
          o.y += Math.cos(now * 2.2 + t.id * 1.6) * 18;
          flock.steer(t, targetHeading, a * 0.25, 3.0);
        } else {
          // Normal cruising diagonal flutter from bottom-left to top-right
          const flutter = Math.sin(now * 7 + t.id * 2.5) * 14;
          o.x += -Math.sin(t.heading) * flutter;
          o.y += Math.cos(t.heading) * flutter;
          flock.steer(t, targetHeading, a * 1.05, i.grip || 3.0);
        }
      }
    }

    // 5. Separation
    flock.separate(t, i.separation || 110, 0.35);

    // 6. Movement integration
    const maxSpd = a * (isStartled ? 2.0 : 1.4);
    const spd = flock.move(t, dt, maxSpd);
    flock.passed(t, 40) && flock.reenter(t);

    // 7. Orientation banking along velocity/target
    if (spd > 6) {
      flock.face(t, dt, isStartled ? 10 : 5, isStartled ? t.heading : void 0);
    }
  },
  startle(t, dx, dy, r, flock) {
    const scatterMult = flock.tuning.clickScatter ?? 1.0;
    if (scatterMult <= 0.01) return;
    const scatterAngle = Math.atan2(dy, dx) + (Math.random() - 0.5) * 0.25;
    const scatterSpeed = (170 + 140 * r) * t.depth * scatterMult;
    t.vx = Math.cos(scatterAngle) * scatterSpeed;
    t.vy = Math.sin(scatterAngle) * scatterSpeed;
    t.heading = scatterAngle;
    t.hovering = false;
    t.startledUntil = flock.time + 0.65 * Math.min(1.5, Math.max(0.3, scatterMult));
    t.until = t.startledUntil + 0.5;
    t.phase = Math.PI * 0.5; // Trigger bright flash burst
    t.flash = 1.0;
  },
  draw(t, pen, flock) {
    const i = flock.tuning;
    const flash = t.flash || 0;
    const depth = t.depth || 1;
    const fog = (1 - depth) * (flock.tuning.fog ?? 0.75);
    const cw = pen.cw || 12;
    const ch = pen.ch || 18;
    const isDark = pen.theme === "dark";

    // 50/50 Yellow and Green Fireflies
    const isYellow = (t.id % 2 === 0);

    let bodyColor, headColor, lanternColor, lanternBg, haloColor, wingColor;
    if (isYellow) {
      if (isDark) {
        bodyColor = [85, 75, 45];
        headColor = [90, 80, 48];
        lanternColor = [255, Math.round(210 + 45 * flash), Math.round(25 + 60 * (1 - flash))];
        lanternBg = [Math.round(145 * flash + 35), Math.round(110 * flash + 25), 10];
        haloColor = [255, 235, 60];
        wingColor = [190, 185, 140];
      } else {
        bodyColor = [105, 90, 50];
        headColor = [115, 98, 55];
        lanternColor = [220, Math.round(165 + 50 * flash), 20];
        lanternBg = [250, 238, 160];
        haloColor = [225, 180, 30];
        wingColor = [140, 130, 90];
      }
    } else {
      if (isDark) {
        bodyColor = [65, 82, 55];
        headColor = [70, 88, 55];
        lanternColor = [Math.round(180 + 75 * flash), 255, Math.round(55 * (1 - flash * 0.7))];
        lanternBg = [Math.round(40 + 130 * flash), Math.round(65 + 175 * flash), Math.round(15 * (1 - flash))];
        haloColor = [180, 250, 60];
        wingColor = [165, 190, 155];
      } else {
        bodyColor = [75, 95, 60];
        headColor = [85, 105, 65];
        lanternColor = [Math.round(130 + 55 * flash), Math.round(195 + 30 * flash), 30];
        lanternBg = [215, 240, 150];
        haloColor = [140, 195, 30];
        wingColor = [110, 140, 100];
      }
    }

    // Depth LOD: Far-background fireflies render as a single twinkling dot for optical depth & high FPS
    const isDistant = depth < 0.28;

    if (isDistant) {
      // Single glowing dot (lantern in the distance)
      const lanternGlyph = flash > 0.45 ? "•" : "·";
      pen.spot(t.x, t.y, lanternGlyph, lanternColor, lanternBg, fog);
      if (flash > 0.3) {
        pen.dot(t.x, t.y - ch, ".", haloColor, 1, Math.max(0, 1 - flash * 0.45 * depth));
      }
      return;
    }

    const cos = Math.cos(t.heading);
    const sin = Math.sin(t.heading);
    const nx = -sin, ny = cos;

    // 1. Thorax / Body: center cell
    pen.dot(t.x, t.y, "o", bodyColor, 1, fog + 0.06);

    // 2. Head: tiny dot in front along heading
    const headX = t.x + cos * (cw * 0.85);
    const headY = t.y + sin * (ch * 0.85);
    pen.dot(headX, headY, "·", headColor, 1, fog + 0.12);

    // 3. Subtle micro-wings on sides (delicate flutter)
    const flap = Math.sin(flock.time * 24 + t.id * 3);
    const wingL = flap > 0 ? "\\" : "-";
    const wingR = flap > 0 ? "/" : "-";
    pen.dot(t.x + nx * (cw * 0.78), t.y + ny * (ch * 0.65), wingL, wingColor, 1, fog + 0.38);
    pen.dot(t.x - nx * (cw * 0.78), t.y - ny * (ch * 0.65), wingR, wingColor, 1, fog + 0.38);

    // 4. Lantern: glowing cell at rear abdomen
    const lx = t.x - cos * (cw * 0.8);
    const ly = t.y - sin * (ch * 0.8);
    const lanternGlyph = flash > 0.45 ? "●" : (flash > 0.18 ? "•" : "·");
    pen.spot(lx, ly, lanternGlyph, lanternColor, lanternBg, fog);

    // 5. Noticeable External Bioluminescent Light Halo around lantern
    if (flash > 0.15) {
      const haloPower = flash * (i.glowRadius ?? 1.3) * depth;

      // Radius 1: 4 orthogonal neighboring cells
      const r1 = [
        [-cw, 0], [cw, 0], [0, -ch], [0, ch]
      ];
      for (let j = 0; j < r1.length; j++) {
        const fog1 = Math.max(0, 1 - haloPower * 0.85);
        if (fog1 < 0.96) {
          pen.dot(lx + r1[j][0], ly + r1[j][1], flash > 0.65 ? "·" : ".", haloColor, 1, fog1);
        }
      }

      // Radius 2: Diagonal and wider cells for bright foreground flashes
      if (depth > 0.65 && flash > 0.55 && haloPower > 0.5) {
        const r2 = [
          [-cw, -ch], [cw, -ch], [-cw, ch], [cw, ch],
          [-cw * 2, 0], [cw * 2, 0], [0, -ch * 2], [0, ch * 2]
        ];
        for (let j = 0; j < r2.length; j++) {
          const fog2 = Math.max(0, 1 - haloPower * 0.42);
          if (fog2 < 0.96) {
            pen.dot(lx + r2[j][0], ly + r2[j][1], ".", haloColor, 1, fog2);
          }
        }
      }

      // Trail energy
      if (flash > 0.3 && depth > 0.4) {
        pen.shed(lx, ly, flash * 0.45 * depth);
      }
    }
  },
  prepare(flock, dt) {
    const now = flock.time;
    for (let i = fireflyRipples.length - 1; i >= 0; i--) {
      if (now - fireflyRipples[i].born > fireflyRipples[i].duration || Math.abs(now - fireflyRipples[i].born) > 30) {
        fireflyRipples.splice(i, 1);
      }
    }
  },
  tap(x, y, flock) {
    fireflyRipples.push({
      x,
      y,
      born: flock.time,
      duration: 1.8,
      maxRadius: 260
    });
    if (fireflyRipples.length > 8) fireflyRipples.splice(0, fireflyRipples.length - 8);

    const scatterMult = flock.tuning.clickScatter ?? 1.0;
    if (scatterMult <= 0.01) return;

    // Scatter nearby fireflies in opposite direction (scales with Click Scatter slider)
    const scareRadius = 210 * Math.min(1.6, Math.max(0.4, scatterMult));
    for (const c of flock.creatures) {
      const dx = c.x - x, dy = c.y - y, dist = Math.hypot(dx, dy) || 1;
      if (dist > scareRadius) continue;
      const r = 1 - dist / scareRadius;
      G_firefly.startle(c, dx / dist, dy / dist, r, flock);
    }
  },
  drawAll(flock, pen) {
    const now = flock.time;
    const rippleColor = pen.theme === "dark" ? [235, 245, 90] : [160, 185, 40];
    const cw = pen.cw || 12;
    const waveSpeed = 140;
    const offsets = [0, 0.18, 0.36];

    for (let ri = 0; ri < fireflyRipples.length; ri++) {
      const rip = fireflyRipples[ri];
      const age = now - rip.born;
      if (age < 0 || age > rip.duration) continue;

      for (let wi = 0; wi < offsets.length; wi++) {
        const wAge = age - offsets[wi];
        if (wAge <= 0) continue;
        const r = wAge * waveSpeed;
        if (r > rip.maxRadius) continue;

        const life = wAge / rip.duration;
        const easeIn = Math.min(1.0, wAge / 0.12);
        const decay = Math.pow(1 - life, 2.2);
        const amp = easeIn * decay * (1 - wi * 0.2);
        if (amp <= 0.02) continue;
        const fog = Math.max(0.0, 1 - amp * 1.05);

        if (r < 8) {
          pen.dot(rip.x - r, rip.y, "·", rippleColor, 1, fog);
          pen.dot(rip.x + r, rip.y, "·", rippleColor, 1, fog);
          pen.dot(rip.x, rip.y - r * 0.75, "·", rippleColor, 1, fog);
          pen.dot(rip.x, rip.y + r * 0.75, "·", rippleColor, 1, fog);
        } else {
          const count = Math.max(8, Math.floor((2 * Math.PI * r) / (cw * 1.3)));
          for (let k = 0; k < count; k++) {
            const theta = (k / count) * Math.PI * 2;
            const px = rip.x + Math.cos(theta) * r;
            const py = rip.y + Math.sin(theta) * (r * 0.75);
            const glyph = (k % 3 === 0) ? "*" : (k % 2 === 0 ? "·" : ".");
            pen.dot(px, py, glyph, rippleColor, 1, fog);
          }
        }
      }
    }

    for (const c of flock.creatures) {
      G_firefly.draw(c, pen, flock);
    }
  }
};
const ct={butterflies:gs,koi:Jn,jellyfish:Nn,dragonflies:rn,frogs:En,cranes:Rs,crabs:vs,turtles:G_turtle,fireflies:G_firefly},jn=(()=>{let o=Object.keys(ct);try{const s=localStorage.getItem("ascii-animals:animal-order");if(s){const p=JSON.parse(s);if(Array.isArray(p)&&p.length){const v=p.filter(k=>k in ct),r=o.filter(k=>!v.includes(k));o=[...v,...r]}}}catch(e){}return o})(),Pt=1/60,We=t=>typeof t=="string"?ct[t]:t,_e=2;class ti{constructor(e,{animal:s="butterflies",count:i,theme:n="light",tuning:a}={}){S(this,"tuning");S(this,"animal");S(this,"flock");S(this,"renderer");S(this,"count");S(this,"raf",0);S(this,"last",0);S(this,"acc",0);S(this,"visible",!0);S(this,"reducedMotion");S(this,"resizeObserver");S(this,"intersectionObserver");S(this,"disposed",!1);S(this,"frame",e=>{this.raf=requestAnimationFrame(this.frame);const mf=this.tuning.fps||60,mi=1e3/mf;if(e-this.last<mi-1)return;const s=Math.min(.04,(e-this.last)/1e3);this.last=e,this.acc+=s;let i=0;for(;this.acc>=Pt&&i<_e;)this.flock.step(Pt),this.acc-=Pt,i++;i===_e&&(this.acc=0),this.renderer.render(this.flock,s)});S(this,"onMotionPreference",()=>{this.reducedMotion.matches?(cancelAnimationFrame(this.raf),this.drawStill()):this.schedule()});S(this,"onPointerDown",e=>{if(this.reducedMotion.matches||e.target!==this.canvas)return;const s=this.canvas.getBoundingClientRect();this.flock.startle(e.clientX-s.left,e.clientY-s.top)});var o;this.canvas=e,this.count=i,this.animal=We(s),this.tuning={...this.animal.defaults,...a},this.flock=new ge(this.animal,this.tuning,i),this.flock._themeDark=(n==="dark"),this.renderer=new qs(e,this.tuning),this.renderer.setFontFamily(getComputedStyle(e).fontFamily),this.renderer.setAnimal(this.animal,this.tuning),this.renderer.setTheme(n),this.reducedMotion=window.matchMedia("(prefers-reduced-motion: reduce)"),this.resizeObserver=new ResizeObserver(()=>this.resize()),this.resizeObserver.observe(e),this.intersectionObserver=new IntersectionObserver(([r])=>{this.visible=r.isIntersecting,this.schedule()}),this.intersectionObserver.observe(e),document.addEventListener("visibilitychange",()=>{document.hidden?(cancelAnimationFrame(this.raf),this.visible=!1):(this.visible=!0,this.schedule())}),this.reducedMotion.addEventListener("change",this.onMotionPreference),window.addEventListener("pointerdown",this.onPointerDown,{passive:!0}),this.resize(),(o=document.fonts)==null||o.load(`600 16px ${getComputedStyle(e).fontFamily}`).then(()=>{!this.disposed&&this.reducedMotion.matches&&this.drawStill()}),this.schedule()}destroy(){this.disposed=!0,cancelAnimationFrame(this.raf),this.resizeObserver.disconnect(),this.intersectionObserver.disconnect(),this.reducedMotion.removeEventListener("change",this.onMotionPreference),window.removeEventListener("pointerdown",this.onPointerDown),this.flock&&this.flock.destroy&&this.flock.destroy()}setAnimal(e,s){this.flock&&this.flock.destroy&&this.flock.destroy(),this.animal=We(e),this.tuning={...this.animal.defaults,...s},this.flock=new ge(this.animal,this.tuning,this.count),this.flock._themeDark=(this.renderer.theme==="dark"),this.renderer.setAnimal(this.animal,this.tuning),this.resize()}set(e,s){this.tuning[e]=s,e==="detail"?this.resize():(e==="hueShift"||e==="grid")&&this.renderer.restyle(),this.reducedMotion.matches&&this.drawStill()}setTheme(e){this.flock&&(this.flock._themeDark=(e==="dark")),this.renderer.setTheme(e),this.reducedMotion.matches&&this.drawStill()}resize(){const e=this.canvas.getBoundingClientRect();if(e.width<1||e.height<1)return;const s=Math.min(window.devicePixelRatio||1,2);this.renderer.resize(e.width,e.height,s),this.flock.resize(e.width,e.height),this.reducedMotion.matches&&this.drawStill()}schedule(){cancelAnimationFrame(this.raf),!(this.disposed||!this.visible||this.reducedMotion.matches)&&(this.last=performance.now(),this.raf=requestAnimationFrame(this.frame))}drawStill(){if(this.flock.time<4)for(let e=0;e<240;e++)this.flock.step(Pt);this.renderer.render(this.flock,Pt)}}function ei(t,e=new Date){const s=e.getHours();return s>=5&&s<12?`Good morning, ${t}`:s>=12&&s<17?`Good afternoon, ${t}`:s>=17&&s<22?`Good evening, ${t}`:`Still up, ${t}?`}function si(t){const e=document.querySelector(".greeting");if(!e)return;let prev="";const s=()=>{const txt=ei(t);if(txt!==prev){prev=txt;if(e.textContent!==txt)e.textContent=txt}};s(),setInterval(s,6e4)}function ni(){const t=document.querySelector(".composer"),e=t.querySelector("textarea"),s=t.querySelector(".send");let lastTextLen=0,lastHadNl=!1,lastDis=s.disabled;function i(){const val=e.value,len=val.length,hasNl=val.indexOf("\n")>=0,dis=len===0||val.trim()==="";if(dis!==lastDis){lastDis=dis;s.disabled=dis}if(!hasNl&&!lastHadNl&&len<24&&lastTextLen<24){lastTextLen=len;return}lastTextLen=len,lastHadNl=hasNl,e.style.height="auto";const sh=e.scrollHeight;e.style.height=`${sh}px`,e.style.overflowY=sh>e.clientHeight+1?"auto":"hidden"}e.addEventListener("input",i),matchMedia("(hover: hover) and (pointer: fine)").matches&&e.focus({preventScroll:!0}),e.addEventListener("keydown",n=>{n.key==="Enter"&&!n.shiftKey&&!n.isComposing&&(n.preventDefault(),t.requestSubmit())}),t.addEventListener("submit",n=>{n.preventDefault();const a=e.value.trim();a&&(t.dispatchEvent(new CustomEvent("chat:submit",{detail:{text:a}})),e.value="",i())})}function ii(t,e,s,i){var h;const n=document.createElement("span");n.className="thumb",n.setAttribute("aria-hidden","true"),t.append(n);let _dragBtn=null,_didDrag=!1;const a=e.map(l=>{const c=document.createElement("button");c.type="button",c.setAttribute("role","radio"),c.setAttribute("draggable","true"),c.dataset.value=l.value;const d=l.swatch?`<span class="dot" style="--swatch: ${l.swatch}" aria-hidden="true"></span>`:"";c.innerHTML=`${d}<span>${l.label}</span>`;c.addEventListener("click",()=>{_didDrag?(_didDrag=!1):r(l.value,!0)});c.addEventListener("dragstart",ev=>{_dragBtn=c,_didDrag=!1,c.classList.add("dragging"),ev.dataTransfer&&(ev.dataTransfer.effectAllowed="move",ev.dataTransfer.setData("text/plain",l.value))});c.addEventListener("dragover",ev=>{ev.preventDefault(),ev.dataTransfer&&(ev.dataTransfer.dropEffect="move");if(!_dragBtn||_dragBtn===c)return;_didDrag=!0;const rect=c.getBoundingClientRect();ev.clientX<rect.left+rect.width/2?t.insertBefore(_dragBtn,c):t.insertBefore(_dragBtn,c.nextSibling);o()});c.addEventListener("dragend",()=>{_dragBtn&&(_dragBtn.classList.remove("dragging"),_dragBtn=null);const nbs=Array.from(t.querySelectorAll('button[role="radio"]'));a.splice(0,a.length,...nbs);const no=nbs.map(b=>b.dataset.value);try{localStorage.setItem("ascii-animals:animal-order",JSON.stringify(no));typeof chrome!=="undefined"&&chrome.storage&&chrome.storage.local&&chrome.storage.local.set({"ascii-animals:animal-order":JSON.stringify(no)})}catch(err){}o();setTimeout(()=>{_didDrag=!1},120)});t.append(c);return c});const topBar=t.closest(".top-bar")||t.parentElement;if(topBar&&!topBar.querySelector(".modes-tip")){const tip=document.createElement("div");tip.className="modes-tip",tip.textContent="Hold and drag to reorder modes",tip.setAttribute("aria-hidden","true"),topBar.append(tip)}function o(){const l=a.find(c=>c.getAttribute("aria-checked")==="true");l&&(n.style.translate=`${l.offsetLeft}px 0`,n.style.width=`${l.offsetWidth}px`)}function r(l,c){for(const d of a){const u=d.dataset.value===l;d.setAttribute("aria-checked",String(u)),d.tabIndex=u?0:-1,u&&d.scrollIntoView({block:"nearest",inline:"nearest"})}o(),c&&i(l)}t.addEventListener("keydown",l=>{const c=a.indexOf(document.activeElement);if(c<0||l.key!=="ArrowRight"&&l.key!=="ArrowLeft")return;l.preventDefault();const d=a[(c+(l.key==="ArrowRight"?1:-1)+a.length)%a.length];d.focus(),r(d.dataset.value,!0)}),r(s,!1),(h=document.fonts)==null||h.ready.then(o),window.addEventListener("resize",o)}const le="ascii-animals:",re=new URLSearchParams(location.search),ai=Number(re.get("count"))||void 0,Ue=t=>t!==null&&t in ct;let he=null;try{he=localStorage.getItem(le+"animal")}catch{}let tt=Ue(re.get("animal"))?re.get("animal"):Ue(he)?he:"butterflies";const Gt=new ti(document.querySelector("canvas"),{animal:tt,count:ai,theme:"dark"}),ce=t=>`${le}tweaks:${t}`;function Qe(t){const e=ct[t],s=new Set(e.hide??[]);return i=>{const n=o=>{if("toggle"in o)return i.toggle(o.key,o.label,o.hint);const min=(e.knobLimits&&e.knobLimits[o.key]?.min)??o.min,max=(e.knobLimits&&e.knobLimits[o.key]?.max)??o.max,step=(e.knobLimits&&e.knobLimits[o.key]?.step)??o.step,r=i.knob(o.key,o.label,min,max,step,o.hint),h=o.disabledWhen;return h?{...r,disabled:()=>!!Gt.tuning[h]}:r},a=o=>o.filter(r=>!s.has(r.key)).map(n);return[["General",[i.knob("fps","Max FPS",30,144,5,"Target frame rate limit (default 60). Set to 60 or 120+ for high-refresh screens, or lower to save battery."),i.choice("Clock",[{label:"12 hr",value:"12"},{label:"24 hr",value:"24"}],"Choose between a 12 hour clock format or 24 hour clock format(or just simply click on the clock to do so)")]],["Movement",a(ue.movement)],...e.controls.map(([o,r])=>[o,r.map(n)]),["Look",a(ue.look.filter(r=>r.key!=="fps"))]]}}let Ge=qe(Gt,ct[tt].defaults,Qe(tt),{storageKey:ce(tt)});window.addEventListener("storage",t=>{t.key===ce(tt)&&location.reload()});ii(document.querySelector(".choices"),jn.map(t=>({value:t,label:ct[t].label,swatch:`rgb(${ct[t].swatch.join(",")})`})),tt,t=>{tt=t,Gt.setAnimal(tt),Ge.destroy(),Ge=qe(Gt,ct[tt].defaults,Qe(tt),{storageKey:ce(tt)});try{localStorage.setItem(le+"animal",tt)}catch{}});ni();si(localStorage.getItem("ascii-animals:name")||"ekaansh");
