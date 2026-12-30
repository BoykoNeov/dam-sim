use dam_core::*;
fn main() {
    let p = Params::default(); let w = Wall3dParams::default();
    let t = thermal_cal(&p, &w);
    println!("thermal range {:.1} ratio {:.2} defaultCrown {:.1}",
        t.seasonal_range_mm, t.ratio, t.default_crown_mm);
    let d = deck_check(&p, &w);
    println!("deck nodes {} elems {} valid {}", d.nodes, d.elements, d.deck_valid);
    let h = hex20_benchmark();
    println!("hex8 {:.2} hex20 {:.2} exact {:.2} err {:.1}%",
        h.hex8_tip_mm, h.hex20_tip_mm, h.exact_tip_mm, h.hex20_error_pct);
    let a = amg(&p, &w);
    println!("amg jacobi {} deflation {} amg {} reduction {:.1}%",
        a.jacobi, a.deflation, a.amg, a.reduction_pct);
    let r = reservoir_field(&p, &w);
    println!("reservoir vmax {:.2} thermocline {:.0}m do {:.1}",
        r.max_velocity_ms, r.thermocline_m, r.do_min_mg_l);
    let v = vibration(&p, &w);
    println!("vibration wall {:.2}Hz turb {:.2} sep {:.0}% ampl {:.2}",
        v.wall_freq_hz, v.turbine_freq_hz, v.separation_pct, v.amplification);
    let c = cascade3d(&p, &w);
    println!("cascade up {:.1} down {:.1} level {:.2}",
        c.upstream_crown_mm, c.downstream_crown_mm, c.shared_level_frac);
    let s = sensor_update(&p, &w, 0.0);
    println!("sensor obs {:.1} model {:.1} residual {:.1} rock {:.2} joint {:.2}",
        s.observed_mm, s.model_mm, s.residual_mm,
        s.fitted_rock_ratio, s.fitted_joint);
    let e = expert_review(&p, &w);
    println!("expert {}/{} crown {:.1} vm {:.2} margin {:.2} piping {:.2} grade {:.1}",
        e.checks_passed, e.checks_total, e.crown_mm, e.vm_mpa,
        e.safety_margin, e.piping_fs, e.grade);
    let a11y = a11y();
    println!("a11y score {:.2}", a11y.score);
}
