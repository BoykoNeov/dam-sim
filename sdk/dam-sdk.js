// Headless SDK sketch: load the WASM core and call validation.
export async function loadDamCore(wasmBytes) {
  const { instance } = await WebAssembly.instantiate(wasmBytes, {});
  const ex = instance.exports;
  const out = () => new Float64Array(ex.memory.buffer).slice(0, 512);
  return {
    validation() { ex.dam_validation(); return out().slice(120, 163); },
    postValidation() { ex.dam_post_validation(); return out().slice(120, 144); },
    call(name, inputs = {}) {
      const mem = new Float64Array(ex.memory.buffer);
      const inp = ex.dam_input_ptr() / 8;
      Object.entries(inputs).forEach(([index, value]) => {
        mem[inp + Number(index)] = value;
      });
      ex[name]();
      return out();
    },
    passport(index = 20) {
      const b = this.call("dam_credibility_passport", { 1233: index });
      const len = Math.round(b[128]);
      const bytes = Uint8Array.from(
        b.slice(300, 300 + len), v => Math.round(v));
      return JSON.parse(new TextDecoder().decode(bytes));
    },
    dimensionalSafety() {
      return this.call("dam_dimensional_safety").slice(120, 126);
    },
    assurance(cases = 250, seed = 20261230) {
      return this.call("dam_assurance_case",
        { 1249: cases, 1250: seed }).slice(120, 148);
    },
    realDataset(trainMonths = 72) {
      return this.call("dam_real_dataset",
        { 1428: trainMonths }).slice(120, 254);
    },
    jointCalibration(sensorMask = 15, priorStrength = 1) {
      return this.call("dam_joint_calibration",
        { 1429: sensorMask, 1430: priorStrength }).slice(120, 144);
    },
    autodiff(objective = 0, months = 6) {
      return this.call("dam_autodiff_unified",
        { 1432: objective, 1433: months }).slice(120, 200);
    },
    gradientOptimise(months = 12) {
      return this.call("dam_gradient_optimise",
        { 1434: months }).slice(120, 164);
    },
    siteTransfer() {
      return this.call("dam_site_transfer").slice(120, 194);
    },
    stateSpace(particles = 800) {
      return this.call("dam_state_space",
        { 1435: particles }).slice(120, 132);
    },
    liveTwinOps() {
      return this.call("dam_live_twin_ops").slice(120, 164);
    },
    decisionLayer() {
      return this.call("dam_decision_layer").slice(120, 129);
    },
  };
}
