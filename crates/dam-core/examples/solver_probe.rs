use dam_core::*;
fn main() {
    let p = Params::default(); let w = Wall3dParams::default();
    let h = hex20_real();
    println!("hex20real tip {:.2} exact {:.2} error {:.1}%",
        h.tip_mm, h.exact_mm, h.error_pct);
    let g = gmg_real();
    println!("gmg grid {} cycles {} reduction {:.2e} maxErr {:.4}",
        g.grid, g.v_cycles, g.residual_reduction, g.max_error);
    let c = cross_check();
    println!("crosscheck python {:.1} exact {:.1} ratio {:.3}",
        c.python_tip_mm, c.exact_mm, c.ratio);
    let a = contact_al(&p, &w);
    println!("contactAL pen {:.3}mm pressure {:.2}MPa crown {:.1}",
        a.penetration_mm, a.contact_pressure_mpa, a.crown_mm);
    let b = biot(&p, &w);
    println!("biot pore {:.0}kPa settle {:.1}mm", b.pore_pressure_kpa, b.settlement_mm);
    let f = fragility(&p, &w);
    println!("fragility prob@0.3g {:.2} series {:?}", f.prob_damage_03g, f.series);
    let j = joint_opt(&p, &w);
    println!("jointOpt level {:.2} energy {:.0} crown {:.1} margin {:.1}",
        j.best_level_frac, j.energy_gwh, j.crown_mm, j.constraint_margin_mm);
    let s = sobol_wall(&p, &w);
    println!("sobol rock {:.2} joint {:.2} water {:.2} thermal {:.2}",
        s.rock, s.joint, s.water, s.thermal);
}
