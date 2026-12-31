#!/usr/bin/env node
// Headless verification: instantiate the real WASM core, drive the ABI the
// same way web/app.js does, and assert physical behaviour. Also checks that
// every DOM id app.js references exists in index.html, and app.js parses.
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const wasmBytes = readFileSync(join(root, "web/pkg/dam_core.wasm"));
const { instance } = await WebAssembly.instantiate(wasmBytes, {});
const ex = instance.exports;

let checks = 0;
function ok(cond, msg) { checks++; if (!cond) { console.error("FAIL:", msg); process.exit(1); } }

const DEFAULT_INPUT = [1,2,120,450,85,10,220,110,2400,30,0.75,0.6,8,90,0.93,600,7,0.3,0,4,320,0.7,260,65,4200,150,0.55,1,2600,38,12,0.88,14,0.12,0.06,40,
  2,2,2,1,1,1,1,2, // tiers
  2000,60,0.96,0.98,0,0,0,0.5,40,0,0,150,12,0]; // state

function step(input) {
  const mem = new Float64Array(ex.memory.buffer);
  const inp = ex.dam_input_ptr() / 8, outp = ex.dam_output_ptr() / 8;
  input.forEach((v, i) => mem[inp + i] = v);
  ex.dam_step();
  const mem2 = new Float64Array(ex.memory.buffer);
  const o = Array.from(mem2.slice(outp, outp + 64));
  const state = Array.from(mem2.slice(outp + 100, outp + 114));
  const next = [...input];
  state.forEach((v, i) => next[44 + i] = v);
  return { o, next };
}

// A simulated year at default settings
let input = [...DEFAULT_INPUT], last;
for (let d = 0; d < 365; d++) { const r = step(input); input = r.next; last = r.o; }
ok(last[20] > 0 && last[20] < 2000, `power sane: ${last[20]} MW`);
ok(input[48] > 100_000, `annual energy ${input[48]} MWh`);
ok(Math.abs(last[61]) < 1e-6, `mass balance error ${last[61]}`);
ok(last[32] > 1.5, `default dam sliding FS ${last[32]}`);
ok(last[17] > 0.5 && last[17] <= 0.95, `turbine eta ${last[17]}`);

// Fidelity swap mid-run: frictionless (tier 0) >= Darcy (tier 2) power
let a = [...DEFAULT_INPUT]; a[41] = 0; a[21] = 1; a[38] = 0;
let b = [...DEFAULT_INPUT]; b[41] = 0; b[21] = 1; b[38] = 2;
ok(step(a).o[20] >= step(b).o[20], "frictionless power >= Darcy power");

// Thin gravity dam must warn on sliding
let thin = [...DEFAULT_INPUT]; thin[1] = 0; thin[2] = 100; thin[4] = 25; thin[11] = 0; thin[44] = 2600;
const thinOut = step(thin).o;
ok(thinOut[32] < 1.0 && (thinOut[57] & 2), `thin dam sliding FS ${thinOut[32]}, warnings ${thinOut[57]}`);

// Flood: brim-full + huge inflow spills
let flood = [...DEFAULT_INPUT]; flood[25] = 5000; flood[36] = 0; flood[44] = 2650; flood[0] = 2;
ok(step(flood).o[9] > 0, "flood spills");

// Empty reservoir: no power, no NaN
let empty = [...DEFAULT_INPUT]; empty[44] = 0; empty[25] = 0; empty[0] = 30;
const eOut = step(empty).o;
ok(eOut[20] === 0 && eOut.every(Number.isFinite), "empty reservoir finite, zero power");

// Long step stability (1 year in one call)
let yr = [...DEFAULT_INPUT]; yr[0] = 365;
const yOut = step(yr).o;
ok(yOut.every(Number.isFinite) && yOut[63] <= 720, "year step stable, substeps capped");

// UI wiring: ids referenced in app.js exist in index.html; app.js parses
const appJs = readFileSync(join(root, "web/app.js"), "utf8");
const html = readFileSync(join(root, "web/index.html"), "utf8");
new Function(appJs.replace(/"use strict";/, "")); // parse check (not executed)
const ids = [...appJs.matchAll(/\$\("([A-Za-z]+)"\)/g)].map(m => m[1]);
for (const id of new Set(ids)) ok(html.includes(`id="${id}"`), `DOM id #${id} exists`);
ok(html.includes("app.js") && html.includes("style.css"), "html references js/css");

// Round 2 labs via ABI
function lab(exportName, extra) {
  const mem = new Float64Array(ex.memory.buffer);
  const inp = ex.dam_input_ptr() / 8, outp = ex.dam_output_ptr() / 8;
  const input = [...DEFAULT_INPUT];
  while (input.length < 2048) input.push(0);
  Object.entries(extra).forEach(([k, v]) => input[k] = v);
  input.forEach((v, i) => mem[inp + i] = v);
  ex[exportName]();
  const mem2 = new Float64Array(ex.memory.buffer);
  return Array.from(mem2.slice(outp, outp + 8192));
}
const tr = lab("dam_transient", {58:2,59:60,60:0,61:2.5,62:0,63:220,64:0,65:100});
ok(tr[122] > tr[126] + 20, `hammer peak ${tr[122]} > steady ${tr[126]}`);
ok(tr[120] > 700 && tr[120] < 1300, `wave speed ${tr[120]}`);
const trSlow = lab("dam_transient", {58:30,59:60,60:0,61:2.5,62:0,63:220,64:0,65:100});
ok(trSlow[122] < tr[122], "slow closure lower peak via ABI");
const gov = lab("dam_governor", {63:220,65:100,66:2.5,67:0.6,68:0.6,69:0.04,70:4,71:0.12,72:0.12,73:0,74:-0.2,75:60,76:200,77:300});
ok(gov[120] < 49.7 && gov[123] > 49.5 && gov[123] < 50, `governor nadir ${gov[120]} steady ${gov[123]}`);
const swe = lab("dam_swe", {78:1,79:0,80:600,81:0.035});
ok(swe[120] > 1 && swe[121] > 0 && swe[122] > 100, `dam-break depth ${swe[120]} inundated ${swe[121]} front ${swe[122]}`);
const fem = lab("dam_fem", {82:30,83:0.2,84:100,85:0.35});
ok(fem[120] > 0.5 && fem[120] < 15 && fem[123] > 0, `FEM compressive ${fem[120]} MPa disp ${fem[123]} mm`);
ok(fem[130] === 285 && fem[131] === 504, `FEM mesh ${fem[130]} nodes ${fem[131]} elems`);

// Round 3 labs via ABI
const seis = lab("dam_seismic", {82:30,84:104,86:0.25,87:1.15,88:0.05});
ok(seis[120] > 0.05 && seis[121] > 0.3 && seis[125] > 0.5, `seismic T ${seis[120]} Sa ${seis[121]} FS ${seis[125]}`);
const seisStrong = lab("dam_seismic", {82:30,84:104,86:0.6,87:1.15,88:0.05});
ok(seisStrong[125] < seis[125] && seisStrong[128] >= seis[128], "stronger quake worse FS/displacement");
const fail = lab("dam_failure", {84:110,89:0,90:0.25,91:2.5,94:30});
ok(fail[122] > 10, `piping peak outflow ${fail[122]}`);
const surv = lab("dam_surveillance", {84:104,95:2,96:0.9});
ok(surv[121] > 250 && surv[120] >= 1, `piping surveillance seepage ${surv[121]} overall ${surv[120]}`);
const survOk = lab("dam_surveillance", {84:104,95:0,96:0});
ok(survOk[120] === 0, "normal surveillance green");
const sed = lab("dam_sediment", {97:350,98:0,99:150,100:8});
ok(sed[120] > 0 && sed[120] < 1 && sed[125] < 1, `sediment TE ${sed[120]} capacity ${sed[125]}`);

// Round 4 labs via ABI
const pump = lab("dam_pumped", {65:100,77:300,101:240,102:18,103:22,104:0.6,105:0.88,106:0.9});
ok(pump[120] >= pump[121] && pump[120] > 0, `pumped optimal ${pump[120]} vs threshold ${pump[121]}`);
const mkt = lab("dam_market", {77:303,107:35,108:60,109:0.45,110:0.15});
ok(mkt[121] > mkt[120] && mkt[122] > mkt[123], `market capture ${mkt[121]} avg ${mkt[120]}`);
const casc = lab("dam_cascade", {111:1,112:3,113:18});
ok(casc[120] > 500 && casc[125] < casc[126], `cascade energy ${casc[120]} peak ${casc[125]}/${casc[126]}`);
const eco = lab("dam_ecology", {77:300,114:2,115:60});
ok(eco[122] > 0.8 && eco[124] > 0, `ecology survival ${eco[122]} pop ${eco[124]}`);
const uc = lab("dam_commitment", {77:300,116:4000,117:55});
ok(uc[120] <= uc[121] + 1 && uc[123] > 0.6, `commitment cost ${uc[120]} vs ${uc[121]}`);

// Round 5 labs via ABI
const con = lab("dam_construction", {118:3500,119:1.5,120:220,121:0.6,122:25});
ok(con[121] > 1.5 && con[123] > 5e8 && con[125] > 20, `construction ${con[121]}yr cost ${con[123]} peakT ${con[125]}`);
const cli = lab("dam_climate", {123:3,124:-0.25,125:1.25,126:50});
ok(cli[121] < cli[120] && cli[122] > 0, `climate energy ${cli[120]} -> ${cli[121]}`);
const age = lab("dam_ageing", {127:0.35,128:0.4,129:0.04,130:1,131:45,132:100});
ok(age[120] < 0.95 && age[120] > 0 && age[124] > 0.5, `ageing health ${age[120]} FS ${age[124]}`);

const stoch = lab("dam_stochastic", {133:100,134:20,135:0.35,136:0.35,137:95});
ok(stoch[120] > 400 && stoch[122] < stoch[121] && stoch[121] < stoch[120],
  `stochastic mean ${stoch[120]} p90 ${stoch[121]} p95 ${stoch[122]}`);
ok(stoch[123] >= 0 && stoch[123] <= 1 && stoch[125] >= 0 && stoch[125] <= 1,
  `reliability ${stoch[123]} resilience ${stoch[125]}`);

const opt = lab("dam_optimise", {138:24,139:8});
ok(opt[120] >= 3 && opt[121] >= opt[122] - 0.02 && opt[125] >= 192,
  `optimise front ${opt[120]} hv ${opt[122]}->${opt[121]} evals ${opt[125]}`);

const fem3d = lab("dam_fem3d", {82:30,83:0.2,85:0.35,140:0.95,141:1});
ok(fem3d[121] > 1 && fem3d[121] < fem3d[128] * 0.6 && fem3d[124] > 0.15,
  `fem3d crown ${fem3d[121]} vs straight ${fem3d[128]} share ${fem3d[124]}`);
ok(fem3d[132] < 0.02, `fem3d equilibrium ${fem3d[132]}`);

const grid = lab("dam_grid", {142:0.18,143:0.85,144:0,145:1,146:4});
ok(grid[120] === 1 && grid[122] > 0.05 && grid[122] < 0.8,
  `grid stable ${grid[120]} cct ${grid[122]}`);
const gridBad = lab("dam_grid", {142:0.7,143:0.85,144:0,145:1,146:4});
ok(gridBad[120] === 0, `grid long fault unstable ${gridBad[120]}`);

const morph = lab("dam_morph", {97:350,147:0.08,148:0,149:60});
ok(morph[120] > 10 && morph[122] > 0.5 && morph[123] > 0,
  `morph dep ${morph[120]} TE ${morph[122]} delta ${morph[123]}`);
const morphFlush = lab("dam_morph", {97:350,147:0.08,148:1,149:60});
ok(morphFlush[120] < morph[120], `flush dep ${morphFlush[120]} vs ${morph[120]}`);

const trial = lab("dam_trial_load", {150:0.95,151:12,152:18});
ok(trial[120] > 0.4 && trial[120] < 0.98 && trial[123] > 0,
  `trial share ${trial[120]} joint ${trial[123]}`);
const relay = lab("dam_relays", {153:0.6,154:1.4,155:0.12,156:0,157:60,158:1});
ok(relay[122] > relay[121] && relay[124] === 1 && relay[127] > 0,
  `relay primary ${relay[121]} backup ${relay[122]} zone ${relay[124]}`);
const series = {};
for (let i = 0; i < 360; i++) {
  series[160 + i] = Math.max(1, 100 + 40 * Math.cos((i % 12 - 3) / 12 * 2 * Math.PI));
}
const calib = lab("dam_calibrate", {159:360, ...series});
ok(Math.abs(calib[121] - 100) < 3 && calib[129] > 0.9,
  `calib mean ${calib[121]} nse ${calib[129]}`);

const nlfem = lab("dam_nonlinear_fem", {700:2.2,701:2.6,702:120,703:0.3});
ok(nlfem[120] > 0.05 && nlfem[122] > nlfem[123] * 1.5,
  `nlfem cracked ${nlfem[120]} disp ${nlfem[122]} vs linear ${nlfem[123]}`);

const mpc = lab("dam_mpc_rl", {704:30,705:150,706:0.7});
ok(mpc[121] > mpc[120] * 1.03 && mpc[122] > mpc[120] * 1.03,
  `mpc ${mpc[121]} rl ${mpc[122]} rule ${mpc[120]}`);

const qra = lab("dam_qra", {707:12000,708:18,709:2,710:0.4});
ok(qra[120] > 0 && qra[120] < 1 && qra[182] < qra[120],
  `qra EAF ${qra[120]} mitigated ${qra[182]}`);

const frontierInputs = {711:0.4,712:2500,713:0.65,714:-12,715:5,716:1,717:10,
  718:0.015,719:0.05,720:0.45,721:0.35,722:8,723:420,724:0.04,725:25,726:0.35,727:3500};
for (const name of ["dam_fsi","dam_spillway_hyd","dam_ice","dam_water_quality",
  "dam_digital_twin","dam_portfolio","dam_decommission","dam_carbon",
  "dam_portfolio_risk","dam_evacuation"]) {
  const r = lab(name, frontierInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const twin = lab("dam_digital_twin", frontierInputs);
ok(twin[121] < twin[120] && twin[122] >= 0, `twin rmse ${twin[121]}<${twin[120]} delay ${twin[122]}`);

const beyondInputs = {728:0.25,729:14,730:0.9,731:420,732:2.5,733:0.08,734:24,
  735:180,736:0.5,737:0.7,738:2,739:0.12,740:220,741:0.6,742:205,743:18,
  744:300,745:0.55,746:5,747:0.75,748:0.7,749:0.6,750:0.18,751:60,752:14,
  753:8,754:4200,755:260,756:20,757:0.88};
for (const name of ["dam_coupled_seismic","dam_joint","dam_turbidity",
  "dam_turbine_life","dam_emt","dam_snow_glacier","dam_concrete_mix","dam_uq",
  "dam_surrogate","dam_topology","dam_firo","dam_cyber","dam_hybrid",
  "dam_basin","dam_fragility","dam_bim"]) {
  const r = lab(name, beyondInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const deepInputs = {758:2,759:1,760:60,761:22,762:45,763:3,764:1.4,765:0.55,
  766:22,767:7.5,768:320,769:2.4,770:1.8,771:3,772:7,773:40,774:0.35,
  775:0.72,776:0.55,777:1.4,778:0.14,779:3000,780:30,781:0.55,782:20};
for (const name of ["dam_failure_replay","dam_impulse_wave","dam_glof",
  "dam_seiche","dam_compound","dam_tidal","dam_pumped_variants",
  "dam_planetary","dam_valleys","dam_nash","dam_treaty","dam_robust",
  "dam_evt","dam_annealing","dam_agent","dam_culture"]) {
  const r = lab(name, deepInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const finalInputs = {783:16,784:1.4,785:0.4,786:0.38,787:0.015,788:800,
  789:24,790:320,791:72,792:7,793:180,794:0.8,795:2.2,796:0.05,797:18,
  798:0.97,799:250,800:55,801:900,802:1.6};
for (const name of ["dam_sph","dam_pinn","dam_tomography","dam_generative",
  "dam_cavern","dam_tunnel_grout","dam_bypass_fish","dam_smart_concrete",
  "dam_parametric","dam_credits","dam_attribution"]) {
  const r = lab(name, finalInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const postInputs = {803:1.8,804:4.5,805:140,806:3.2,807:85,808:0.6,809:165,
  810:120,811:0.8,812:18,813:0.55,814:14,815:2.4,816:28,817:0.8,818:0.5,
  819:0.35,820:0.6,821:64,822:0.18,823:0.7,824:0.65,825:0.025,826:0.32,
  827:0.28,828:12};
for (const name of ["dam_crest","dam_exotic","dam_urban_estuary",
  "dam_geothermal_dc","dam_living","dam_karst","dam_permafrost_lahar",
  "dam_meteorite","dam_archaeology","dam_stewardship","dam_governance",
  "dam_staged","dam_env_reop"]) {
  const r = lab(name, postInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const beyond2Inputs = {829:0.34,830:0.12,831:0.06,832:0.55,833:1,834:420,
  835:28,836:0.7,837:0.65,838:0.6,839:0.7,840:2400,841:0.85,842:1.4,
  843:0.7,844:1,845:24,846:4.5,847:0.22,848:0.75,849:24,850:0.05};
for (const name of ["dam_nexus","dam_augmentation","dam_natural_capital",
  "dam_recreation_nav","dam_bridge_blue","dam_disease","dam_eco_contaminants",
  "dam_catchment_shocks","dam_ice_debris","dam_resettlement","dam_inspection",
  "dam_monitoring","dam_storage_lcos",
  "dam_synthetic_inertia","dam_water_market","dam_circular",
  "dam_product_depth"]) {
  const r = lab(name, beyond2Inputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const ultimateInputs = {851:2,852:38,853:620,854:1.6,855:0.8,856:1.2,
  857:24,858:0.7,859:85,860:0.35,861:1.5,862:85,863:0.065,864:1,865:140,
  866:0.78,867:600,868:5000,869:0.6};
for (const name of ["dam_embankment","dam_section_types","dam_pmf","dam_ris",
  "dam_wind_tdg","dam_spillway_design","dam_gate_intake","dam_rehab",
  "dam_finance","dam_asset_mgmt","dam_interbasin",
  "dam_satellite","dam_fractal_enkf",
  "dam_deep_time","dam_strategic"]) {
  const r = lab(name, ultimateInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const postUltInputs = {870:0.85,871:4.5,872:1.2,873:1,874:4,875:1.2,
  876:900,877:6,878:140,879:0.18,880:85000,881:1,882:1,883:0.9,884:10,
  885:0.7,886:7,887:6,888:40,889:1,890:40.4,891:-3.7,892:1,893:1};
for (const name of ["dam_tailings","dam_levee_barrier","dam_burrow",
  "dam_public_safety","dam_hardening","dam_drain_chemistry",
  "dam_watershed_d8","dam_viewshed","dam_generic_wrapper",
  "dam_value_info","dam_stpa","dam_lca","dam_carbon_matching",
  "dam_licensing","dam_advanced_physics",
  "dam_materials_tbm","dam_crop_water","dam_telemetry","dam_nearest",
  "dam_curriculum","dam_architecture"]) {
  const r = lab(name, postUltInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
// ABI fuzz: random hostile inputs must never produce NaN/Infinity outputs
let fuzzSeed = 123456789;
const fuzzRnd = () => (fuzzSeed = (fuzzSeed * 1664525 + 1013904223) >>> 0) / 4294967296;
for (const name of ["dam_tailings","dam_watershed_d8","dam_generic_wrapper",
  "dam_value_info","dam_nearest"]) {
  for (let trial = 0; trial < 12; trial++) {
    const inputs = {};
    for (let idx = 870; idx <= 893; idx++)
      inputs[idx] = (fuzzRnd() - 0.3) * 400;
    const r = lab(name, inputs);
    ok(Number.isFinite(r[120]) && Number.isFinite(r[121]),
      `fuzz ${name} trial ${trial} finite`);
  }
}
const transUltInputs = {894:120,895:20,896:0.025,897:2,898:24,899:400,
  900:260,901:1.5,902:2.2,903:1.4,904:600,905:1.6,906:1,907:0.2,908:8,
  909:0.8,910:0.18,911:80,912:900,913:0.4};
for (const name of ["dam_sddp","dam_ema","dam_dapp","dam_coupled_chain",
  "dam_agent_evac","dam_agent_market","dam_discrete_event","dam_bayes_net",
  "dam_markov_weibull","dam_enso","dam_vibration","dam_dga","dam_crack_cv",
  "dam_ndwi","dam_lidar","dam_robot","dam_energy_ext",  "dam_regulator","dam_campaigns"]) {
  const r = lab(name, transUltInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const metaUltInputs = {914:260,915:180,916:0.25,917:18,918:0.15,919:60,
  920:1,921:1.2,922:300,923:0.95,924:0.7,925:80,926:0.6,927:38,928:5,
  929:120,930:40,931:0.45,932:0.4,933:0.6,934:0.65,935:0.4,936:0.7};
for (const name of ["dam_load_flow","dam_dc_opf","dam_groundwater",
  "dam_streeter_phelps","dam_form","dam_piping_chloride","dam_cpm",
  "dam_lmoments","dam_earthing",
  "dam_transformer_thermal","dam_cathodic","dam_acoustics_emf",
  "dam_first_filling","dam_concrete_quality",
  "dam_construction_safety","dam_fitness","dam_wfd",
  "dam_species_conn","dam_distributional","dam_risk_perception",
  "dam_particle_filter","dam_cyber_ai"]) {
  const r = lab(name, metaUltInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const postMetaInputs = {937:1.2,938:35,939:0.85,940:0.7,941:80,942:9,
  943:0.4,944:8,945:1.1,946:3.2,947:0.12,948:1.2,949:2.5,950:60,951:0.3,
  952:40,953:0.6,954:0.7};
for (const name of ["dam_diagnostics","dam_furan","dam_modal","dam_gpr",
  "dam_gauging_uh","dam_pump_valve","dam_voltage_stability","dam_auction",
  "dam_dea","dam_gic","dam_balancing","dam_intake_blockage",
  "dam_thermokarst_fog","dam_ice_stupa","dam_bathing","dam_salinisation",
  "dam_prestige_protest","dam_hydrophone"]) {
  const r = lab(name, postMetaInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const transMetaInputs = {955:2000,956:0.2,957:0.1,958:1.4,959:0.7,960:0.5,
  961:0.8,962:2400,963:0.7,964:6.5,965:1.2,966:60,967:7,968:0.7,969:30,
  970:4000,971:40000,972:250000};
for (const name of ["dam_property","dam_convergence","dam_interval_fuzzy",
  "dam_symbolic","dam_lqr","dam_ekf","dam_wavelet",
  "dam_fuzzy_gate","dam_types2_lab","dam_sulfate","dam_internal_erosion",
  "dam_psha","dam_tsunami_dust","dam_fire_hydrogen","dam_fatigue",
  "dam_safeguards","dam_concession","dam_boomtown",
  "dam_gravity_wind","dam_wastewater","dam_crossing"]) {
  const r = lab(name, transMetaInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const ultraInputs = {973:0.7,974:3,975:30,976:1.8,977:90,978:18,979:65,
  980:5,981:45,982:6,983:420,984:4000,985:1.2,986:120,987:2.5,988:12,
  989:0.3,990:0.8,991:400000};
for (const name of ["dam_excitation","dam_hydrogen_cooling","dam_xlpe",
  "dam_gis_pd","dam_battery_runaway","dam_floating_solar","dam_cpt",
  "dam_inclinometer","dam_cores","dam_steel_ut","dam_bedload",
  "dam_micropollutants","dam_quantile_map","dam_baseflow",
  "dam_bank_storage","dam_drought_contingency","dam_debate",
  "dam_blue_space","dam_crest_sport","dam_europa"]) {
  const r = lab(name, ultraInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const hyperInputs = {992:900,993:0.7,994:7,995:0.5,996:800,997:1.5,998:0.08,1000:1800,1001:0.5,1004:4000,1005:0.02,1006:600,1007:22,1008:800,1009:1,1011:800,1013:0.4,1014:1.2,1015:320,1016:0.75};
for (const name of ["dam_cofferdam_closure", "dam_problem_soils", "dam_fault_rupture", "dam_meander_floodplain", "dam_rockfall_smoke", "dam_gum_uncertainty", "dam_cosmic_ray_seu", "dam_bim5d_cobie", "dam_adaptive_timestep", "dam_smr_fusion_cooling", "dam_otec_wave_current", "dam_efuels_methanol", "dam_bacterial_graphene", "dam_reinsurance_ils", "dam_virtual_water", "dam_climate_migration", ]) {
  const r = lab(name, hyperInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const interInputs = {1024:0.7,1025:7.2,1026:10,1027:0.035,1028:1.2,1029:1.6,1030:2.5,1031:7.4,1032:18,1033:24,1034:1.2,1035:8,1036:0.7,1037:90,1038:0.7,1039:6,1040:80,1041:100};
for (const name of ["dam_coupling_bus", "dam_persistent", "dam_cosim", "dam_interaction_matrix", "dam_thmc", "dam_chain_slope", "dam_chain_sediment", "dam_chain_climate", "dam_chain_seismic", "dam_chain_ice", "dam_feedback_loops", "dam_hysteresis", "dam_tipping", "dam_delay", "dam_regime_map", "dam_infra_cascade", "dam_financial_cascade", "dam_eco_cascade", "dam_compound_state", "dam_sobol_interactions", "dam_system_dynamics", "dam_institutional_agents", "dam_multiscale"]) {
  const r = lab(name, interInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const deep2Inputs = {1042:0.85,1043:2.2,1044:0.4,1045:0.8,1046:0.8,1047:0.8,1048:3.9,1049:0.85,1050:0.85,1051:0.35,1052:45,1053:0.7,1054:0.65,1055:5000,1056:0.7,1057:0.88,1058:90,1059:0.8,1060:0.9,1061:0.5,1062:0.7};
for (const name of ["dam_counterfactual", "dam_npz", "dam_food_web", "dam_schisto", "dam_sed_veg", "dam_res_atmosphere", "dam_river_aquifer", "dam_bifurcation", "dam_transfer_entropy", "dam_sindy", "dam_soc", "dam_river_network", "dam_levee_effect", "dam_rebound", "dam_panarchy", "dam_behavioural", "dam_evo_coop", "dam_mean_field", "dam_principal_agent", "dam_control_barrier", "dam_reachability", "dam_conformal", "dam_dro", "dam_adversarial", "dam_muon", "dam_das"]) {
  const r = lab(name, deep2Inputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const allInputs = {1063:3000,1064:2,1065:800,1066:4,1067:240,1068:0.02,1069:200,1070:500000,1071:40,1072:500000};
for (const name of ["dam_rainflow", "dam_exergy", "dam_leontief", "dam_hedonic", "dam_wright", "dam_bullwhip", "dam_queue", "dam_diffusion", "dam_material_flow", "dam_gravity_model", "dam_citizens", "dam_federated", "dam_active_learning", "dam_pod", ]) {
  const r = lab(name, allInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const beyondAllInputs = {1073:60,1074:0.6,1075:0.35,1076:5,1077:34,1078:18,1079:0.9,1080:55,1081:0.1,1082:0.5,1083:0.08,1084:95,1085:0.65,1086:120000,1087:900,1088:2,1089:0.7,1090:12,1091:0.02,1092:0.95,1093:0.8,1094:1.4,1095:0.35};
for (const name of ["dam_richards", "dam_dual_porosity", "dam_selective_withdrawal", "dam_plunging", "dam_londe", "dam_rcc_joint", "dam_cfrd", "dam_draft_tube", "dam_cavitation_erosion", "dam_thrust_bearing", "dam_power_quality", "dam_ordc", "dam_cfd", "dam_negative_prices", "dam_vpp", "dam_lifeline", "dam_water_law", "dam_decision_rules", "dam_bandit", "dam_optimal_stopping", "dam_chance_constrained", "dam_mann_kendall", "dam_peridynamics", "dam_cellular_automata", ]) {
  const r = lab(name, beyondAllInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const postBeyondInputs = {1096:120,1097:180,1098:3,1099:0.28,1100:12,1101:18,1102:55,1103:0.6,1104:900,1105:4,1106:40,1107:0.7,1108:2000000,1109:6,1110:4096,1111:25,1112:0.8};
for (const name of ["dam_saint_venant", "dam_glacier_flow", "dam_snow_drought", "dam_cyclic_liq", "dam_bank_erosion", "dam_paris_crack", "dam_vibration_zone", "dam_governor_deadband", "dam_statcom", "dam_hvdc", "dam_synchronising", "dam_water_value", "dam_energy_reserve", "dam_gravel", "dam_removal_recovery", "dam_non_use", "dam_ostrom", "dam_poly_chaos", "dam_qmc", "dam_cross_entropy", "dam_smith_predictor", "dam_natech", "dam_eddy_covariance", ]) {
  const r = lab(name, postBeyondInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const integInputs = {1113:2,1114:0.45,1115:1,1116:0.5,1117:0.7,1118:5000,1119:0.4,1120:0.02,1121:1,1122:0.8,1123:2.5};
for (const name of ["dam_coupled_mega", "dam_jacobian", "dam_impulse", "dam_propagation", "dam_loop_activation", "dam_mc_chain", "dam_mini_iam", "dam_closed_loop_abm", "dam_mpc_eco", "dam_tipping_cascade", "dam_phase_portrait"]) {
  const r = lab(name, integInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
for (const name of ["dam_trap_haul", "dam_pit_counts", "dam_radar_rain", "dam_large_wood", "dam_lc3", "dam_neutrons", "dam_ancient_dams", "dam_people_near_dams", "dam_drone_survey", "dam_satellite_views", "dam_quantum_gravity", "dam_bat_boxes", "dam_printed_strength", "dam_safety_steps", "dam_echo_state", "dam_neural_ai", "dam_dmd", "dam_gp_shap", "dam_causal_learning", "dam_mediation", "dam_bayes_opt", "dam_cmaes_diffev", "dam_rl_release", "dam_viability", "dam_temporal_logic", "dam_causal_loop", "dam_parts_list"]) {
  const r = lab(name, {});
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]), `${name} finite ${r[120]} ${r[121]}`);
}
const unifiedInputs = {1124:0.72,1125:0.55,1126:0.08,1127:0.30,
  1128:0.68,1129:0.50,1130:0.62,1131:0.58,1132:0.94,1133:0.52,
  1134:0.64,1135:0.30,1136:1,1137:1,1138:1,1139:1,1140:1,
  1141:10,1142:0.45,1143:8.2,1144:0.25,1145:0.72,1146:0,1147:0,1148:0.05,1149:4,1150:0.15,1151:18,1152:0.55,1153:0.12,1154:0.2,1155:4095};
for (const name of ["dam_unified_step","dam_unified_run"]) {
  const r = lab(name, unifiedInputs);
  ok(Number.isFinite(r[120]) && Number.isFinite(r[121]),
    `${name} finite ${r[120]} ${r[121]}`);
}
{
  const r = lab("dam_beyond_unified", {1217:1,1218:0.4,1219:5});
  ok(Number.isFinite(r[120]) && Number.isFinite(r[138]),
    `dam_beyond_unified finite ${r[120]} ${r[138]}`);
}
{
  const r = lab("dam_post_beyond", {1220:0.15,1221:5,1222:0.4});
  ok(Number.isFinite(r[120]) && Number.isFinite(r[127]),
    `dam_post_beyond finite ${r[120]} ${r[127]}`);
}
{
  const r = lab("dam_validation", {});
  ok(r[162] > 0 && r[162] < 0.08,
    `dam_validation MAPE ${r[162]}`);
}
{
  const r = lab("dam_validation2", {});
  ok(r[128] > 0.3 && r[128] < 0.45,
    `dam_validation2 model ratio ${r[128]}`);
}
{
  const r = lab("dam_post_validation", {});
  ok(r[140] < 0.08 && r[143] === 1, `post-validation MAPE ${r[140]}`);
}
{
  const r = lab("dam_beyond_post_validation", {});
  ok(r[120] > 0 && r[120] < 0.08, `beyond-post ${r[120]}`);
}
{
  const r = lab("dam_seasonal_validation", {});
  // Between an even flow (0.50) and the snowmelt-fed Columbia (0.75).
  ok(r[122] > 0.5 && r[122] < r[121], `seasonal share ${r[122]}`);
}
{
  const r = lab("dam_detailed_simulation", {});
  ok(r[136] > 0.9 && r[120] > r[125], `detailed ${r[136]}`);
}
{
  const r = lab("dam_beyond_detailed", {});
  ok(r[120] > 0 && r[121] > 5, `beyond-detailed ${r[120]} ${r[121]}`);
}
{
  // True promotion: unified step returns 82 submodel states;
  // batch-7 mask off freezes them, on evolves them.
  const base = {};
  const on = lab("dam_unified_step", { ...base,
    1155: 2**53 - 1, 1216: 2**29 - 1 });
  const off = lab("dam_unified_step", { ...base,
    1155: 2**53 - 1, 1216: 2**19 - 1 });
  ok(on[160 + 76] !== 20 || on[160 + 72] !== 0.55,
    `batch7 evolves when on: ${on[160+72]} ${on[160+76]}`);
  ok(off[160 + 72] === 0.55 && off[160 + 81] === 0.2,
    `batch7 frozen when off: ${off[160+72]} ${off[160+81]}`);
}
{
  const r = lab("dam_rest_round", {});
  ok(r[120] === 4 && r[122] >= r[120], `rest DO ${r[122]}`);
  ok(r[125] >= r[123] && r[125] <= r[124], `rest price variation ${r[125]}`);
  ok(r[127] > 0 && r[127] < r[126], `rest stress ${r[127]} limit ${r[126]}`);
  ok(r[129] > r[128] && r[129] < 1.33 * r[128], `Monticello ${r[129]} vs ${r[128]}`);
}
{
  const r = lab("dam_wall_check", {});
  ok(r[120] === 31 && r[121] < 0.3 && r[122] > 2 * r[121],
    `real dams: stress off ${r[121]} MPa, on narrow rock ${r[122]}`);
  for (const o of [130, 140, 150]) for (let k = 0; k < r[o]; k++)
    ok(Math.abs(r[o + 1 + k] / r[o + 5 + k] - 1) < 0.15,
      `real dams: ${r[o + 1 + k]} Hz against ${r[o + 5 + k]}`);
}
{
  const r = lab("dam_credibility_passport", {1233:20});
  const json = new TextDecoder().decode(Uint8Array.from(
    r.slice(300, 300 + Math.round(r[128])), v => Math.round(v)));
  ok(r[120] === 158 && r[126] === 3 && json.includes("Power output"),
    `passport ${r[120]} grade ${r[126]}`);
}
{
  const r = lab("dam_dimensional_safety", {});
  ok(r[121] === 0 && Math.abs(r[122] - 88.29) < 1e-9,
    `dimensional safety ${r[122]}`);
}
{
  const r = lab("dam_bayesian_calibration", {1234:0,1235:0.04,1236:1});
  ok(r[120] === 60 && r[121] > 0.85 && r[121] < 1.1 && r[164] > r[140],
    `bayesian calibration eta ${r[121]} predictive ${r[140]}`);
}
{
  const r = lab("dam_data_assimilation", {
    1237:0.92,1238:2,1239:12,1253:0.86,1254:1.12,1255:1.15,
    1256:7.4,1257:0.14,1258:0.90,1259:63});
  ok(r[120] === 6 && r[123] < r[122],
    `assimilation accepted ${r[120]} spread ${r[122]}->${r[123]}`);
}
{
  const r = lab("dam_differentiable_solver", {1240:0,1241:2});
  ok(r[123] === 185 && Number.isFinite(r[120]) &&
     r.slice(180,190).every(v => v >= 0 && v < 82),
    `differentiable evaluations ${r[123]}`);
}
{
  const r = lab("dam_reverse_stress", {1242:1});
  ok(r[120] > 0.1 && r[150] > r[161],
    `reverse stress severity ${r[120]} boundary ${r[150]}->${r[161]}`);
}
{
  const low = lab("dam_adaptive_cosim", {1243:8,1244:1.4});
  const high = lab("dam_adaptive_cosim", {1243:48,1244:1.4});
  ok(low[126] <= 8.01 && high[126] > low[126],
    `adaptive compute ${low[126]} -> ${high[126]}`);
}
{
  const r = lab("dam_external_cosim", {1245:1,1250:42,1251:1,1252:1.1});
  const fmi = new TextDecoder().decode(Uint8Array.from(
    r.slice(300, 300 + Math.round(r[131])), v => Math.round(v)));
  ok(r[121] > 0 && r[130] > 0 && fmi.includes('fmiVersion="3.0"'),
    `external cosim energy ${r[121]} hash ${r[130]}`);
}
{
  const r = lab("dam_portfolio_twin", {1246:300,1247:45,1248:0.7});
  ok(r[125] <= 300.01 && r[126] <= 45.01 && r[120] > r[122],
    `portfolio budget ${r[125]} crew ${r[126]}`);
}
{
  const r = lab("dam_assurance_case", {1249:40,1250:20261230});
  ok(r[124] === 0 && r[126] === 0 && r[128] === r[127],
    `assurance violations ${r[124]} mutants ${r[128]}/${r[127]}`);
}
{
  const r = lab("dam_real_dataset", {1428:72});
  ok(r[120] === 120 && r[122] === 48 && r[127] < 25,
    `real dataset months ${r[120]} holdout MAPE ${r[127]}`);
}
{
  const r = lab("dam_joint_calibration", {1429:15,1430:1});
  ok(r[120] === 120 && r[131] > r[132],
    `joint identifiability ${r[131]} vs generation-only ${r[132]}`);
}
{
  const r = lab("dam_passport_evidence", {1431:64});
  const json = new TextDecoder().decode(Uint8Array.from(
    r.slice(300, 300 + Math.round(r[131])), v => Math.round(v)));
  ok(r[124] === r[125] && json.includes("requiredForUpgrade"),
    `passport evidence checks ${r[124]}/${r[125]}`);
}
{
  const r = lab("dam_autodiff_unified", {1240:0,1432:0,1433:3});
  ok(r[123] === 104 && r[124] < 1e-4,
    `autodiff variables ${r[123]} fd error ${r[124]}`);
}
{
  const r = lab("dam_gradient_optimise", {1434:6});
  ok(r[121] >= r[120] - 1e-9,
    `gradient optimisation ${r[120]} -> ${r[121]}`);
}
{
  const r = lab("dam_site_transfer", {});
  ok(r[121] === 120 && r[123] < 40 && r[124] < 25,
    `transfer MAPE ${r[123]} fitted ${r[124]}`);
}
{
  const r = lab("dam_state_space", {1435:800});
  ok(r[121] === 120 && r[122] > 0.85 && r[122] < 0.99,
    `state-space eta ${r[122]}`);
}
{
  const r = lab("dam_literature_evidence", {});
  ok(r[121] > 0.5 && r[122] > 0.7 && r[123] > 0.5,
    `literature scores ${r[121]} ${r[122]} ${r[123]}`);
  const evaporation = values => {
    const o = lab("dam_eddy_covariance", values);
    return o[120];
  };
  const usual = evaporation({ 1477: 0.7, 1478: 2.5, 1479: 0.5, 1480: 45 });
  ok(Math.abs(evaporation({ 1477: 0, 1478: 0, 1479: 0, 1480: 0 }) - usual) < 1e-12,
    "empty climate slots mean the default climate");
  ok(evaporation({ 1477: 0.35, 1478: 0, 1479: 0, 1480: 0 }) > 1.2 * usual,
    "dry air evaporates more");
}
{
  const r = lab("dam_legacy_differentiation", {});
  ok(r[120] === 8 && r[121] >= 0 && r[121] <= 1,
    `legacy-diff sign agreement ${r[121]}`);
}
{
  const r = lab("dam_live_twin_ops", {});
  ok(r[120] === 119 && r[121] < r[122],
    `live twin RMSE ${r[121]} vs persistence ${r[122]}`);
}
{
  const r = lab("dam_colorado_cascade", {});
  ok(r[121] > 5 && r[121] < 20, `cascade ${r[121]} TWh/yr`);
}
{
  const r = lab("dam_spatial_live", {1436:12,1437:24});
  ok(r[120] === 12 && r[122] > 0 && r[122] < 1.3,
    `spatial live level ${r[122]}`);
}
{
  const r = lab("dam_decision_layer", {});
  ok(r[121] >= r[122] && r[127] > 0,
    `decision expected ${r[121]} worst ${r[122]}`);
}
{
  const r = lab("dam_classroom_score",
    {1438:120,1439:320,1440:0.82,1441:18});
  ok(r[120] > 0.4 && r[120] <= 1, `classroom score ${r[120]}`);
}
{
  const r = lab("dam_platform_contract", {1442:1,1443:35});
  ok(r[120] === 1 && r[124] === 5,
    `platform valid ${r[120]} merged ${r[124]}`);
}
{
  const r = lab("dam_wall3d", {1444:1,1445:0.95,1447:8,1450:0.25,
    1451:0.55,1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30});
  ok(r[123] === 884 && r[124] === 576,
    `wall3d mesh nodes ${r[123]} elems ${r[124]}`);
  ok(r[126] > 15 && r[126] < 200, `wall3d crown ${r[126]}mm`);
  ok(r[127] > 1 && r[127] < 25, `wall3d vm ${r[127]}MPa`);
  ok(r[132] > 0.03 && r[132] < 0.9, `wall3d arch share ${r[132]}`);
  ok(r[137] > 0.5 && r[137] < 12, `wall3d freq ${r[137]}Hz`);
  const d = lab("dam_wall3d", {1444:1,1445:0.95,1447:8,1450:0.25,
    1451:0.55,1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30,
    1458:1,1459:1,1460:55,1461:0.15,1462:0.12,1463:1,1464:0.25,
    1465:20,1466:0.05});
  ok(d[145] > d[123] && d[146] > 100,
    `wall3d rock total ${d[145]} elems ${d[146]}`);
  ok(d[147] > 0 && d[148] > 0, `wall3d fault ${d[147]} slip ${d[148]}`);
  ok(d[154] > 0.8 && d[154] < 8, `wall3d modal f1 ${d[154]}Hz`);
  ok(d[160] > 100, `wall3d dyn series ${d[160]}`);
}
{
  const base = {1444:1,1445:0.95,1447:8,1450:0.25,1451:0.55,
    1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30,1458:1,
    1459:1,1460:55,1461:0.15,1462:0.12,1464:0.25,1465:20,
    1466:0.05,1467:30,1470:8};
  const c = lab("dam_wall_contact", base);
  ok(c[120] >= 1 && Number.isFinite(c[123]),
    `wall contact it ${c[120]} crown ${c[123]}`);
  const f = lab("dam_wall_fsi", base);
  ok(f[120] > 1 && f[123] > 0, `wall fsi ${f[120]} -> ${f[123]}`);
  const fr = lab("dam_wall_fracture", base);
  ok(fr[123] > 0, `wall fracture margin ${fr[123]}`);
  const tw = lab("dam_wall_twin", base);
  ok(tw[120] === 8 && tw[121] > 0, `wall twin coverage ${tw[121]}`);
}
{
  const base = {1444:1,1445:0.95,1447:8,1450:0.25,1451:0.55,
    1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30,1458:1,
    1459:1,1460:55,1461:0.15,1462:0.12,1464:0.25,1465:20,
    1466:0.05,1471:3};
  const u = lab("dam_wall_unified_feed", base);
  ok(u[126] > 0 && Number.isFinite(u[123]),
    `wall unified health ${u[126]}`);
  const r = lab("dam_wall_real_presets", base);
  ok(r[120] > 5 && r[120] < 300 && r[123] > 5 && r[123] < 400,
    `real presets hoover ${r[120]} coulee ${r[123]}`);
  const b = lab("dam_wall_benchmark", base);
  ok(b[123] < 25 && b[128] >= 1, `benchmark conv ${b[123]}%`);
}
{
  const base = {1444:1,1445:0.95,1447:8,1450:0.25,1451:0.55,
    1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30,1458:1,
    1459:1,1460:55,1461:0.15,1462:0.12,1464:0.25,1465:20,
    1466:0.05,1472:0.6};
  const r = lab("dam_wall_richardson", base);
  ok(r[123] > 0 && r[125] < 15, `richardson extrap ${r[123]} err ${r[125]}`);
  const fo = lab("dam_wall_foundation", base);
  ok(fo[125] > fo[124], `foundation fs ${fo[124]} -> ${fo[125]}`);
  const cc = lab("dam_wall_calculix", base);
  ok(cc[120] > 500 && cc[121] > 500 && cc[122] < 1000 && cc[123] > 0, `calculix ${cc[120]}/${cc[121]}`);
}
{
  const base = {1444:1,1445:0.95,1447:8,1450:0.25,1451:0.55,
    1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30,1458:1,
    1459:1,1460:55,1461:0.15,1462:0.12,1473:5,1474:31};
  const pc = lab("dam_precond", base);
  ok(pc[122] < pc[120], `deflation ${pc[122]} < jacobi ${pc[120]}`);
  const st = lab("dam_story", base);
  ok(st[120] > 50, `story score ${st[120]}`);
  const d = lab("dam_dashboard", base);
  ok(d[125] > 0 && d[125] <= 1, `dashboard ${d[125]}`);
}
{
  const base = {1444:1,1445:0.95,1447:8,1450:0.25,1451:0.55,
    1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30,1458:1,
    1459:1,1460:55,1461:0.15,1462:0.12,1475:0};
  const a = lab("dam_amg", base);
  ok(a[122] < a[120], `amg ${a[122]} < jacobi ${a[120]}`);
  const e = lab("dam_expert_review", base);
  ok(e[121] === 8 && e[120] >= 4, `expert ${e[120]}/${e[121]}`);
  const h = lab("dam_hex20", base);
  ok(h[123] < 5, `hex20 error ${h[123]}%`);
}
{
  const base = {1444:1,1445:0.95,1447:8,1450:0.25,1451:0.55,
    1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30,1458:1,
    1459:1,1460:55,1461:0.15,1462:0.12,1476:0};
  const t = lab("dam_twin_enkf", base);
  ok(t[124] < t[123], `enkf spread ${t[123]} -> ${t[124]}`);
  const i = lab("dam_inundation", base);
  ok(i[121] > 1000 && i[124] > 3, `inundation Q ${i[121]}`);
}
{
  const base = {1444:1,1445:0.95,1447:8,1450:0.25,1451:0.55,
    1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30,1458:1,
    1459:1,1460:55,1461:0.15,1462:0.12,1464:0.25,1465:20,
    1466:0.05};
  const h = lab("dam_hex20_real", base);
  ok(h[120] > 80 && h[120] < h[121], `hex20 tip ${h[120]}`);
  const g = lab("dam_gmg_real", base);
  ok(g[121] <= 12 && g[123] < 0.01,
    `gmg cycles ${g[121]} err ${g[123]}`);
  const s = lab("dam_sobol_wall", base);
  ok(Math.abs(s[120]+s[121]+s[122]+s[123]-1) < 0.01,
    "sobol shares sum to 1");
}
{
  const base = {1444:1,1445:0.95,1447:8,1450:0.25,1451:0.55,
    1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30,1458:1,
    1459:1,1460:55,1461:0.15,1462:0.12};
  const s = lab("dam_saltelli", base);
  ok(s[120] > s[123], `saltelli water ${s[120]} > thermal ${s[123]}`);
  const v = lab("dam_validation_v2", base);
  ok(v[120] < 10 && v[125] === 158, `validation mape ${v[120]}`);
}
{
  const base = {1444:1,1445:0.95,1447:8,1450:0.25,1451:0.55,
    1452:1,1453:1,1454:2.2,1455:0.6,1456:0.35,1457:30,1458:1,
    1459:1,1460:55,1461:0.15,1462:0.12};
  const s = lab("dam_saltelli_real", base);
  ok(s[120] > s[121], `saltelli real water ${s[120]}`);
}
{
  const g = lab("dam_glen_canyon", {});
  ok(Math.abs(g[123]) < 25, `glen error ${g[123]}`);
}
{
  // A button that names an export the core lacks fails only when pressed.
  const named = new Set([...appJs.matchAll(/["'`](dam_[a-z0-9_]+)["'`]/g)].map(m => m[1]));
  const missing = [...named].filter(n => typeof instance.exports[n] !== "function");
  ok(missing.length === 0, `page calls missing exports: ${missing}`);
}
console.log(`verify-wasm: ${checks} checks passed`);
