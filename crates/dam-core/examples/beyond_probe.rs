use dam_core::*;
fn main() {
    let p = Params::default(); let w = Wall3dParams::default();
    let u = wall_unified_feed(&p, &w);
    println!("unified crown {:.1} dmgIn {:.2} pore {:.2} -> dmg {:.2} eco {:.2} rel {:.2} health {:.2} cost ${:.1}m",
        u.crown_mm, u.damage_in, u.pore_in, u.coupled_damage_12m,
        u.coupled_ecology_12m, u.coupled_reliability_12m,
        u.dam_health_12m, u.cost_12m_musd);
    let r = wall_real_presets(&w);
    println!("hoover crown {:.1} vm {:.2} arch {:.2} conc {:.2} | coulee crown {:.1} vm {:.2} arch {:.2} conc {:.2}",
        r.hoover_crown_mm, r.hoover_vm_mpa, r.hoover_arch_share,
        r.hoover_concrete_mm3, r.coulee_crown_mm, r.coulee_vm_mpa,
        r.coulee_arch_share, r.coulee_concrete_mm3);
    let mut coulee = Params::default();
    coulee.dam_type = DamType::Gravity;
    coulee.height_m = 168.0; coulee.crest_len_m = 1592.0;
    coulee.base_width_m = 152.0; coulee.crest_width_m = 9.0;
    for rock in [true, false] {
        let mut cw = Wall3dParams { density: 1, rock_on: rock,
            fault_on: false, ..Default::default() };
        cw.water_frac = 0.95;
        cw.valley_exp = 0.8;
        let rc = wall3d(&coulee, &cw);
        println!("coulee rock={} crown {:.1} max {:.1} vm {:.2} cg {} eq {:.4}",
            rock, rc.crown_disp_mm, rc.max_disp_mm, rc.max_vm_mpa,
            rc.cg_iterations, rc.equilibrium_error);
    }
    for (name, h, crest, base) in [("grav-default",120.0,450.0,85.0),
        ("grav-narrow",168.0,450.0,152.0), ("grav-wide-low",60.0,1592.0,60.0)] {
        let mut gp = Params::default();
        gp.dam_type = DamType::Gravity; gp.height_m = h;
        gp.crest_len_m = crest; gp.base_width_m = base;
        let rg = wall3d(&gp, &Wall3dParams { density: 1,
            fault_on: false, ..Default::default() });
        println!("{} crown {:.1} max {:.1} vm {:.2} cg {}",
            name, rg.crown_disp_mm, rg.max_disp_mm, rg.max_vm_mpa,
            rg.cg_iterations);
    }
    let g = wall_gpu(&p, &w);
    println!("gpu nodes {} elems {} matvec {:.1}Mflop mem {:.0}MB speedup x{:.0} solve {:.2}s",
        g.fine_nodes, g.fine_elements, g.matvec_flops_m, g.memory_mb,
        g.est_gpu_speedup, g.est_fine_solve_s);
    let pl = wall_plasticity(&p, &w);
    println!("plasticity rockYield {:.3} concYield {:.3} residual {:.1}mm dissip {:.0}MJ",
        pl.rock_yield_frac, pl.concrete_yield_frac,
        pl.residual_crown_mm, pl.plastic_dissipation_mj);
    let o = wall_overtop(&p, &w, 3.0);
    println!("overtop v {:.1}m/s impact {:.0}kPa scour {:.1}m fs {:.2} crown {:.1}",
        o.nappe_velocity_ms, o.impact_pressure_kpa, o.plunge_scour_m,
        o.downstream_fs, o.crown_mm);
    let e = wall_erosion(&p, &w);
    println!("erosion grad {:.2} crit {:.2} fs {:.2} years {:.0} fines30y {:.1}%",
        e.gradient, e.critical_gradient, e.piping_fs,
        e.years_to_piping, e.fines_loss_pct);
    let c = wall_compound(&p, &w);
    println!("compound quake {:.1} flood {:.1} wave {:.1} peakVM {:.2} resid {:.2} slip {:.1}",
        c.crown_after_quake_mm, c.crown_after_flood_mm,
        c.crown_after_wave_mm, c.peak_vm_mpa, c.residual_damage,
        c.fault_slip_mm);
    let s = wall_shape_opt(&p, &w);
    println!("shape best curv {:.1} valley {:.1} joint {:.1} vm {:.2} (base {:.2}) vol {:.2} crown {:.1} evals {}",
        s.best_curv, s.best_valley, s.best_joint, s.best_vm_mpa,
        s.base_vm_mpa, s.best_volume_mm3, s.best_crown_mm, s.evaluations);
    let x = wall_export(&p, &w);
    println!("export nodes {} wall {} rock {} stlTri {} bbox {:.0}x{:.0}x{:.0}",
        x.nodes, x.wall_elements, x.rock_elements, x.stl_triangles,
        x.bbox_x_m, x.bbox_y_m, x.bbox_z_m);
    let b = wall_benchmark(&p, &w);
    println!("benchmark crown {:.1}/{:.1}/{:.1} conv {:.1}% cantilever {:.1} ring {:.2}MPa femVM {:.2} grade {}",
        b.crown_coarse_mm, b.crown_medium_mm, b.crown_fine_mm,
        b.convergence_pct, b.cantilever_mm, b.arch_ring_mpa,
        b.fem_vm_mpa, b.grade);
}
