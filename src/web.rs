pub fn pagina()->String{ r##"<!doctype html><html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>ARA 2079</title><style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:linear-gradient(#05060f,#11122b 70%,#1e1b4b);color:#eef2ff}
.wrap{max-width:1180px;margin:auto;padding:24px}header{display:flex;flex-wrap:wrap;gap:14px;justify-content:space-between}
h1{font-size:clamp(28px,5vw,50px);color:#a5b4fc;margin:6px 0}.sub{color:#c7d2fe}
.pills{display:flex;gap:8px;height:fit-content}.pills button{background:#1e1b4b;color:#c7d2fe;border:1px solid #818cf866;border-radius:999px;padding:8px 16px;cursor:pointer}
.pills button.on{background:#818cf8;color:#111;font-weight:700}
.layout{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(300px,100%),1fr));gap:18px;align-items:stretch}
.card{background:rgba(30,27,75,.55);backdrop-filter:blur(10px);border:1px solid #818cf833;border-radius:24px;padding:22px}
label{display:block;margin:11px 0 5px;color:#c7d2fe}input{width:100%;padding:11px;border-radius:12px;border:1px solid #4338ca;background:#0b0c24;color:#fff}
button.run{margin-top:16px;width:100%;padding:14px;border:0;border-radius:999px;background:linear-gradient(90deg,#6366f1,#818cf8);color:#fff;font-weight:800;cursor:pointer}
.ribbon{position:relative;min-height:460px;overflow:hidden}
.ribbon:before{content:"";position:absolute;left:50%;top:34px;bottom:20px;width:10px;transform:translateX(-50%);background:linear-gradient(#a5b4fc,#6366f1);border-radius:99px;box-shadow:0 0 24px #818cf8}
.geo{position:absolute;top:6px;left:50%;transform:translateX(-50%);border:2px solid #a5b4fc;border-radius:999px;padding:4px 14px;background:#11122b}
.earth{position:absolute;bottom:2px;left:50%;transform:translateX(-50%);color:#a5b4fc}
.climber{position:absolute;left:50%;bottom:8%;transform:translate(-50%,50%);background:#312e81;border:2px solid #e0e7ff;border-radius:14px;padding:10px 16px;transition:bottom 1s}
.big{font-size:46px;font-weight:800;color:#a5b4fc}li{margin:6px 0}.note{color:#a5b4fc}
</style></head><body><div class="wrap"><header><div><div>ARA 2079 · 127.0.0.1:20790</div><h1 data-i="title"></h1><p class="sub" data-i="sub"></p></div>
<nav class="pills" id="langs"><button data-l="en">EN</button><button data-l="pt">PT</button><button data-l="es">ES</button></nav></header>
<div class="layout"><section class="card">
<label data-i="payload"></label><input id="payloadKg" type="number" value="1000">
<label data-i="speed"></label><input id="climberSpeedKmh" type="number" value="200">
<label data-i="strength"></label><input id="materialSpecificStrength" type="number" value="60">
<label data-i="safety"></label><input id="safetyFactor" type="number" step="0.1" value="1.5">
<label data-i="material"></label><input id="material" value="carbon-nanotube (theoretical)">
<button class="run" id="run" data-i="run"></button><p class="note" data-i="note"></p></section>
<section class="card ribbon"><div class="geo">GEO · 35,786 km</div><div class="climber" id="climber">▲</div><div class="earth">● Earth</div></section>
<section class="card"><h2 data-i="result"></h2><div class="big" id="score">—</div><div data-i="score"></div><ul id="out"></ul>
<h3 data-i="limits"></h3><ul id="lim"></ul></section></div></div>
<script>
const I18N={"en": {"title": "Space Elevator Feasibility Lab", "sub": "Ride the tether ribbon: physics, materials and the honest gap.", "payload": "Payload (kg)", "speed": "Climber speed (km/h)", "strength": "Material specific strength (MJ/kg)", "safety": "Safety factor", "material": "Material", "run": "Assess feasibility", "result": "Climber report", "score": "Feasibility score (toy)", "ratio": "Strength ratio", "days": "Trip to GEO (days)", "energy": "Energy (MWh)", "limits": "Honest limits", "note": "Toy physics. No bulk material today is made at the required strength and length."}, "pt": {"title": "Laboratório de Viabilidade do Elevador Espacial", "sub": "Suba pela fita: física, materiais e a lacuna honesta.", "payload": "Carga (kg)", "speed": "Velocidade do escalador (km/h)", "strength": "Resistência específica do material (MJ/kg)", "safety": "Fator de segurança", "material": "Material", "run": "Avaliar viabilidade", "result": "Relatório do escalador", "score": "Índice de viabilidade (modelo simples)", "ratio": "Razão de resistência", "days": "Viagem até GEO (dias)", "energy": "Energia (MWh)", "limits": "Limites honestos", "note": "Física simplificada. Nenhum material atual é fabricado com a resistência e o comprimento exigidos."}, "es": {"title": "Laboratorio de Viabilidad del Ascensor Espacial", "sub": "Sube por la cinta: física, materiales y la brecha honesta.", "payload": "Carga (kg)", "speed": "Velocidad del escalador (km/h)", "strength": "Resistencia específica del material (MJ/kg)", "safety": "Factor de seguridad", "material": "Material", "run": "Evaluar viabilidad", "result": "Informe del escalador", "score": "Índice de viabilidad (modelo simple)", "ratio": "Razón de resistencia", "days": "Viaje a GEO (días)", "energy": "Energía (MWh)", "limits": "Límites honestos", "note": "Física simplificada. Ningún material actual se fabrica con la resistencia y longitud requeridas."}};let lang=localStorage.getItem("ara2079-lang")||"en";if(!I18N[lang])lang="en";
const $=id=>document.getElementById(id);
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;document.querySelectorAll("[data-i]").forEach(e=>e.textContent=I18N[lang][e.dataset.i]);
document.querySelectorAll("#langs button").forEach(b=>b.classList.toggle("on",b.dataset.l===lang))}
document.querySelectorAll("#langs button").forEach(b=>b.onclick=()=>{lang=b.dataset.l;localStorage.setItem("ara2079-lang",lang);apply()});
async function run(){const body={material:$("material").value};["payloadKg","climberSpeedKmh","materialSpecificStrength","safetyFactor"].forEach(k=>body[k]=Number($(k).value));
const r=await (await fetch("/api/assess",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify(body)})).json();
$("score").textContent=r.feasibilityScore??"—";$("climber").style.bottom=(8+Math.min(80,(r.feasibilityScore||0)*0.8))+"%";
$("out").innerHTML=[[I18N[lang].ratio,r.strengthRatio],[I18N[lang].days,r.travelDays],[I18N[lang].energy,r.energyMWh]].map(x=>"<li><b>"+x[0]+":</b> "+x[1]+"</li>").join("");
$("lim").innerHTML=(r.honestLimits||[r.error]).map(x=>"<li>"+x+"</li>").join("")}
$("run").onclick=run;apply();run();
</script></body></html>"##.to_string() }
