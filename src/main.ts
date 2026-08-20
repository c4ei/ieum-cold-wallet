import { invoke } from '@tauri-apps/api/core';
import './style.css';

type VaultInfo={address:string,created_at:string,version:number};
type UnsignedTx={chain_id:number,nonce:number,gas_price:string,gas_limit:number,to:string,value:string,data?:string};

const app=document.querySelector<HTMLDivElement>('#app')!;
app.innerHTML=`
<aside><div class="mark">∞</div><div><b>IEUM</b><small>COLD WALLET</small></div></aside>
<main>
 <header><div><p>OFFLINE SIGNER · MAINNET 21004</p><h1>키는 이 장치를<br><em>떠나지 않습니다.</em></h1></div><span id="status" class="safe">NETWORK DISABLED</span></header>
 <section class="grid">
  <article><h2>1. USB 금고</h2><label>금고 파일 경로<input id="vault" value="ieum-foundation.vault.json"></label><label>비밀번호<input id="password" type="password" autocomplete="off" minlength="12"></label><div class="buttons"><button id="create">새 금고 생성</button><button id="inspect" class="secondary">주소 확인</button></div><div id="vault-result" class="result">아직 잠긴 상태입니다.</div></article>
  <article><h2>2. 거래 검토</h2><label>서명 전 거래 JSON<textarea id="tx" spellcheck="false" placeholder='{"chain_id":21004,"nonce":0,"gas_price":"1000000000000","gas_limit":21000,"to":"0x...","value":"1000000000000000000","data":"0x"}'></textarea></label><button id="review" class="secondary">거래 검토</button><div id="review-result" class="result">Chain ID, 주소, 금액과 수수료를 확인합니다.</div></article>
  <article class="wide"><h2>3. 오프라인 서명</h2><div class="warning">화면의 수신 주소와 금액을 독립적으로 대조한 뒤 서명하세요. 서명 결과에는 개인키가 포함되지 않습니다.</div><button id="sign" disabled>검토한 거래 서명</button><label>서명된 Raw Transaction<textarea id="signed" readonly></textarea></label></article>
 </section>
 <footer>IEUM Cold Wallet v0.1.2 · software offline signer · secure-element hardware wallet이 아닙니다.</footer>
</main>`;

const $=<T extends HTMLElement>(id:string)=>document.getElementById(id) as T;
const vault=$<HTMLInputElement>('vault'), password=$<HTMLInputElement>('password'), tx=$<HTMLTextAreaElement>('tx');
let reviewed:UnsignedTx|null=null;
const message=(id:string,text:string,error=false)=>{const node=$(id);node.textContent=text;node.classList.toggle('error',error)};

$('create').onclick=async()=>{try{const info=await invoke<VaultInfo>('create_vault',{path:vault.value,password:password.value});message('vault-result',`주소 ${info.address}\n생성 ${info.created_at}`);password.value=''}catch(e){message('vault-result',String(e),true)}};
$('inspect').onclick=async()=>{try{const info=await invoke<VaultInfo>('inspect_vault',{path:vault.value});message('vault-result',`주소 ${info.address}\n금고 형식 v${info.version}`)}catch(e){message('vault-result',String(e),true)}};
$('review').onclick=async()=>{try{reviewed=JSON.parse(tx.value);const result=await invoke<string>('review_transaction',{transaction:reviewed});message('review-result',result);($<HTMLButtonElement>('sign')).disabled=false}catch(e){reviewed=null;($<HTMLButtonElement>('sign')).disabled=true;message('review-result',String(e),true)}};
$('sign').onclick=async()=>{if(!reviewed)return;try{const raw=await invoke<string>('sign_transaction',{path:vault.value,password:password.value,transaction:reviewed});$<HTMLTextAreaElement>('signed').value=raw;password.value='';reviewed=null;($<HTMLButtonElement>('sign')).disabled=true;message('review-result','서명 완료. 비밀번호와 복호화 키를 메모리에서 제거했습니다.')}catch(e){message('review-result',String(e),true)}};
window.addEventListener('blur',()=>{password.value=''});
