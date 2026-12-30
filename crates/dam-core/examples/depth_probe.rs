use dam_core::*;
fn main() {
    let p = Params::default(); let w = Wall3dParams::default();
    let h = hex20_wall_mesh(&p, &w);
    println!("hex20wall {:.1}->{:.1}mm +{:.1}%", h.crown_hex8_mm, h.crown_hex20_mm, h.correction_pct);
    let g = gmg_solver(&p, &w);
    println!("gmgSolver amg {:.0} est {:.0}", g.amg_cg, g.gmg_cg_est);
    let s = saltelli_real(&p, &w);
    println!("saltelliReal water {:.2} joint {:.2} solves {}", s.water_share, s.joint_share, s.solves);
    let m = mpc_price(&p, &w);
    println!("mpcPrice revenue ${:.1}m energy {:.0} crown {:.1}",
        m.revenue_musd, m.energy_gwh, m.max_crown_mm);
}
