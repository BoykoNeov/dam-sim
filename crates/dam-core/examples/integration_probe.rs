use dam_core::*;
fn main() {
    let p = Params::default(); let w = Wall3dParams::default();
    let l = live_wall(&p, &w);
    println!("live crown {:.1} dmg {:.3} healthDelta {:.4} ms {:.0}",
        l.crown_mm, l.damage, l.health_delta, l.solve_ms_estimate);
    let g = graded_mesh(&p, &w);
    println!("graded crown {:.1}->{:.1} vm {:.2}->{:.2} extrap {:.1} err {:.1}% grade {}",
        g.crown_uniform, g.crown_graded, g.vm_uniform, g.vm_graded,
        g.extrapolated, g.error_pct, g.grade);
    let pc = precond(&p, &w);
    println!("precond jacobi {} block {} deflation {} reduction {:.1}%",
        pc.jacobi, pc.block, pc.deflation, pc.reduction_pct);
    let pe = pendulum(&w);
    println!("pendulum model {:.1}mm published {:.0} ratio {:.2} fittedScale {:.2}",
        pe.model_range_mm, pe.published_range_mm, pe.ratio,
        pe.fitted_thermal_scale);
    let t = thm_pde(&p, &w);
    println!("thm pen {:.1}m core {:.1}C surf {:.1}C poreFront {:.1}m stress {:.2}MPa",
        t.penetration_m, t.core_temp_c, t.surface_temp_c,
        t.pore_front_m, t.thermal_stress_mpa);
    let s = spillway(&p, &w, 5.0);
    println!("spillway Q {:.0} v {:.1} scour {:.1} fs {:.2}",
        s.discharge_m3s, s.nappe_velocity_ms, s.scour_m, s.foundation_fs);
    let r = runner(&p);
    println!("runner D {:.2}m tip {:.1}m/s blade {:.1}Hz excite {:.1}Hz sep {:.0}% stress {:.0}MPa",
        r.runner_diameter_m, r.tip_speed_ms, r.blade_freq_hz,
        r.excitation_hz, r.separation_pct, r.stress_mpa);
    let d = dashboard(&p, &w);
    println!("dashboard structure {:.2} overall {:.2}", d.structure, d.overall);
    for mask in [0.0, 31.0, 21.0] {
        let st = story(mask);
        println!("story mask {} score {:.0} energy {:.0}TWh incidents {} health {:.2}",
            mask, st.score, st.energy_twh, st.incidents, st.final_health);
    }
    let pf = perf(&p, &w);
    println!("perf cg {}/{}/{} ms {:.0}/{:.0}",
        pf.coarse_cg, pf.medium_cg, pf.fine_cg,
        pf.coarse_ms_est, pf.fine_ms_est);
}
