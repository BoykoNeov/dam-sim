// Headless UI checks: state codec round-trip + experience hooks present.
import { readFileSync } from "node:fs";
const src = readFileSync(new URL("../web/app.js", import.meta.url), "utf8");
const html = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
let checks = 0;
const ok = (cond, msg) => { checks++; if (!cond) throw new Error("FAIL: " + msg); };

const codec = src.split("// STATE_CODEC_BEGIN")[1].split("\n").slice(1).join("\n").split("// STATE_CODEC_END")[0];
const { encodeState, decodeState } = new Function(
  codec + "; return { encodeState, decodeState };")();
const defaults = { height: 120, damType: 2, price: 75 };
const p = { height: 221, damType: 2, price: 90 };
const tiers = { hydrology: 3, structure: 2 };
const code = encodeState(p, tiers, defaults);
ok(/^[A-Za-z0-9\-_]+$/.test(code), "code is URL-safe");
const back = decodeState(code, defaults);
ok(back.p.height === 221 && back.p.damType === 2 && back.p.price === 90, "codec round-trip");
ok(back.tiers.hydrology === 3, "tiers round-trip");
const empty = decodeState(encodeState(defaults, {}, defaults), defaults);
ok(empty.p.height === 120, "defaults round-trip");
// Hostile payload: unknown keys and non-numbers are dropped.
const hostile = Buffer.from(JSON.stringify(
  { v: 1, p: { height: "x", evil: 1 }, t: {} })).toString("base64url");
const cleaned = decodeState(hostile, defaults);
ok(cleaned.p.height === 120 && !("evil" in cleaned.p), "hostile payload cleaned");

for (const id of ["tourBtn", "shareBtn", "snapBtn", "snapFile", "reportBtn",
                  "view3dBtn", "scene3d", "tourBox"]) {
  ok(html.includes(`id="${id}"`), `html has #${id}`);
  ok(src.includes(`$("${id}")`) || id === "tourBox", `js wires #${id}`);
}
ok((src.match(/^\s*\["/gm) || []).length > 10, "tour steps present");
ok(src.includes("getContext(\"webgl\""), "WebGL view present");
ok(src.includes("designReport"), "report present");
for (const id of ["fsiBtn","spillBtn","iceBtn","wqBtn","twinBtn","portfolioBtn",
  "decomBtn","carbonBtn","portRiskBtn","evacBtn","sliceRange","sonifyBtn",
  "missionFloodBtn","scoreBtn","xrBtn","noteBtn","saveDesignBtn"]) {
  ok(html.includes(`id="${id}"`), `html has #${id}`);
  ok(src.includes(`$("${id}")`), `js wires #${id}`);
}
ok(src.includes("sliceX"), "3D slice plane wired");
ok(src.includes("AudioContext"), "sonification wired");
for (const id of ["realPresetBtn","usgsBtn","climateBtn","beyondChart",
  "stlBtn","docBtn","quizBtn","apiBtn"]) {
  ok(html.includes(`id="${id}"`), `html has #${id}`);
  ok(src.includes(`$("${id}")`), `js wires #${id}`);
}
ok(src.includes("data-beyond"), "beyond labs wired");
ok(src.includes("window.DamSim"), "headless API present");
for (const id of ["failureMode","planetBody","deepChart","eapBtn","publicBtn"]) {
  ok(html.includes(`id="${id}"`), `html has #${id}`);
  ok(src.includes(`$("${id}")`), `js wires #${id}`);
}
ok(src.includes("data-deep"), "deep labs wired");
for (const id of ["sphBtn","sphCanvas","xrSceneBtn","rtcOfferBtn","gpuBtn",
  "pwaBtn","a11yBtn","capsuleBtn"]) {
  ok(html.includes(`id="${id}"`), `html has #${id}`);
  ok(src.includes(`$("${id}")`), `js wires #${id}`);
}
ok(src.includes("data-final"), "final labs wired");
ok(src.includes("RTCPeerConnection"), "WebRTC multiplayer present");
ok(src.includes("requestSession"), "WebXR scene present");
ok(html.includes('id="postChart"'), "html has #postChart");
ok(src.includes("data-post"), "post-final labs wired");
ok(html.includes('id="ultimateChart"'), "html has #ultimateChart");
ok(src.includes("data-ultimate"), "ultimate labs wired");
ok(src.includes("data-export"), "exports wired");
ok(html.includes('id="postUltChart"'), "html has #postUltChart");
ok(src.includes("data-postult"), "post-ultimate labs wired");
ok(src.includes("function plotBars"), "plotBars helper defined");
ok(src.includes("paletteInput"), "command palette wired");
ok(html.includes('id="transUltChart"'), "html has #transUltChart");
ok(src.includes("data-transult"), "trans-ultimate labs wired");
ok(src.includes("undoStack"), "undo/redo wired");
ok(html.includes('id="metaUltChart"'), "html has #metaUltChart");
ok(src.includes("data-metault"), "meta-ultimate labs wired");
ok(html.includes('id="postMetaChart"'), "html has #postMetaChart");
ok(src.includes("data-postmeta"), "post-meta labs wired");
ok(src.includes("__WASM_GZIP_BASE64"), "gzip wasm loader wired");
ok(html.includes('id="transMetaChart"'), "html has #transMetaChart");
ok(src.includes("data-transmeta"), "trans-meta labs wired");
ok(html.includes('id="ultraChart"'), "html has #ultraChart");
ok(src.includes("data-ultra"), "ultra labs wired");
ok(src.includes("function qrEncode"), "QR encoder present");
ok(html.includes('id="hyperChart"'), "html has #hyperChart");
ok(src.includes("data-hyper"), "hyper labs wired");
ok(html.includes('id="interChart"'), "html has #interChart");
ok(src.includes("data-inter"), "interaction labs wired");
ok(html.includes('id="deepChart"'), "html has #deepChart");
ok(src.includes("data-deep"), "deep-interaction labs wired");
ok(src.includes("__events"), "event scheduler wired");
ok(html.includes('id="allChart"'), "html has #allChart");
ok(src.includes("data-all"), "all-of-it labs wired");
ok(html.includes('id="beyondChart"'), "html has #beyondChart");
ok(src.includes("data-beyond"), "beyond labs wired");
ok(src.includes("__snapshots"), "time-travel snapshots wired");
ok(html.includes('id="postChart"'), "html has #postChart");
ok(src.includes("data-post"), "post-beyond labs wired");
ok(html.includes('id="integChart"'), "html has #integChart");
ok(src.includes("data-integ"), "integration labs wired");
ok(src.includes("__coupled"), "shared coupled state wired");
ok(html.includes('id="unifiedChart"'), "html has #unifiedChart");
ok(src.includes("dam_unified_step"), "unified solver wired");
ok(src.includes("__unifiedMode"), "unified mode toggle wired");
ok(src.includes("submodelToggles"), "submodel toggles wired");
ok(src.includes("__subToggles"), "submodel toggles state wired");
ok(html.includes('id="beyondChart"'), "html has #beyondChart");
ok(src.includes("dam_beyond_unified"), "beyond-unified wired");
ok(html.includes('id="postBeyondChart"'), "html has #postBeyondChart");
ok(src.includes("dam_post_beyond"), "post-beyond wired");
ok(html.includes('id="validationChart"'), "html has #validationChart");
ok(src.includes("dam_validation"), "validation wired");
ok(src.includes("dam_validation2"), "validation2 wired");
ok(src.includes("dam_post_validation"), "post-validation wired");
ok(src.includes("dam_beyond_post_validation"), "beyond-post wired");
ok(src.includes("dam_detailed_simulation"), "detailed wired");
ok(src.includes("dam_beyond_detailed"), "beyond-detailed wired");
ok(src.includes("Array(82)"), "82 submodel toggles");
ok(src.includes("1223"), "batch7 ABI input wired");
ok(src.includes("dam_rest_round"), "rest-round wired");
ok(src.includes("api.open-meteo.com"), "live data wired");
ok(src.includes("deviceQaBtn"), "device QA wired");
ok(src.includes("csvImport"), "monthly CSV wired");
ok(src.includes("aria-label"), "chart alt-text wired");
for (const id of ["passportSelect","passportBtn","dimensionBtn",
  "bayesDemoBtn","bayesCsv","assimBtn","assimApplyBtn","assimCsv",
  "sensitivityBtn","reverseStressBtn","adaptiveBtn","externalBtn",
  "fmiBtn","externalFile","replayExportBtn","replayFile",
  "portfolioBtn","assuranceBtn","assuranceExportBtn"]) {
  ok(src.includes(`id="${id}"`), `credibility UI has #${id}`);
}
ok(src.includes("dam_credibility_passport"), "passport wired");
ok(src.includes("data-passport"), "readout passport traces wired");
ok(src.includes("dam_bayesian_calibration"), "bayesian calibration wired");
ok(src.includes("dam_data_assimilation"), "data assimilation wired");
ok(src.includes("dam_differentiable_solver"), "sensitivities wired");
ok(src.includes("dam_reverse_stress"), "reverse stress wired");
ok(src.includes("dam_adaptive_cosim"), "adaptive cosim wired");
ok(src.includes("dam_external_cosim"), "external cosim wired");
ok(src.includes("dam_portfolio_twin"), "portfolio twin wired");
ok(src.includes("dam_assurance_case"), "assurance case wired");
for (const id of ["realDatasetBtn","jointCalBtn","passportEvidenceBtn",
  "autodiffBtn","gradientOptBtn","connectorBtn","entsoeBtn",
  "offlineQueueBtn","deviceQaFile","perfPoolBtn","releaseManifestBtn",
  "evidenceLang","evidenceChart"]) {
  ok(src.includes(`id="${id}"`), `evidence UI has #${id}`);
}
ok(src.includes("dam_real_dataset"), "real dataset wired");
ok(src.includes("dam_joint_calibration"), "joint calibration wired");
ok(src.includes("dam_passport_evidence"), "passport evidence wired");
ok(src.includes("dam_autodiff_unified"), "autodiff wired");
ok(src.includes("dam_gradient_optimise"), "gradient optimisation wired");
ok(src.includes("data.usbr.gov/rise/api/result"), "RISE connector wired");
ok(src.includes("waterservices.usgs.gov"), "USGS connector wired");
ok(src.includes("web-api.tp.entsoe.eu"), "ENTSO-E connector wired");
ok(src.includes("offlineQueueKey"), "offline queue wired");
ok(src.includes("deviceQaFile"), "device QA import wired");
ok(src.includes("Worker"), "worker pool wired");
for (const id of ["siteTransferBtn","stateSpaceBtn","literatureBtn",
  "legacyDiffBtn","liveTwinBtn","cascadeBtn","spatialLiveBtn",
  "decisionBtn","classroomBtn","platformBtn","transferChart"]) {
  ok(src.includes(`id="${id}"`), `transfer UI has #${id}`);
}
for (const name of ["dam_site_transfer","dam_state_space",
  "dam_literature_evidence","dam_legacy_differentiation",
  "dam_live_twin_ops","dam_colorado_cascade","dam_spatial_live",
  "dam_decision_layer","dam_classroom_score",
  "dam_platform_contract"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["wall3dCard","wall3dCanvas","wall3dSolveBtn",
  "wall3dField","wall3dDensity","wall3dExagg","wall3dSlice",
  "wall3dAnimBtn","wall3dHint","wall3dRockOn","wall3dFaultOn",
  "wall3dDynOn","wall3dPga","wall3dPlayBtn","wall3dDynChart"]) {
  ok(src.includes(id), `wall3d UI has #${id}`);
}
ok(src.includes("dam_wall3d"), "dam_wall3d wired");
for (const id of ["wallFrontierCard","wfContactBtn","wfRecordsBtn",
  "wfThmBtn","wfFsiBtn","wfConstructionBtn","wfInverseBtn",
  "wfFractureBtn","wfValleyBtn","wfUqBtn","wfTwinBtn","wfChart"]) {
  ok(src.includes(id), `wall frontier UI has #${id}`);
}
for (const name of ["dam_wall_contact","dam_wall_records",
  "dam_wall_thm","dam_wall_fsi","dam_wall_construction",
  "dam_wall_inverse","dam_wall_fracture","dam_wall_valley",
  "dam_wall_uq","dam_wall_twin"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["wallBeyondCard","wbUnifiedBtn","wbPresetsBtn",
  "wbGpuBtn","wbPlasticityBtn","wbOvertopBtn","wbErosionBtn",
  "wbCompoundBtn","wbShapeBtn","wbExportBtn","wbBenchmarkBtn",
  "wbChart"]) {
  ok(src.includes(id), `wall beyond UI has #${id}`);
}
for (const name of ["dam_wall_unified_feed","dam_wall_real_presets",
  "dam_wall_gpu","dam_wall_plasticity","dam_wall_overtop",
  "dam_wall_erosion","dam_wall_compound","dam_wall_shape_opt",
  "dam_wall_export","dam_wall_benchmark"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["wallQualityCard","wqRichardsonBtn","wqSolverBtn",
  "wqHooverBtn","wqFrictionBtn","wqDirectBtn","wqCfdBtn",
  "wqFoundationBtn","wqRehabBtn","wqClimateBtn","wqCalculixBtn",
  "wqChart"]) {
  ok(src.includes(id), `wall quality UI has #${id}`);
}
for (const name of ["dam_wall_richardson","dam_wall_solver",
  "dam_wall_hoover_seasonal","dam_wall_friction","dam_wall_direct_th",
  "dam_wall_cfd","dam_wall_foundation","dam_wall_rehab",
  "dam_wall_climate","dam_wall_calculix"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["integrationCard","intLive","intGradedBtn",
  "intPrecondBtn","intPendulumBtn","intThmBtn","intSpillwayBtn",
  "intRunnerBtn","intDashboardBtn","intStoryBtn","intPerfBtn",
  "intChart"]) {
  ok(src.includes(id), `integration UI has #${id}`);
}
for (const name of ["dam_live_wall","dam_graded_mesh","dam_precond",
  "dam_pendulum","dam_thm_pde","dam_spillway_coupled","dam_runner",
  "dam_dashboard","dam_story","dam_perf"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["calibrationCard","calThermalBtn","calDeckBtn",
  "calHex20Btn","calAmgBtn","calReservoirBtn","calVibrationBtn",
  "calCascadeBtn","calSensorBtn","calExpertBtn","calA11yBtn",
  "calChart","calCsv"]) {
  ok(src.includes(id), `calibration UI has #${id}`);
}
for (const name of ["dam_thermal_cal","dam_deck_check","dam_hex20",
  "dam_amg","dam_reservoir_field","dam_wall_vibration","dam_cascade3d",
  "dam_sensor_update","dam_expert_review","dam_a11y"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["twinCard","twinWaterBtn","twinHex20Btn",
  "twinGmgBtn","twinExternalBtn","twinCfdBtn","twinInundationBtn",
  "twinRobustBtn","twinEnkfBtn","twinReportBtn","twinPluginBtn",
  "twinChart"]) {
  ok(src.includes(id), `twin UI has #${id}`);
}
for (const name of ["dam_water_cal","dam_hex20_wall","dam_gmg",
  "dam_external_compare","dam_cfd_lite","dam_inundation",
  "dam_robust_opt","dam_twin_enkf","dam_report_data",
  "dam_plugin_v2"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["solverCard","solHex20Btn","solGmgBtn",
  "solGuardBtn","solCrossBtn","solContactBtn","solBiotBtn",
  "solFragilityBtn","solJointBtn","solSobolBtn","solReleaseBtn",
  "solChart"]) {
  ok(src.includes(id), `solver UI has #${id}`);
}
for (const name of ["dam_hex20_real","dam_gmg_real","dam_cal_guard",
  "dam_cross_check","dam_contact_al","dam_biot","dam_wall_fragility",
  "dam_joint_opt","dam_sobol_wall","dam_release_data"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["publishCard","pubGithubBtn","pubHex20Btn",
  "pubGmgBtn","pubSaltelliBtn","pubContactBtn","pubBiotBtn",
  "pubFragilityBtn","pubMpcBtn","pubValidationBtn","pubSimdBtn",
  "pubChart"]) {
  ok(src.includes(id), `publish UI has #${id}`);
}
for (const name of ["dam_github_ready","dam_hex20_multi",
  "dam_gmg_wall","dam_saltelli","dam_contact_mesh","dam_biot_wall",
  "dam_fragility30","dam_mpc_ops","dam_validation_v2",
  "dam_simd_bench"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["depthCard","depHex20Btn","depGmgBtn",
  "depSaltelliBtn","depContactBtn","depBiotBtn","depTreeBtn",
  "depMpcBtn","depValidationBtn","depThreadsBtn","depPagesBtn"]) {
  ok(src.includes(id), `depth UI has #${id}`);
}
for (const name of ["dam_hex20_wall_mesh","dam_gmg_solver",
  "dam_saltelli_real","dam_contact_geom","dam_biot_transient",
  "dam_fragility_tree","dam_mpc_price","dam_validation_v3",
  "dam_threads_bench","dam_pages_hardening"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["frontierCard","froGlenBtn","froHex20Btn",
  "froGmgBtn","froContactBtn","froBiotBtn","froHazardBtn",
  "froMpcBtn","froWorkerBtn","froBundleBtn","froA11yBtn"]) {
  ok(src.includes(id), `frontier UI has #${id}`);
}
for (const name of ["dam_glen_canyon","dam_hex20_assembly",
  "dam_gmg_proto","dam_contact_penalty","dam_biot_unified",
  "dam_hazard_integration","dam_mpc_stochastic","dam_worker_pool",
  "dam_bundle_audit","dam_a11y_i18n"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["nextCard","fro2GlenBtn", "fro2Hex20Btn", "fro2GmgBtn", "fro2ContactBtn", "fro2BiotBtn", "fro2HazardBtn", "fro2MpcBtn", "fro2WorkerBtn", "fro2BundleBtn", "fro2I18nBtn"]) {
  ok(src.includes(id), `next UI has #${id}`);
}
for (const name of ["dam_glen_monthly", "dam_hex20_viewer", "dam_gmg_pc4", "dam_contact_damage", "dam_biot_live", "dam_hazard_risk", "dam_mpc_ops_card", "dam_worker_exec", "dam_bundle_slim", "dam_i18n_full"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["v29Card","v29GithubBtn", "v29GlenBtn", "v29Hex20Btn", "v29GmgBtn", "v29ContactBtn", "v29BiotBtn", "v29HazardBtn", "v29MpcBtn", "v29LazyBtn", "v29I18nBtn"]) {
  ok(src.includes(id), `v29 UI has #${id}`);
}
for (const name of ["dam_github_push", "dam_glen_fetch", "dam_hex20_toggle", "dam_gmg_select", "dam_contact_coupled", "dam_biot_loop", "dam_hazard_dash", "dam_mpc_live_price", "dam_lazy_cards", "dam_i18n_table"]) {
  ok(src.includes(name), `${name} wired`);
}
for (const id of ["v30Card","v30ReleaseBtn", "v30GuideBtn", "v30MethodsBtn", "v30QaBtn", "v30PerfBtn", "v30ValidationBtn", "v30ArchBtn", "v30RoadmapBtn", "v30ChecklistBtn", "v30PackagingBtn"]) {
  ok(src.includes(id), `v30 UI has #${id}`);
}
for (const name of ["dam_v30_release", "dam_user_guide", "dam_methods_paper", "dam_qa_report", "dam_perf_profile", "dam_validation_summary", "dam_architecture_v30", "dam_roadmap_archive", "dam_release_checklist", "dam_packaging_audit"]) {
  ok(src.includes(name), `${name} wired`);
}
console.log(`verify-ui: ${checks} checks passed`);
