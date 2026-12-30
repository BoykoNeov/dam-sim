use dam_core::*;
fn main() {
    let p = Params::default(); let w = Wall3dParams::default();
    let wc = water_cal(&w);
    println!("waterCal range {:.1}->{:.1} amp {:.2} joint {:.2} ratio {:.2}",
        wc.range_before_mm, wc.range_after_mm, wc.fitted_water_amp,
        wc.fitted_joint, wc.ratio_after);
    let h = hex20_wall(&p, &w);
    println!("hex20wall {:.1}->{:.1} (+{:.1}%) nodesEst {}",
        h.hex8_crown_mm, h.hex20_crown_mm, h.correction_pct, h.hex20_nodes_est);
    let g = gmg(&p, &w);
    println!("gmg amg {} est {} levels {}", g.amg_iterations,
        g.gmg_iterations_est, g.levels);
    let e = external(&p, &w);
    println!("external internal {:.1} analytical {:.1} diff {:.0}% ccx {}",
        e.internal_crown_mm, e.analytical_mm, e.difference_pct, e.ccx_available);
    let c = cfd_lite(&p, &w);
    println!("cfdLite vmax {:.2} mean {:.2} massErr {:.1}%",
        c.max_velocity_ms, c.mean_velocity_ms, c.mass_error_pct);
    let i = inundation(&p, &w);
    println!("inundation breach {:.0}m Qpeak {:.0} wave {:.1}m/s area {:.1}km2 arrival10km {:.0}min",
        i.breach_width_m, i.peak_discharge_m3s, i.wave_speed_ms,
        i.inundation_km2, i.arrival_min_10km);
    let r = robust_opt(&p, &w);
    println!("robust curv {:.1} meanVM {:.2} worstVM {:.2} evals {}",
        r.best_curv, r.mean_vm_mpa, r.worst_vm_mpa, r.evaluations);
    let t = twin_enkf(&p, &w, 0.0);
    println!("enkf prior {:.1} posterior {:.1} obs {:.1} spread {:.1}->{:.1}",
        t.prior_mm, t.posterior_mm, t.observed_mm,
        t.spread_before, t.spread_after);
    let rp = report_data(&p, &w);
    println!("report crown {:.1} vm {:.2} langs {}", rp.crown_mm, rp.vm_mpa, rp.languages);
    let pl = plugin_v2(&p, &w);
    println!("plugin fields {} bounded {:.2} valid {}",
        pl.fields_exposed, pl.bounded_output, pl.valid);
}
