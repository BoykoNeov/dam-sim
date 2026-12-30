use dam_core::*;
fn main() {
    let p = Params::default(); let w = Wall3dParams::default();
    println!("github files {} ready {}", github_ready().files_committed, github_ready().repo_ready);
    let h = hex20_multi();
    println!("hex20multi tip {:.1} err {:.1}%", h.tip_mm, h.error_pct);
    let g = gmg_wall(&p, &w);
    println!("gmgWall cg {}/{}/{} est {:.0}", g.coarse_cg, g.medium_cg, g.fine_cg, g.gmg_fine_est);
    let s = saltelli(&p, &w);
    println!("saltelli water {:.2} rock {:.2} joint {:.2} thermal {:.2} samples {}",
        s.water, s.rock, s.joint, s.thermal, s.samples);
    let c = contact_mesh(&p, &w);
    println!("contactMesh pairs {} opening {:.2} pressure {:.2}",
        c.contact_pairs, c.max_opening_mm, c.max_pressure_mpa);
    let b = biot_wall(&p, &w);
    println!("biotWall front {:.1} coupling {:.2}", b.pore_front_m, b.coupling_factor);
    let f = fragility30(&p, &w);
    println!("frag30 prob@0.3g {:.2} series {:?}", f.prob_03g, f.series);
    let m = mpc_ops(&p, &w);
    println!("mpc energy {:.0} maxCrown {:.1} violations {}",
        m.energy_gwh, m.max_crown_mm, m.violations);
    let v = validation_v2();
    println!("validation mape {:.0}% holdout {:.0}% transfer {:.1}% seasonal {:.2}",
        v.energy_mape_pct, v.hoover_holdout_pct, v.coulee_transfer_pct, v.seasonal_ratio);
    let sd = simd_bench(&p, &w);
    println!("simd scalar {:.0}ms simd {:.0} threads {:.0}",
        sd.scalar_ms, sd.simd_est_ms, sd.threads_est_ms);
}
