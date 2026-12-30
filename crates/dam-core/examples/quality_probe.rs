use dam_core::*;
fn main() {
    let p = Params::default(); let w = Wall3dParams::default();
    let r = wall_richardson(&p, &w);
    println!("richardson {:.1}/{:.1}/{:.1} extrap {:.1} order {:.2} err {:.1}% vmExt {:.2} grade {}",
        r.crown_coarse, r.crown_medium, r.crown_fine, r.extrapolated,
        r.observed_order, r.error_estimate_pct, r.vm_extrapolated, r.grade);
    let s = wall_solver(&p, &w);
    println!("solver jacobi {} block {} reduction {:.1}% fine {}",
        s.jacobi_iterations, s.block_iterations,
        s.iteration_reduction_pct, s.fine_iterations);
    let h = wall_hoover_seasonal(&w);
    println!("hoover seasonal winter {:.1} summer {:.1} range {:.1} inRange {}",
        h.crown_winter_mm, h.crown_summer_mm, h.seasonal_range_mm, h.in_range);
    let f = wall_friction(&p, &w, 0.6);
    println!("friction open {:.2} slip {:.2} capped {:.2} crown {:.1} dissip {:.0}MJ",
        f.joint_opening_mm, f.fault_slip_mm, f.slip_capped_mm,
        f.crown_mm, f.dissipated_mj);
    let d = wall_direct_th(&p, &w);
    println!("direct modal {:.1} direct {:.1} diff {:.1}% residual {:.1}",
        d.modal_peak_mm, d.direct_peak_mm, d.difference_pct, d.residual_mm);
    let c = wall_cfd(&p, &w);
    println!("cfd hydro {:.0}MN cfd {:.0}MN ampl {:.2} crown {:.1}->{:.1}",
        c.hydrostatic_mn, c.cfd_mn, c.amplification,
        c.crown_hydro_mm, c.crown_cfd_mm);
    let fo = wall_foundation(&p, &w);
    println!("foundation grout {:.0}m drain {:.2} uplift {:.0}->{:.0} fs {:.2}->{:.2} cost ${:.1}m",
        fo.best_grout_depth_m, fo.best_drain_eff, fo.uplift_before_mn,
        fo.uplift_after_mn, fo.piping_fs_before, fo.piping_fs_after,
        fo.cost_musd);
    let re = wall_rehab(&p, &w);
    println!("rehab anchor {:.1} grout {:.1} drain {:.1} best {} cost ${:.0}m life +{:.0}y",
        re.anchor_benefit_mm, re.grout_benefit_mm, re.drain_benefit_mm,
        re.best_option, re.best_cost_musd, re.life_gain_years);
    let cl = wall_climate(&p, &w);
    println!("climate hot {:.1} flood {:.1} drought {:.1} range {:.2}MPa fatigue50y {:.4}",
        cl.crown_hot_mm, cl.crown_flood_mm, cl.crown_drought_mm,
        cl.stress_range_mpa, cl.fatigue_damage_50y);
    let cc = wall_calculix(&p, &w);
    println!("calculix nodes {} elems {} deck {:.0}KB checksum {:.0}",
        cc.nodes, cc.elements, cc.deck_kb_estimate, cc.checksum);
}
