use dam_core::{wall3d, Params, Wall3dParams};
fn main() {
    let p = Params::default();
    for density in [1usize, 2, 3] {
        let w = Wall3dParams { density, ..Default::default() };
        let t = std::time::Instant::now();
        let r = wall3d(&p, &w);
        println!("density {} nodes {} elems {} maxDisp {:.1}mm crown {:.1} vm {:.2} ten {:.2} comp {:.2} cracked {:.3} archShare {:.2} abut {:.0}MN found {:.0}MN uplift {:.0}MN freq {:.2}Hz cg {} eqErr {:.4} conc {:.2}Mm3 heel {:.2} joint {:.2}mm {:?}",
            density, r.nodes, r.elements, r.max_disp_mm, r.crown_disp_mm,
            r.max_vm_mpa, r.max_tensile_mpa, r.max_compressive_mpa,
            r.cracked_frac, r.arch_share, r.abutment_mn, r.foundation_mn,
            r.uplift_mn, r.first_freq_hz, r.cg_iterations,
            r.equilibrium_error, r.concrete_mm3, r.heel_tension_mpa,
            r.joint_opening_mm, t.elapsed());
    }
    let dynr = wall3d(&p, &Wall3dParams { density: 1, dyn_on: true,
        pga_g: 0.25, ..Default::default() });
    println!("dyn totalNodes {} rockElems {} faultElems {} slip {:.2}mm rockVM {:.2} peakCrown {:.1} peakVM {:.2} ampl {:.2} residDmg {:.3} freqs {:?} series {}",
        dynr.total_nodes, dynr.rock_elements, dynr.fault_elements,
        dynr.fault_slip_mm, dynr.rock_max_vm_mpa, dynr.dyn_peak_crown_mm,
        dynr.dyn_peak_vm_mpa, dynr.dyn_amplification,
        dynr.dyn_residual_damage, dynr.modal_freqs_hz, dynr.dyn_series.len());
    println!("dyn series crown range {:.1}..{:.1} shear max {:.0}MN accel max {:.3}g",
        dynr.dyn_series.iter().map(|r| r[2]).fold(f64::MAX, f64::min),
        dynr.dyn_series.iter().map(|r| r[2]).fold(f64::MIN, f64::max),
        dynr.dyn_series.iter().map(|r| r[3].abs()).fold(0.0, f64::max),
        dynr.dyn_series.iter().map(|r| r[1].abs()).fold(0.0, f64::max));
    let norock = wall3d(&p, &Wall3dParams { density: 1, rock_on: false,
        fault_on: false, ..Default::default() });
    println!("norock crown {:.1} vm {:.2} arch {:.2}",
        norock.crown_disp_mm, norock.max_vm_mpa, norock.arch_share);
    for pc in [0usize, 1, 2, 3] {
        let r = wall3d(&p, &Wall3dParams { solver_pc: pc, ..Default::default() });
        println!("pc {} cg {} crown {:.2}", pc, r.cg_iterations, r.crown_disp_mm);
    }
    for graded in [false, true] {
        let r = wall3d(&p, &Wall3dParams { graded_mesh: graded, ..Default::default() });
        println!("graded {} crown {:.2} vm {:.2} cg {}", graded, r.crown_disp_mm, r.max_vm_mpa, r.cg_iterations);
    }
    // Load cases
    for (name, w) in [
        ("empty", Wall3dParams { water_frac: 0.05, ..Default::default() }),
        ("full+seismic", Wall3dParams { water_frac: 1.0, seismic_g: 0.2, ..Default::default() }),
        ("thermal", Wall3dParams { thermal_delta_c: 25.0, ..Default::default() }),
        ("no-damage", Wall3dParams { damage_on: false, ..Default::default() }),
        ("ice", Wall3dParams { ice_kn_m: 300.0, ..Default::default() }),
    ] {
        let r = wall3d(&p, &w);
        println!("{} crown {:.1}mm vm {:.2} ten {:.2} cracked {:.3}",
            name, r.crown_disp_mm, r.max_vm_mpa, r.max_tensile_mpa, r.cracked_frac);
    }
}
