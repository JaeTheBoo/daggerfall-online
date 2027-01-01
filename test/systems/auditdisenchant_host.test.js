import {test} from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import path from 'node:path';
import {createRequire} from 'node:module';
import {pathToFileURL} from 'node:url';
const root=path.resolve(process.env.DAGGERFALL_ONLINE_REPO??new URL('../../',import.meta.url).pathname);
const require=createRequire(path.join(root,'package.json'));
const {parse}=require('acorn');
// PIN MOVED (HOST-SPLIT PROFESSIONS): the callback is scenes/professionsHost.js's, reading the host's live names through `host`
const source=readFileSync(path.join(root,'src/scenes/professionsHost.js'),'utf8');
let fn;
function walk(n){if(!n||typeof n!=='object')return;if(n.type==='Property'&&n.key?.name==='disenchant'&&source.slice(n.value.start,n.value.end).includes('modes?.enchantHere'))fn=source.slice(n.value.start,n.value.end);for(const v of Object.values(n))if(Array.isArray(v))v.forEach(walk);else if(v&&typeof v==='object')walk(v);}
walk(parse(source,{ecmaVersion:'latest',sourceType:'module'}));assert.ok(fn,'production disenchant host callback found');
const {realmGoldAct}=await import(pathToFileURL(path.join(root,'src/systems/realmSaves.js')));
const {disenchantLostText}=await import(pathToFileURL(path.join(root,'src/ui/professions/disenchant/disenchantRun.js')));   // the success line's word on lost Essence, a module name the callback reads
const defer=()=>{let resolve;return {promise:new Promise(r=>{resolve=r}),resolve:r=>resolve(r)}};
test('a realm disenchant rollback restores only the initiating inventory after a character switch',async()=>{
 const pending=defer(),piece={provenance:'aaaaaaaaaaaaaaaa',name:'Gold Ruby Ring'},itemsA=[piece],itemsB=[{name:'B item'}];
 const playerEntity={characterId:'A',items:itemsA,gold:1000};let checkpoints=0;
 const env={playerEntity,modes:{enchantHere:()=>({kind:'shop',fee:50})},totalGoldAmount:p=>p.gold,itemLongName:p=>p.name,disenchantLostText,
  characterIdOf:p=>p.characterId,storedSession:()=>({id:'account-A'}),appStorage:()=>null,
  realmSession:{transact:fn=>fn({id:'record-A',lease:'lease-A',seq:1})},realmGoldAct,onlineCheckpoint:()=>checkpoints++,
  profBook:{payDisenchantFee:async()=>({ok:true}),disenchant:()=>pending.promise,refresh:async()=>({ok:true})},deductGold:(p,n)=>p.gold-=n,saveSoon:{changed:()=>{}},accountRefusalText:x=>x,
  fees:{press:()=>({home:false})},workRefusalText:r=>r?.error};   // no home: the page pays the station (stationFeeHost.js)
 const host=Function(...Object.keys(env),'host',`return (${fn})`)(...Object.values(env),env);const action=host(piece.provenance);
 await new Promise(r=>setImmediate(r));assert.equal(itemsA.length,0,'original piece reserved before request');
 playerEntity.characterId='B';playerEntity.items=itemsB;
 pending.resolve({ok:false,error:'prof-piece-busy',elsewhere:true});const r=await action;
 assert.deepEqual(itemsB,[{name:'B item'}],'rollback must not put A ring into B pack');
 assert.deepEqual(itemsA,[piece],'original collection receives rollback');assert.equal(playerEntity.gold,1000);assert.equal(r.ok,false);
 assert.equal(checkpoints,1,'completion must not checkpoint the next character');
});
for (const switchIdentity of [false,true]) test(`confirmed realm success ${switchIdentity?'after a switch is not rolled back or charged to the next character':'removes the item and charges its own character'}`,async()=>{
 const pending=defer(),piece={provenance:'aaaaaaaaaaaaaaaa',name:'Gold Ruby Ring'},itemsA=[piece],itemsB=[{name:'B item'}];
 const playerEntity={characterId:'A',items:itemsA,gold:1000};let checkpoints=0,saves=0;
 const env={playerEntity,modes:{enchantHere:()=>({kind:'shop',fee:50})},totalGoldAmount:p=>p.gold,itemLongName:p=>p.name,disenchantLostText,
  characterIdOf:p=>p.characterId,storedSession:()=>({id:'account-A'}),appStorage:()=>null,
  realmSession:{transact:fn=>fn({id:'record-A',lease:'lease-A',seq:1})},realmGoldAct,onlineCheckpoint:()=>checkpoints++,
  profBook:{payDisenchantFee:async()=>({ok:true}),disenchant:()=>pending.promise,refresh:async()=>({ok:true})},deductGold:(p,n)=>p.gold-=n,saveSoon:{changed:()=>saves++},accountRefusalText:x=>x,
  fees:{press:()=>({home:false})},workRefusalText:r=>r?.error};   // no home: the page pays the station (stationFeeHost.js)
 const host=Function(...Object.keys(env),'host',`return (${fn})`)(...Object.values(env),env);const action=host(piece.provenance);
 await new Promise(r=>setImmediate(r));if(switchIdentity){playerEntity.characterId='B';playerEntity.items=itemsB;}
 pending.resolve({ok:true,data:{essence:21,xp:315,realm:{seq:2}},...(switchIdentity?{elsewhere:true}:{})});const r=await action;
 assert.deepEqual(itemsA,[],'completed server action must never restore its item');assert.deepEqual(itemsB,[{name:'B item'}]);
 assert.equal(playerEntity.gold,switchIdentity?1000:950);assert.equal(r.ok,!switchIdentity);assert.equal(checkpoints,switchIdentity?1:2);assert.equal(saves,switchIdentity?0:1);
});

const {createProfBook}=await import(pathToFileURL(path.join(root,'src/net/profBook.js')));
const {workRefusalText}=await import(pathToFileURL(path.join(root,'src/scenes/stationFeeHost.js')));
const AWAY='The realm did not answer. Try again in a moment.';
const memStorage=()=>{const kept=new Map();return {getItem:(key)=>kept.get(key)??null,setItem:(key,value)=>kept.set(key,String(value))};};
/** A home's session as a realm disenchant meets it. While a transaction holds the home's lease the home answers no act
 *  (realmHome.js askAct), so a station's fee asked then is refused in the away words and never sent. */
function homeSession(){
 const session={holding:false,feesAsked:[],transacts:0,
  async transact(call){session.transacts++;session.holding=true;try{return await call({id:'record-A',lease:'lease-A',seq:1});}finally{session.holding=false;}},
  press:()=>({home:true,pay:async()=>{session.feesAsked.push(session.holding?'inside the hold':'before the hold');return session.holding?{ok:false,text:AWAY}:{ok:true,st:{v:'voucher-1'}};}})};
 return session;
}
/** The host's disenchant over a real book, a home that takes the fee, and a station charging `fee`. */
function realmStand({fee,payRefusal=null}){
 const piece={provenance:'aaaaaaaaaaaaaaaa',name:'Platinum Perfect Sapphire Ring'},items=[piece];
 const playerEntity={characterId:'A',items,gold:1000};const session=homeSession(),doorAsked=[];let checkpoints=0;
 if(payRefusal)session.press=()=>({home:true,pay:async()=>{session.feesAsked.push('before the hold');return {ok:false,text:payRefusal};}});
 const door={account:()=>'account-A',disenchant:async(character,provenance,requestId,realm,station)=>{doorAsked.push({realm,station});return {ok:true,data:{essence:28,xp:140,realm:{seq:2}}};}};
 const env={playerEntity,modes:{enchantHere:()=>({kind:fee>0?'shop':'home',fee})},totalGoldAmount:p=>p.gold,itemLongName:p=>p.name,disenchantLostText,
  characterIdOf:p=>p.characterId,storedSession:()=>({id:'account-A'}),appStorage:()=>null,realmSession:session,realmGoldAct,onlineCheckpoint:()=>checkpoints++,
  profBook:createProfBook({door,storage:memStorage(),character:()=>'A',sleep:async()=>{}}),deductGold:(p,n)=>p.gold-=n,saveSoon:{changed:()=>{}},
  fees:{press:(...station)=>session.press(...station)},workRefusalText};
 const host=Function(...Object.keys(env),'host',`return (${fn})`)(...Object.values(env),env);
 return {piece,items,playerEntity,session,doorAsked,checkpoints:()=>checkpoints,disenchant:()=>host(piece.provenance)};
}
for (const [where,fee] of [["a caravan, whose free station no record of the service holds",0],["a Mages Guild hall",50]]) test(`a realm disenchant at ${where} pays the station's fee before the hold, and the work carries its voucher (mutants: the fee asked inside the hold)`,async()=>{
 const stand=realmStand({fee});const r=await stand.disenchant();
 assert.equal(r.ok,true,r.text);assert.notEqual(r.text,AWAY);
 assert.deepEqual(stand.session.feesAsked,['before the hold'],'the fee asked once, while the home still answers acts');
 assert.deepEqual(stand.doorAsked.map((ask)=>ask.station),[{v:'voucher-1'}],"the work carries the fee's voucher");
 assert.equal(stand.doorAsked[0].realm.lease,'lease-A','and names the record under the lent lease');
 assert.deepEqual(stand.items,[],'the piece is gone');assert.equal(stand.playerEntity.gold,1000,'the home took the fee, not the page');
});
test("a realm disenchant whose fee the home refuses says the fee's words, and leaves the piece, the record and the service alone",async()=>{
 const stand=realmStand({fee:50,payRefusal:'You do not have enough gold for the fee.'});const r=await stand.disenchant();
 assert.deepEqual([r.ok,r.text],[false,'You do not have enough gold for the fee.']);
 assert.deepEqual(stand.items,[stand.piece]);assert.equal(stand.session.transacts,0,'no hold');assert.equal(stand.checkpoints(),0);assert.deepEqual(stand.doorAsked,[]);
});
