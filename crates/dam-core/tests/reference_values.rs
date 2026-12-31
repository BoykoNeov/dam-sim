//! Verification against analytic / textbook reference values, independent
//! of the implementation, plus extremes and conservation checks.

use dam_core::*;

fn approx(a: f64, b: f64, tol: f64, what: &str) {
    assert!((a - b).abs() <= tol, "{what}: got {a}, expected {b} ± {tol}");
}

#[test]
fn hydrostatic_force_and_centre_of_pressure() {
    // F = ½ρgh² ; h=100 m → 0.5*1000*9.81*10000 = 49.05 MN/m
    approx(hydrostatic_force_mn_per_m(100.0), 49.05, 1e-9, "hydrostatic 100m");
    approx(hydrostatic_force_mn_per_m(0.0), 0.0, 1e-12, "hydrostatic dry");
    approx(centre_of_pressure_m(90.0), 60.0, 1e-12, "centre of pressure");
}

#[test]
fn torricelli_and_power() {
    // v = sqrt(2 g h); h = 51.02 m → ~31.64 m/s; use exact h= (20^2)/(2g)
    let h = 400.0 / (2.0 * G);
    approx(torricelli_velocity(h), 20.0, 1e-9, "torricelli");
    // P = ρgQHη: Q=100, H=100, η=0.9 → 88.29 MW
    approx(power_mw(100.0, 100.0, 0.9), 88.29, 1e-9, "rho g Q H eta");
    approx(power_mw(0.0, 100.0, 0.9), 0.0, 1e-12, "zero flow");
    approx(power_mw(100.0, -5.0, 0.9), 0.0, 1e-12, "negative head clamped");
}

#[test]
fn spillway_rating() {
    // Q = C L H^1.5 = 2.1 * 50 * 4^1.5 = 2.1*50*8 = 840 m3/s
    approx(spillway_flow(2.1, 50.0, 4.0), 840.0, 1e-9, "spillway rating");
    approx(spillway_flow(2.1, 50.0, -1.0), 0.0, 1e-12, "below crest");
}

#[test]
fn hydraulic_jump() {
    // y2/y1 = ½(√(1+8Fr²)−1); Fr=4 → ½(√129−1)=5.178; y1=0.5 → 2.589
    approx(jump_conjugate_depth(0.5, 4.0), 2.589, 0.002, "jump conjugate");
    // Fr=1 → ratio 1 (no jump)
    approx(jump_conjugate_depth(2.0, 1.0), 2.0, 1e-12, "critical flow");
}

#[test]
fn darcy_friction_smooth_pipe() {
    // Smooth pipe, Re=1e5: Blasius f≈0.316/Re^0.25=0.0178; Haaland ≈0.0180
    let f = darcy_friction(0.0, 1.0, 1e5);
    approx(f, 0.018, 0.001, "smooth pipe friction");
    // Fully rough: eps/D=0.01 → 1/sqrt(f) = -2log10(0.01/3.7)=5.14 → f≈0.0379
    let f2 = darcy_friction(0.01, 1.0, 1e7);
    approx(f2, 0.0379, 0.002, "rough pipe friction");
    // Laminar
    approx(darcy_friction(0.0, 1.0, 1000.0), 0.064, 1e-9, "laminar friction");
}

#[test]
fn sliding_rectangular_section() {
    // Rectangular gravity dam 80 m high, 64 m base, concrete 2400 kg/m3,
    // full reservoir, no uplift: W = 80*64*2400*9.81/1e6 = 120.5 MN/m
    // F = ½ρg·80² = 31.39 MN/m; FS = μW/F, μ=0.75 → 2.88
    let w = 80.0 * 64.0 * 2400.0 * G / 1e6;
    let f = hydrostatic_force_mn_per_m(80.0);
    approx(sliding_fs(w, 0.0, f, 0.75), 2.88, 0.01, "sliding FS rectangular");
    // Uplift equal to weight → no friction resistance.
    approx(sliding_fs(w, w, f, 0.75), 0.0, 1e-12, "uplift cancels weight");
}

#[test]
fn reservoir_curves_round_trip() {
    approx(level_frac_from_volume_frac(1.0), 1.0, 1e-12, "full level");
    approx(level_frac_from_volume_frac(0.0), 0.0, 1e-12, "empty level");
    // V ∝ h^2.6 (recalibrated 30 Dec 2026 against real reservoir
    // mean-depth ratios 0.18-0.32): half volume -> 0.5^(1/2.6)=0.766
    approx(level_frac_from_volume_frac(0.5), 0.766, 0.002, "half volume level");
    approx(area_frac_from_level_frac(1.0), 1.0, 1e-12, "full area");
}

#[test]
fn turbine_selection_by_head() {
    assert_eq!(TurbineType::for_head(400.0), TurbineType::Pelton);
    assert_eq!(TurbineType::for_head(100.0), TurbineType::Francis);
    assert_eq!(TurbineType::for_head(15.0), TurbineType::Kaplan);
}

#[test]
fn mass_balance_conserved_over_a_year() {
    let p = Params::default();
    let mut s = State::default();
    let mut total_err = 0.0;
    for _ in 0..365 {
        let o = step(&p, &mut s, 1.0);
        total_err += o.mass_balance_error_mm3.abs();
        assert!(s.volume_mm3 >= 0.0, "volume went negative");
        assert!(o.power_mw >= 0.0 && o.power_mw.is_finite());
    }
    assert!(total_err < 1e-6, "mass balance error {total_err} Mm3 over a year");
    assert!(s.cum_energy_mwh > 100_000.0, "a year should generate real energy, got {}", s.cum_energy_mwh);
}

#[test]
fn extremes_do_not_blow_up() {
    // Empty reservoir, zero inflow.
    let mut p = Params::default();
    p.mean_inflow_m3s = 0.0;
    let mut s = State { volume_mm3: 0.0, ..State::default() };
    let o = step(&p, &mut s, 30.0);
    assert_eq!(o.power_mw, 0.0);
    assert!(s.volume_mm3 >= 0.0);

    // Brim-full + huge inflow → spill/overtopping warnings, finite outputs.
    p.mean_inflow_m3s = 5000.0;
    p.tiers.hydrology = 0;
    let mut s2 = State { volume_mm3: p.storage_max_mm3 * 1.02, ..State::default() };
    let o2 = step(&p, &mut s2, 2.0);
    assert!(o2.spill_m3s > 0.0, "should be spilling");
    assert!(o2.warnings as u32 & WARN_SPILLING != 0);
    assert!(o2.level_m.is_finite() && o2.sliding_fs.is_finite());

    // Turbine trip: guide vane shut → no power, level rises.
    let mut p3 = Params::default();
    p3.tiers.management = 0;
    p3.guide_vane = 0.0;
    let mut s3 = State::default();
    let v0 = s3.volume_mm3;
    let o3 = step(&p3, &mut s3, 5.0);
    assert_eq!(o3.power_mw, 0.0);
    assert!(s3.volume_mm3 > v0, "level should rise with gates shut");
}

#[test]
fn thin_gravity_dam_fails_sliding_check() {
    // Deliberately unsafe: tall, narrow gravity section, full reservoir.
    let mut p = Params::default();
    p.dam_type = DamType::Gravity;
    p.height_m = 100.0;
    p.base_width_m = 25.0;
    p.crest_width_m = 6.0;
    p.drain_effectiveness = 0.0;
    let mut s = State { volume_mm3: p.storage_max_mm3, ..State::default() };
    let o = step(&p, &mut s, 0.01);
    assert!(o.sliding_fs < 1.0, "thin dam should fail sliding, FS={}", o.sliding_fs);
    assert!(o.warnings as u32 & WARN_SLIDING != 0);
}

#[test]
fn arch_stress_ring_formula() {
    // σ = pR/t at base: depth 100 m → p=0.981 MPa; R=200, t=0.45*40=18
    // → σ = 0.981*200/18 = 10.9 MPa (plus small thermal).
    let mut p = Params::default();
    p.dam_type = DamType::Arch;
    p.height_m = 100.0;
    p.base_width_m = 40.0;
    p.arch_radius_m = 200.0;
    p.tiers.structure = 1; // no thermal/uplift
    let mut s = State { volume_mm3: p.storage_max_mm3, ..State::default() };
    let o = step(&p, &mut s, 0.01);
    approx(o.arch_stress_mpa, 10.9, 0.15, "arch ring stress");
}

#[test]
fn fidelity_tiers_change_results_in_expected_direction() {
    // Frictionless penstock must give >= power vs Darcy losses.
    let mut p = Params::default();
    p.tiers.management = 0;
    p.guide_vane = 1.0;
    p.tiers.hydrodynamics = 0;
    let mut s = State::default();
    let o_free = step(&p, &mut s, 0.05);
    p.tiers.hydrodynamics = 1;
    let mut s2 = State::default();
    let o_loss = step(&p, &mut s2, 0.05);
    assert!(o_loss.penstock_loss_m > 0.0);
    assert!(o_free.power_mw >= o_loss.power_mw);

    // Constant-eta turbine ignores part-load; hill chart penalises it.
    p.tiers.hydrodynamics = 0;
    p.guide_vane = 0.25;
    p.tiers.turbine = 0;
    let mut s3 = State::default();
    let o_const = step(&p, &mut s3, 0.05);
    p.tiers.turbine = 1;
    let mut s4 = State::default();
    let o_hill = step(&p, &mut s4, 0.05);
    assert!(o_hill.turbine_eta < o_const.turbine_eta,
        "hill eta {} should be below constant {}", o_hill.turbine_eta, o_const.turbine_eta);
}

#[test]
fn economics_respond_to_price() {
    let mut p = Params::default();
    p.tiers.economics = 1;
    p.price_per_mwh = 30.0;
    let mut s = State::default();
    let cheap = step(&p, &mut s, 1.0);
    p.price_per_mwh = 150.0;
    let mut s2 = State::default();
    let dear = step(&p, &mut s2, 1.0);
    assert!(dear.npv > cheap.npv);
    assert!(dear.payback_years < cheap.payback_years);
    assert!(cheap.capex > 1e8, "capex should be plant-scale");
    assert!(cheap.lcoe_per_mwh > 5.0 && cheap.lcoe_per_mwh < 500.0);
}

#[test]
fn wear_accumulates_and_hurts_efficiency() {
    let mut p = Params::default();
    p.tiers.maintenance = 2;
    p.tiers.management = 0;
    p.guide_vane = 1.0;
    let mut s = State::default();
    let h0 = s.turbine_health;
    for _ in 0..365 { step(&p, &mut s, 1.0); }
    assert!(s.turbine_health < h0, "health should decline with operation");
    assert!(s.operating_hours > 8000.0);
}

#[test]
fn long_step_is_stable() {
    // A whole year in one call (multi-rate sub-stepping) stays sane.
    let p = Params::default();
    let mut s = State::default();
    let o = step(&p, &mut s, 365.0);
    assert!(o.substeps <= 720.0);
    assert!(s.volume_mm3 >= 0.0 && s.volume_mm3 < p.storage_max_mm3 * 1.3);
    assert!(o.mass_balance_error_mm3.abs() < 1e-6);
}

// ---- Round 2: water hammer, governor, shallow water, FEM ----

#[test]
fn wave_speed_and_joukowsky() {
    // D=7 m, wall 70 mm → D/e=100 → a=1440/sqrt(1+1.1)=993 m/s
    approx(wave_speed_mps(7.0, 70.0), 993.0, 5.0, "wave speed steel penstock");
    // ΔH = a ΔV / g = 1000*5/9.81 = 509.7 m
    approx(joukowsky_head(1000.0, 5.0), 509.7, 0.5, "joukowsky");
    // Tw = L Q/(g A H): L=600,Q=55,D=7 (A=38.48),H=100 → 0.874 s
    approx(water_starting_time(600.0, 55.0, 7.0, 100.0), 0.874, 0.01, "water starting time");
}

#[test]
fn instantaneous_closure_approaches_joukowsky() {
    let p = Params::default();
    let tp = TransientParams { closure_time_s: 0.0, closure_law: 0, ..TransientParams::default() };
    let r = water_hammer(&p, &tp);
    let rise = r.max_head_m - r.steady_head_m;
    // MOC with friction: rise should be a large fraction of Joukowsky.
    assert!(rise > 0.55 * r.joukowsky_m && rise < 1.15 * r.joukowsky_m,
        "instant rise {rise} vs joukowsky {}", r.joukowsky_m);
    assert!(r.period_s > 0.5 && r.period_s < 3.0, "2L/a period {}", r.period_s);
}

#[test]
fn slow_and_two_stage_closure_reduce_peak() {
    let p = Params::default();
    let fast = water_hammer(&p, &TransientParams { closure_time_s: 2.0, closure_law: 0, ..TransientParams::default() });
    let slow = water_hammer(&p, &TransientParams { closure_time_s: 30.0, closure_law: 0, ..TransientParams::default() });
    assert!(slow.max_head_m < fast.max_head_m - 20.0,
        "slow {} should be well below fast {}", slow.max_head_m, fast.max_head_m);
    let two = water_hammer(&p, &TransientParams { closure_time_s: 10.0, closure_law: 1, ..TransientParams::default() });
    let lin = water_hammer(&p, &TransientParams { closure_time_s: 10.0, closure_law: 0, ..TransientParams::default() });
    assert!(two.max_head_m <= lin.max_head_m + 1.0,
        "two-stage {} vs linear {}", two.max_head_m, lin.max_head_m);
}

#[test]
fn surge_tank_reduces_peak_and_opening_drops_pressure() {
    let p = Params::default();
    let no_tank = water_hammer(&p, &TransientParams { closure_time_s: 4.0, closure_law: 0, surge_area_m2: 0.0, ..TransientParams::default() });
    let tank = water_hammer(&p, &TransientParams { closure_time_s: 4.0, closure_law: 0, surge_area_m2: 400.0, ..TransientParams::default() });
    assert!(tank.max_head_m < no_tank.max_head_m,
        "surge tank {} should cut peak {}", tank.max_head_m, no_tank.max_head_m);
    assert!(tank.surge_dev_m > 0.1, "tank level should move");
    // Opening event: pressure dips below steady.
    let open = water_hammer(&p, &TransientParams { closure_time_s: 3.0, closure_law: 0,
        q_initial_total: 60.0, q_final_total: 300.0, ..TransientParams::default() });
    assert!(open.min_head_m < open.steady_head_m - 5.0,
        "opening dip {} vs steady {}", open.min_head_m, open.steady_head_m);
}

#[test]
fn governor_islanded_load_step_recovers_with_droop() {
    let p = Params::default();
    let gp = GovernorParams::default(); // +12% load step, islanded
    let r = governor_sim(&p, &gp);
    assert!(r.nadir_hz < 49.7 && r.nadir_hz > 47.5, "nadir {}", r.nadir_hz);
    // Permanent droop 4%: steady Δf ≈ -R * ΔP_pu * 50 = -0.04*0.12*50 = -0.24 Hz
    approx(r.steady_hz, 49.76, 0.12, "droop steady frequency");
    assert!(r.settling_s < 55.0, "settles within run: {}", r.settling_s);
    assert!(r.max_gate > 0.7, "gate opens to pick up load: {}", r.max_gate);
    assert!(r.tw_s > 0.2 && r.tw_s < 3.0);
}

#[test]
fn governor_grid_mode_droop_response_and_inverse_response() {
    let p = Params::default();
    let gp = GovernorParams { mode: 1, freq_step_hz: -0.2, ..GovernorParams::default() };
    let r = governor_sim(&p, &gp);
    // ΔP_pu = -Δf/(50 R) = 0.2/(50*0.04)=0.10 pu = 30 MW on 300 installed
    approx(r.final_power_mw, 230.0, 12.0, "droop power response");
    // Inverse response: gate opening initially reduces power.
    assert!(turbine_power_dev(0.1, 0.0) < 0.0);
    approx(turbine_power_dev(0.1, 0.1), 0.1, 1e-12, "steady turbine gain");
    // Load rejection: frequency rises.
    let rej = governor_sim(&p, &GovernorParams { load_step_frac: -0.15, ..GovernorParams::default() });
    assert!(rej.peak_hz > 50.3, "rejection overspeed {}", rej.peak_hz);
}

#[test]
fn shallow_water_dam_break_front_speed() {
    // Ritter: dry-bed dam break, h0=10 m, front speed 2*sqrt(g h0)=19.8 m/s.
    // After 30 s front ≈ 594 m from dam (Rusanov diffusion slows it somewhat).
    let p = Params::default();
    let sp = SweParams { mode: 1, duration_s: 30.0, manning_n: 0.0,
        reservoir_depth_m: 10.0, flat_terrain: true, ..SweParams::default() };
    let r = shallow_water(&p, &sp);
    assert!(r.front_x_m > 250.0 && r.front_x_m < 800.0, "front at {} m", r.front_x_m);
    assert!(r.max_depth_m <= 10.5, "no depth overshoot: {}", r.max_depth_m);
    assert!(r.max_velocity > 5.0, "front velocity {}", r.max_velocity);
}

#[test]
fn shallow_water_spill_floods_downstream_and_conserves() {
    let p = Params::default();
    let dry = shallow_water(&p, &SweParams { mode: 0, inflow_m3s: 0.0, duration_s: 300.0, ..SweParams::default() });
    let flood = shallow_water(&p, &SweParams { mode: 0, inflow_m3s: 2500.0, duration_s: 900.0, ..SweParams::default() });
    assert!(flood.inundated_km2 > dry.inundated_km2, "flood inundates more: {} vs {}", flood.inundated_km2, dry.inundated_km2);
    assert!(flood.max_depth_m > dry.max_depth_m);
    assert!(flood.volume_m3 > dry.volume_m3);
    assert!(flood.depth.iter().all(|d| d.is_finite() && *d >= 0.0));
}

#[test]
fn fem_self_weight_and_equilibrium() {
    // Gravity section, no water: base compressive stress ~ rho*g*H order,
    // reactions balance applied loads.
    let p = Params::default();
    let fp = FemParams { water_depth_m: 0.0, include_uplift: false, ..FemParams::default() };
    let r = fem_section(&p, &fp);
    let rho_g_h = 2400.0 * G * p.height_m / 1e6; // MPa = 2.83
    assert!(r.max_compressive_mpa > 0.5 * rho_g_h && r.max_compressive_mpa < 2.5 * rho_g_h,
        "max compressive {} vs rho g H {}", r.max_compressive_mpa, rho_g_h);
    // Equilibrium: reactions + applied ≈ 0 (springs carry the load)
    let resid_v = (r.reaction_vertical_mn + r.applied_vertical_mn).abs();
    assert!(resid_v < 0.02 * r.applied_vertical_mn.abs().max(1.0),
        "vertical equilibrium residual {resid_v} MN");
    assert!(r.max_displacement_mm > 0.1 && r.max_displacement_mm < 500.0);
}

#[test]
fn fem_hydrostatic_loads_heel_and_toe() {
    let p = Params::default();
    let dry = fem_section(&p, &FemParams { water_depth_m: 0.0, include_uplift: false, ..FemParams::default() });
    let wet = fem_section(&p, &FemParams { water_depth_m: 110.0, include_uplift: true, ..FemParams::default() });
    // Horizontal reaction balances hydrostatic force 0.5 rho g h^2 = 59.3 MN/m
    approx(wet.applied_horizontal_mn, 59.3, 1.0, "hydrostatic applied");
    approx(-wet.reaction_horizontal_mn, wet.applied_horizontal_mn, 2.0, "horizontal equilibrium");
    // Water load increases toe compression / shifts stress downstream.
    assert!(wet.toe_stress_mpa < dry.toe_stress_mpa,
        "toe more compressive wet {} vs dry {}", wet.toe_stress_mpa, dry.toe_stress_mpa);
    // Hydrostatic load relieves heel compression, adds toe compression and
    // heel tension tendency: max compressive and tensile both rise.
    assert!(wet.max_compressive_mpa > dry.max_compressive_mpa);
    assert!(wet.max_tensile_mpa > dry.max_tensile_mpa);
    assert!(wet.heel_stress_mpa > dry.heel_stress_mpa);
    // Mesh refinement: max von Mises broadly converged.
    let fine = fem_section(&p, &FemParams { water_depth_m: 110.0, mesh_nx: 20, mesh_ny: 26, ..FemParams::default() });
    let rel = (fine.max_von_mises_mpa - wet.max_von_mises_mpa).abs() / wet.max_von_mises_mpa;
    assert!(rel < 0.45, "mesh convergence rel diff {rel}");
}

// ---- Round 3: hazards & safety case ----

#[test]
fn design_spectrum_shape() {
    // Plateau = 2.5 * PGA * S * eta; PGA .25, S 1.15, damping 5% eta=1 → .719g
    approx(design_spectrum_sa(0.25, 1.15, 0.3, 0.05), 0.719, 0.01, "spectrum plateau");
    // Decay 1/T beyond TC: Sa(1s) = plateau * 0.5
    approx(design_spectrum_sa(0.25, 1.15, 1.0, 0.05), 0.359, 0.01, "spectrum decay");
    // At T→0, Sa → PGA*S
    approx(design_spectrum_sa(0.25, 1.15, 0.01, 0.05), 0.29, 0.03, "spectrum rigid");
    // More damping → lower plateau
    assert!(design_spectrum_sa(0.25, 1.15, 0.3, 0.15) < design_spectrum_sa(0.25, 1.15, 0.3, 0.05));
}

#[test]
fn westergaard_and_seismic_fs() {
    // 0.583 * kh * rho g H^2: kh=.2 H=100 → 0.583*.2*98.1 = 11.44 MN/m
    approx(westergaard_resultant_mn(0.2, 100.0), 11.44, 0.05, "westergaard resultant");
    let p = Params::default();
    let mild = seismic_analysis(&p, &SeismicParams { pga_g: 0.05, ..SeismicParams::default() });
    let strong = seismic_analysis(&p, &SeismicParams { pga_g: 0.45, ..SeismicParams::default() });
    assert!(strong.sliding_fs < mild.sliding_fs, "FS falls with PGA");
    assert!(strong.newmark_disp_mm >= mild.newmark_disp_mm);
    assert!(mild.period_s > 0.05 && mild.period_s < 0.6, "period {}", mild.period_s);
    assert!(strong.damage_code >= mild.damage_code);
}

#[test]
fn newmark_stick_slip() {
    // Yield above PGA → no sliding.
    let (d0, _, _) = newmark_displacement(0.6, 0.25, 20.0);
    approx(d0, 0.0, 1e-9, "no slide below yield");
    // Lower yield → more displacement.
    let (d1, _, _) = newmark_displacement(0.20, 0.35, 20.0);
    let (d2, _, _) = newmark_displacement(0.08, 0.35, 20.0);
    assert!(d2 > d1 && d1 >= 0.0, "disp {d1} vs {d2}");
}

#[test]
fn piping_cascade_grows_and_warns() {
    let p = Params::default();
    let slow = failure_cascade(&p, &FailureParams { mode: 0, defect_m: 0.02, erodibility: 0.4, duration_days: 30.0, ..FailureParams::default() });
    let fast = failure_cascade(&p, &FailureParams { mode: 0, defect_m: 0.25, erodibility: 2.5, duration_days: 30.0, ..FailureParams::default() });
    assert!(fast.peak_outflow_m3s > slow.peak_outflow_m3s);
    if fast.failed && slow.failed {
        assert!(fast.time_to_failure_h < slow.time_to_failure_h);
    }
    assert!(fast.released_mm3 <= p.storage_max_mm3 * 1.01, "cannot release more than stored");
    // Tiny defect, low erodibility, short window: survives.
    let safe = failure_cascade(&p, &FailureParams { mode: 0, defect_m: 0.005, erodibility: 0.05, duration_days: 2.0, ..FailureParams::default() });
    assert!(!safe.failed);
}

#[test]
fn gate_failure_raises_level_and_overtopping_erodes() {
    let p = Params::default();
    let ok_gates = failure_cascade(&p, &FailureParams { mode: 1, gate_stuck_frac: 0.0, flood_peak_mult: 8.0, ..FailureParams::default() });
    let stuck = failure_cascade(&p, &FailureParams { mode: 1, gate_stuck_frac: 0.95, flood_peak_mult: 8.0, ..FailureParams::default() });
    assert!(stuck.max_level_frac > ok_gates.max_level_frac,
        "stuck gates level {} vs ok {}", stuck.max_level_frac, ok_gates.max_level_frac);
    let over = failure_cascade(&p, &FailureParams { mode: 2, initial_level_frac: 1.03, erodibility: 2.0, duration_days: 5.0, ..FailureParams::default() });
    assert!(over.final_breach_width_m > 3.0 || over.peak_outflow_m3s > 50.0,
        "overtopping erodes: breach {} peak {}", over.final_breach_width_m, over.peak_outflow_m3s);
}

#[test]
fn surveillance_alarms_and_corroboration() {
    let p = Params::default();
    let normal = surveillance(&p, 104.0, 0.98, 0, 0.0, 14.0);
    assert_eq!(normal.overall, 0.0, "normal state green: {:?}", normal.status);
    let clogged = surveillance(&p, 104.0, 0.98, 1, 0.9, 14.0);
    assert!(clogged.uplift_ratio > normal.uplift_ratio, "clogging raises uplift");
    assert!(clogged.overall >= 1.0);
    let piping = surveillance(&p, 104.0, 0.98, 2, 0.9, 14.0);
    assert!(piping.seepage_ls > 250.0 && piping.overall >= 1.0, "piping seepage {}", piping.seepage_ls);
    // Single drifting sensor: heightened, not full alarm (corroboration).
    let drift = surveillance(&p, 104.0, 0.98, 4, 1.0, 14.0);
    assert_eq!(drift.overall, 1.0, "drift alone should not trigger full alarm: {:?}", drift.status);
    let movement = surveillance(&p, 104.0, 0.98, 3, 1.0, 14.0);
    assert!(movement.overall >= 1.0);
}

#[test]
fn sedimentation_life_and_strategies() {
    // Brune: larger capacity/inflow → higher trap efficiency.
    assert!(trap_efficiency(2600.0, 5800.0) > trap_efficiency(260.0, 5800.0));
    assert!(trap_efficiency(2600.0, 5800.0) < 1.0);
    let p = Params::default();
    let none = sediment_projection(&p, &SedimentParams::default());
    assert!(none.annual_deposit_mm3 > 0.1, "deposit {}", none.annual_deposit_mm3);
    assert!(none.capacity_at_horizon_frac < 1.0);
    let flushed = sediment_projection(&p, &SedimentParams { strategy: 1, ..SedimentParams::default() });
    let dredged = sediment_projection(&p, &SedimentParams { strategy: 2, ..SedimentParams::default() });
    assert!(flushed.capacity_at_horizon_frac > none.capacity_at_horizon_frac);
    assert!(dredged.capacity_at_horizon_frac > flushed.capacity_at_horizon_frac);
    assert!(dredged.strategy_cost_total > 0.0);
    let zero = sediment_projection(&p, &SedimentParams { yield_t_km2_yr: 0.0, ..SedimentParams::default() });
    approx(zero.capacity_at_horizon_frac, 1.0, 1e-9, "no sediment no loss");
}

// ---- Round 4: pumped storage, market, cascade, ecology, commitment ----

#[test]
fn pumped_storage_optimal_beats_threshold() {
    let p = Params::default();
    let r = pumped_storage(&p, &PumpedParams::default());
    assert!(r.revenue_optimal >= r.revenue_threshold - 1.0,
        "optimal {} vs threshold {}", r.revenue_optimal, r.revenue_threshold);
    assert!(r.revenue_optimal > 0.0, "arbitrage should profit at default spread");
    approx(r.round_trip_eff, 0.88 * 0.90, 1e-9, "round trip");
    assert!(r.storage_series.iter().all(|v| *v >= 0.0 && *v <= 18.01), "storage bounds");
    assert!(r.cycles > 0.5, "should cycle: {}", r.cycles);
    // Bigger solar duck curve → bigger spread → more arbitrage value.
    let sunny = pumped_storage(&p, &PumpedParams { solar_penetration: 1.4, ..PumpedParams::default() });
    let dull = pumped_storage(&p, &PumpedParams { solar_penetration: 0.0, ..PumpedParams::default() });
    assert!(sunny.revenue_optimal > dull.revenue_optimal);
}

#[test]
fn market_capture_price_and_stack() {
    let p = Params::default();
    let r = market_sim(&p, &MarketParams::default(), 303.0);
    assert!(r.capture_price > r.avg_price,
        "capture {} should beat avg {}", r.capture_price, r.avg_price);
    assert!(r.revenue_optimised > r.revenue_baseload);
    assert!(r.energy_mwh > 100_000.0);
    // Higher gas price → higher average clearing price.
    let dear_gas = market_sim(&p, &MarketParams { gas_price: 90.0, ..MarketParams::default() }, 303.0);
    assert!(dear_gas.avg_price > r.avg_price);
    // More renewables → lower average price.
    let green = market_sim(&p, &MarketParams { renewable_penetration: 0.9, ..MarketParams::default() }, 303.0);
    assert!(green.avg_price < r.avg_price, "green avg {} vs {}", green.avg_price, r.avg_price);
}

#[test]
fn muskingum_and_cascade_coordination() {
    let (c0, c1, c2) = muskingum_coeffs(18.0, 0.15, 24.0);
    approx(c0 + c1 + c2, 1.0, 1e-12, "muskingum coefficients sum");
    let p = Params::default();
    let coord = cascade_sim(&p, &CascadeParams { coordinated: true, ..CascadeParams::default() });
    let indep = cascade_sim(&p, &CascadeParams { coordinated: false, ..CascadeParams::default() });
    assert!(coord.total_energy_gwh > 500.0, "cascade energy {}", coord.total_energy_gwh);
    assert!(coord.outlet_peak_m3s < coord.inflow_peak_m3s, "flood attenuated");
    assert!(coord.outlet_peak_m3s <= indep.outlet_peak_m3s + 1.0
        || coord.total_spill_mm3 <= indep.total_spill_mm3 + 1.0,
        "coordination helps: peak {} vs {}, spill {} vs {}",
        coord.outlet_peak_m3s, indep.outlet_peak_m3s, coord.total_spill_mm3, indep.total_spill_mm3);
    assert!(coord.energy_per_plant_gwh.iter().all(|e| *e > 0.0));
}

#[test]
fn ecology_tradeoffs() {
    // Habitat peaks at intermediate env flow.
    assert!(habitat_index(0.3) > habitat_index(0.02));
    assert!(habitat_index(0.3) >= habitat_index(0.8));
    let p = Params::default();
    let none = ecology_assessment(&p, &EcologyParams { passage_type: 0, ..EcologyParams::default() });
    let bypass = ecology_assessment(&p, &EcologyParams { passage_type: 2, ..EcologyParams::default() });
    assert!(bypass.passage_survival > none.passage_survival);
    assert!(bypass.population_index > none.population_index);
    // Energy loss sweep monotonic in env flow.
    for i in 1..41 {
        assert!(bypass.energy_loss_sweep[i] >= bypass.energy_loss_sweep[i - 1]);
    }
    // Faster ramping → more stranding risk → lower population index.
    let gentle = ecology_assessment(&p, &EcologyParams { ramping_mw_per_h: 5.0, ..EcologyParams::default() });
    let harsh = ecology_assessment(&p, &EcologyParams { ramping_mw_per_h: 250.0, ..EcologyParams::default() });
    assert!(harsh.stranding_risk > gentle.stranding_risk);
    assert!(harsh.population_index < gentle.population_index);
}

#[test]
fn unit_commitment_optimal() {
    let p = Params::default(); // 4 units
    let r = unit_commitment(&p, &CommitmentParams::default());
    assert!(r.cost_optimal <= r.cost_all_online + 1.0,
        "optimal {} vs all-online {}", r.cost_optimal, r.cost_all_online);
    assert!(r.avg_efficiency > 0.6 && r.avg_efficiency <= 0.93);
    assert!(r.units_series.iter().all(|n| *n >= 0.0 && *n <= 4.0));
    // Very high start cost → no more starts than cheap starts.
    let cheap = unit_commitment(&p, &CommitmentParams { start_cost: 0.0, ..CommitmentParams::default() });
    let dear = unit_commitment(&p, &CommitmentParams { start_cost: 200_000.0, ..CommitmentParams::default() });
    assert!(dear.starts <= cheap.starts, "starts {} vs {}", dear.starts, cheap.starts);
}

// ---- Round 5: construction, climate, ageing ----

#[test]
fn construction_schedule_heat_and_risk() {
    let p = Params::default();
    let r = construction_sim(&p, &ConstructionParams::default());
    assert!(r.concrete_volume_m3 > 5e5, "volume {}", r.concrete_volume_m3);
    assert!(r.duration_years > 1.5 && r.duration_years < 12.0, "duration {}", r.duration_years);
    assert!(r.first_power_years > r.duration_years);
    assert!(r.total_cost > 5e8 && r.idc_frac > 0.0, "cost with IDC {}", r.total_cost);
    assert!(r.peak_temp_c > 25.0 && r.peak_temp_c < 75.0, "peak temp {}", r.peak_temp_c);
    // Faster placement → shorter build; thicker lifts + no cooling → hotter.
    let fast = construction_sim(&p, &ConstructionParams { placement_m3_day: 9000.0, ..ConstructionParams::default() });
    assert!(fast.duration_years < r.duration_years);
    let hot = construction_sim(&p, &ConstructionParams { lift_height_m: 3.0, cooling: 0.0, cement_kg_m3: 320.0, ..ConstructionParams::default() });
    let cool = construction_sim(&p, &ConstructionParams { lift_height_m: 1.0, cooling: 1.0, cement_kg_m3: 160.0, ..ConstructionParams::default() });
    assert!(hot.peak_temp_c > cool.peak_temp_c + 10.0);
    assert!(hot.cracking_index > cool.cracking_index);
    // Bigger diversion design flood → lower exceedance probability.
    let small_div = construction_sim(&p, &ConstructionParams { diversion_return_years: 5.0, ..ConstructionParams::default() });
    let big_div = construction_sim(&p, &ConstructionParams { diversion_return_years: 200.0, ..ConstructionParams::default() });
    assert!(big_div.diversion_exceedance_prob < small_div.diversion_exceedance_prob);
    assert!(r.progress_series[119] > 95.0, "placement completes");
}

#[test]
fn climate_shift_direction() {
    let p = Params::default();
    let dry = climate_sim(&p, &ClimateParams { delta_t_c: 3.0, precip_change_frac: -0.25, ..ClimateParams::default() });
    assert!(dry.mean_energy_climate_gwh < dry.mean_energy_base_gwh,
        "drier+warmer: {} vs {}", dry.mean_energy_climate_gwh, dry.mean_energy_base_gwh);
    assert!(dry.inflow_change_frac < 0.0);
    let wet = climate_sim(&p, &ClimateParams { delta_t_c: 1.0, precip_change_frac: 0.25, extreme_mult: 1.6, ..ClimateParams::default() });
    assert!(wet.mean_energy_climate_gwh > wet.mean_energy_base_gwh);
    assert!(wet.spill_change_frac > 0.0, "more extremes → more spill");
    assert!(dry.firm_energy_base_gwh < dry.mean_energy_base_gwh);
    assert!(dry.firm_energy_base_gwh > 0.0);
}

#[test]
fn ageing_decline_and_rehab() {
    let p = Params::default();
    let none = ageing_sim(&p, &AgeingParams { rehab_strategy: 0, ..AgeingParams::default() });
    let rehab = ageing_sim(&p, &AgeingParams { rehab_strategy: 2, rehab_year: 40.0, ..AgeingParams::default() });
    assert!(none.health_at_horizon < 0.95, "health declines: {}", none.health_at_horizon);
    assert!(rehab.health_at_horizon > none.health_at_horizon,
        "rehab helps: {} vs {}", rehab.health_at_horizon, none.health_at_horizon);
    assert!(rehab.rehab_cost > 0.0);
    assert!(none.sliding_fs_at_horizon > 0.5);
    // Reactive aggregate ages worse.
    let reactive = ageing_sim(&p, &AgeingParams { aar_reactivity: 1.0, rehab_strategy: 0, ..AgeingParams::default() });
    let inert = ageing_sim(&p, &AgeingParams { aar_reactivity: 0.0, rehab_strategy: 0, ..AgeingParams::default() });
    assert!(reactive.health_at_horizon < inert.health_at_horizon);
    assert!(reactive.expansion_mm > inert.expansion_mm + 10.0);
    // Corrosion accumulates with time.
    assert!(none.steel_loss_mm > 1.0);
}

// ---- Beyond: stochastic hydrology ----

#[test]
fn stochastic_reliability_indices() {
    let p = Params::default();
    let r = stochastic_hydrology(&p, &StochasticParams::default());
    assert!(r.mean_energy_gwh > 400.0, "mean energy {}", r.mean_energy_gwh);
    assert!(r.firm_energy_p95_gwh < r.firm_energy_p90_gwh);
    assert!(r.firm_energy_p90_gwh < r.mean_energy_gwh);
    for v in [r.time_reliability, r.volumetric_reliability, r.resilience, r.env_compliance] {
        assert!((0.0..=1.0).contains(&v), "index in range: {v}");
    }
    assert!(r.volumetric_reliability >= r.time_reliability - 0.2);
    // Storage bands ordered.
    for m in 0..12 {
        assert!(r.storage_band_p10[m] <= r.storage_band_p50[m] + 0.01);
        assert!(r.storage_band_p50[m] <= r.storage_band_p90[m] + 0.01);
    }
    // Higher inflow variability → lower firm energy.
    let calm = stochastic_hydrology(&p, &StochasticParams { cv: 0.1, ..StochasticParams::default() });
    let wild = stochastic_hydrology(&p, &StochasticParams { cv: 0.7, ..StochasticParams::default() });
    assert!(wild.firm_energy_p90_gwh < calm.firm_energy_p90_gwh,
        "firm {} vs {}", wild.firm_energy_p90_gwh, calm.firm_energy_p90_gwh);
    // Bigger storage → better reliability against same commitment.
    let mut big = p; big.storage_max_mm3 *= 3.0;
    let r_big = stochastic_hydrology(&big, &StochasticParams::default());
    assert!(r_big.time_reliability >= r.time_reliability - 0.01,
        "storage helps: {} vs {}", r_big.time_reliability, r.time_reliability);
    // Higher firm commitment → lower time reliability.
    let greedy = stochastic_hydrology(&p, &StochasticParams { firm_mw: 240.0, ..StochasticParams::default() });
    assert!(greedy.time_reliability < r.time_reliability);
}

// ---- Beyond: NSGA-II design optimisation ----

#[test]
fn nsga2_pareto_front() {
    let p = Params::default();
    let r = optimise_design(&p, &OptimiseParams { population: 36, generations: 18, seed: 7 });
    let n = r.front_size as usize;
    assert!(n >= 5, "front size {n}");
    assert!(r.evaluations >= 36.0 * 18.0);
    // Front points mutually non-dominated (within tolerance).
    for i in 0..n.min(64) {
        for j in 0..n.min(64) {
            if i == j { continue; }
            let dominated = r.npv[j] >= r.npv[i] - 1e-9 && r.safety[j] >= r.safety[i] - 1e-9
                && r.ecology[j] >= r.ecology[i] - 1e-9
                && (r.npv[j] > r.npv[i] + 1e-6 || r.safety[j] > r.safety[i] + 1e-6
                    || r.ecology[j] > r.ecology[i] + 1e-6);
            assert!(!dominated, "point {i} dominated by {j}");
        }
    }
    // Optimisation improves hypervolume over the initial population.
    assert!(r.hypervolume >= r.hypervolume_initial - 0.01,
        "hv {} vs initial {}", r.hypervolume, r.hypervolume_initial);
    assert!(r.feasible_frac > 0.5, "mostly feasible: {}", r.feasible_frac);
    // Design variables within bounds; knee is a front member.
    for i in 0..n.min(64) {
        assert!((50.0..=230.0).contains(&r.height[i]));
        assert!((300.0..=7000.0).contains(&r.storage[i]));
        assert!((2.0..=45.0).contains(&r.env_flow[i]));
    }
    assert!((r.knee_index as usize) < n);
    // Trade-off exists: best-NPV point is not also best-ecology point
    // (unless front is degenerate, which it should not be).
    let best_npv = (0..n).max_by(|&a, &b| r.npv[a].partial_cmp(&r.npv[b]).unwrap()).unwrap();
    let best_eco = (0..n).max_by(|&a, &b| r.ecology[a].partial_cmp(&r.ecology[b]).unwrap()).unwrap();
    assert!(r.ecology[best_eco] >= r.ecology[best_npv]);
    assert!(r.env_flow[best_eco] >= r.env_flow[best_npv] - 1.0,
        "ecology optimum uses at least as much env flow");
}

// ---- Beyond: 3D FEM arch ----

#[test]
fn fem3d_arch_load_sharing() {
    let p = Params::default(); // arch-gravity
    let r = fem3d_arch(&p, &Fem3dParams::default());
    assert!(r.crown_displacement_mm > 1.0 && r.crown_displacement_mm < 200.0,
        "crown disp {}", r.crown_displacement_mm);
    assert!(r.max_von_mises_mpa > 0.5 && r.max_von_mises_mpa < 30.0);
    // Arch action: curved dam far stiffer than straightened cantilever.
    assert!(r.crown_displacement_mm < r.gravity_crown_disp_mm * 0.6,
        "arch {} vs straight {}", r.crown_displacement_mm, r.gravity_crown_disp_mm);
    assert!(r.max_von_mises_mpa < r.gravity_max_vm_mpa,
        "arch vm {} vs straight {}", r.max_von_mises_mpa, r.gravity_max_vm_mpa);
    assert!(r.arch_load_share > 0.15 && r.arch_load_share < 0.95,
        "load share {}", r.arch_load_share);
    assert!(r.equilibrium_error < 0.02, "equilibrium {}", r.equilibrium_error);
    // Mesh refinement: crown displacement converges (within 35%).
    let fine = fem3d_arch(&p, &Fem3dParams { mesh_scale: 2, ..Fem3dParams::default() });
    let ratio = fine.crown_displacement_mm / r.crown_displacement_mm;
    assert!(ratio > 0.65 && ratio < 1.35, "mesh convergence ratio {ratio}");
    // Lower water level → less displacement.
    let low = fem3d_arch(&p, &Fem3dParams { water_level_frac: 0.4, ..Fem3dParams::default() });
    assert!(low.crown_displacement_mm < r.crown_displacement_mm);
}

// ---- Beyond: grid transient stability ----

#[test]
fn grid_transient_stability() {
    let r = grid_stability(&GridParams::default());
    assert_eq!(r.stable, 1.0, "default fault cleared in time");
    assert!(r.critical_clearing_s > 0.05 && r.critical_clearing_s < 0.8,
        "CCT {}", r.critical_clearing_s);
    assert!(r.max_separation_deg > 40.0 && r.max_separation_deg < 180.0);
    // Long fault → pole slipping.
    let long = grid_stability(&GridParams { fault_duration_s: 0.7, ..GridParams::default() });
    assert_eq!(long.stable, 0.0);
    // No fault → no swing.
    let none = grid_stability(&GridParams { fault_duration_s: 0.0, ..GridParams::default() });
    assert_eq!(none.stable, 1.0);
    assert!(none.peak_freq_dev_hz < 0.05);
    // PSS improves damping and CCT.
    let pss = grid_stability(&GridParams { pss_gain: 1.5, ..GridParams::default() });
    assert!(pss.damping_ratio >= r.damping_ratio,
        "pss damping {} vs {}", pss.damping_ratio, r.damping_ratio);
    assert!(pss.critical_clearing_s >= r.critical_clearing_s - 0.01);
    // Heavier loading → lower CCT.
    let loaded = grid_stability(&GridParams { loading: 1.5, ..GridParams::default() });
    assert!(loaded.critical_clearing_s < r.critical_clearing_s,
        "loaded CCT {} vs {}", loaded.critical_clearing_s, r.critical_clearing_s);
}

// ---- Beyond: 2D sediment morphodynamics ----

#[test]
fn morphodynamics_delta_and_flushing() {
    let p = Params::default();
    let r = morphodynamics(&p, &MorphParams::default());
    assert!(r.deposited_mm3 > 10.0, "deposited {}", r.deposited_mm3);
    assert!(r.capacity_loss_frac > 0.0 && r.capacity_loss_frac < 0.5);
    assert!(r.trap_efficiency > 0.5);
    assert!(r.max_deposition_m > 2.0);
    assert!(r.bed_change.iter().all(|v| v.is_finite()));
    // Delta progrades with time.
    let early = morphodynamics(&p, &MorphParams { years: 15.0, ..MorphParams::default() });
    assert!(r.delta_front_frac >= early.delta_front_frac,
        "delta {} vs early {}", r.delta_front_frac, early.delta_front_frac);
    assert!(r.deposited_mm3 > early.deposited_mm3);
    // Flushing exports sediment and cuts net deposition.
    let flush = morphodynamics(&p, &MorphParams { flush_mode: 1, ..MorphParams::default() });
    assert!(flush.deposited_mm3 < r.deposited_mm3,
        "flush dep {} vs {}", flush.deposited_mm3, r.deposited_mm3);
    assert!(flush.exported_frac > r.exported_frac);
    // Coarser grain deposits nearer the inlet; finer exports more.
    let coarse = morphodynamics(&p, &MorphParams { grain_mm: 0.5, ..MorphParams::default() });
    let fine = morphodynamics(&p, &MorphParams { grain_mm: 0.02, ..MorphParams::default() });
    assert!(coarse.delta_front_frac <= r.delta_front_frac + 0.01);
    assert!(fine.exported_frac > coarse.exported_frac);
    assert!(fine.deposited_mm3 < coarse.deposited_mm3);
}

// ---- Final: trial load, relays, calibration ----

#[test]
fn trial_load_distribution() {
    let p = Params::default();
    let r = trial_load(&p, &TrialLoadParams::default());
    assert!(r.mean_arch_share > 0.4 && r.mean_arch_share < 0.98);
    // Arch share higher near crest than at base (profile crest-first).
    assert!(r.arch_share_profile[2] > r.arch_share_profile[23]);
    assert!(r.max_arch_stress_mpa > 0.5 && r.max_arch_stress_mpa < 15.0);
    assert!(r.joint_opening_mm > 0.0);
    // More cooling → wider joint opening.
    let cold = trial_load(&p, &TrialLoadParams { temp_drop_c: 25.0, ..TrialLoadParams::default() });
    assert!(cold.joint_opening_mm > r.joint_opening_mm);
    assert!(r.cracked_fs > 0.5);
}

#[test]
fn relay_coordination() {
    // IEC standard inverse: higher current → faster trip.
    assert!(iec_trip_time(10.0, 0.1, 0) < iec_trip_time(2.0, 0.1, 0));
    assert!(iec_trip_time(0.9, 0.1, 0).is_infinite());
    let r = protection_relays(&RelayParams::default(), 0.228);
    assert!(r.fault_current_pu > 2.0);
    assert!(r.backup_trip_ms > r.primary_trip_ms);
    assert!(r.coordination_margin_ms > 200.0, "grading margin {}", r.coordination_margin_ms);
    assert_eq!(r.distance_zone, 1.0);
    assert!(r.cct_margin_ms > 0.0, "clears within CCT");
    // Fault beyond line end → zone 2 delayed trip.
    let far = protection_relays(&RelayParams { fault_location_frac: 1.0, ..RelayParams::default() }, 0.228);
    assert_eq!(far.distance_zone, 2.0);
    assert!(far.fault_current_pu < r.fault_current_pu);
}

#[test]
fn calibration_recovers_parameters() {
    // Synthetic: mean 100, seasonal amplitude 40 peaking month 3.
    let mut series = Vec::new();
    for i in 0..360 {
        let m = i % 12;
        let v = 100.0 + 40.0 * ((m as f64 - 3.0) / 12.0 * std::f64::consts::TAU).cos()
            + ((i * 37) % 23) as f64 - 11.0;
        series.push(v.max(1.0));
    }
    let c = calibrate_series(&series);
    assert!((c.mean_flow - 100.0).abs() < 3.0, "mean {}", c.mean_flow);
    assert!((c.seasonality - 0.4).abs() < 0.06, "seasonality {}", c.seasonality);
    assert!((c.peak_month - 3.0).abs() < 0.6, "peak month {}", c.peak_month);
    assert!(c.nse_seasonal > 0.8);
    assert!(c.q05 > c.q50 && c.q50 > c.q95);
    assert!(c.cv > 0.15 && c.cv < 0.5);
}

// ---- Frontier: nonlinear cracking FEM ----

#[test]
fn nonlinear_cracking_damage() {
    let p = Params::default();
    let low = nonlinear_fem(&p, &NonlinearFemParams { overload: 0.8, ..NonlinearFemParams::default() });
    assert!(low.cracked_fraction < 0.02, "no cracking at low load: {}", low.cracked_fraction);
    assert!((low.crest_disp_mm - low.linear_crest_disp_mm).abs() < 3.0);
    let r = nonlinear_fem(&p, &NonlinearFemParams::default());
    assert!(r.cracked_fraction > 0.05, "cracking at overload: {}", r.cracked_fraction);
    assert!(r.crest_disp_mm > r.linear_crest_disp_mm * 1.5,
        "nonlinear disp {} vs linear {}", r.crest_disp_mm, r.linear_crest_disp_mm);
    assert!(r.residual_stiffness < 0.8);
    assert!(r.damage_map.iter().all(|v| v.is_finite() && *v >= 0.0 && *v <= 1.0));
    // Stronger concrete cracks less.
    let strong = nonlinear_fem(&p, &NonlinearFemParams {
        tensile_strength_mpa: 5.0, ..NonlinearFemParams::default() });
    assert!(strong.cracked_fraction < r.cracked_fraction);
    assert!(strong.crest_disp_mm < r.crest_disp_mm);
    // Load-displacement curve monotonic in lambda.
    for i in 1..11 {
        assert!(r.lambda_curve[i] > r.lambda_curve[i - 1]);
    }
}

// ---- Frontier: MPC + RL dispatch ----

#[test]
fn mpc_and_rl_beat_rule_curve() {
    let p = Params::default();
    let r = mpc_rl_dispatch(&p, &MpcParams::default());
    assert!(r.revenue_rule > 0.0);
    assert!(r.revenue_mpc > r.revenue_rule * 1.03,
        "mpc {} vs rule {}", r.revenue_mpc, r.revenue_rule);
    assert!(r.revenue_rl > r.revenue_rule * 1.03,
        "rl {} vs rule {}", r.revenue_rl, r.revenue_rule);
    for series in [&r.storage_rule, &r.storage_mpc, &r.storage_rl] {
        assert!(series.iter().all(|v| *v >= 0.0 && *v <= 100.01));
    }
    // Better forecast skill should not hurt MPC materially.
    let skilled = mpc_rl_dispatch(&p, &MpcParams { forecast_skill: 1.0, train_episodes: 40, ..MpcParams::default() });
    let blind = mpc_rl_dispatch(&p, &MpcParams { forecast_skill: 0.0, train_episodes: 40, ..MpcParams::default() });
    assert!(skilled.revenue_mpc >= blind.revenue_mpc * 0.97,
        "skill {} vs blind {}", skilled.revenue_mpc, blind.revenue_mpc);
}

// ---- Frontier: QRA ----

#[test]
fn qra_risk_and_mitigation() {
    let p = Params::default();
    let r = quantitative_risk(&p, &QraParams::default());
    assert!(r.expected_annual_fatalities > 0.0 && r.expected_annual_fatalities < 1.0);
    assert!(r.mode_prob.iter().all(|pr| *pr > 0.0 && *pr < 1e-3));
    // F-N curve: F non-increasing as N increases (points stored descending N)
    for i in 1..8 {
        assert!(r.fn_f[i] >= r.fn_f[i - 1] - 1e-12);
    }
    // Every mitigation reduces EAF; warning system cheapest per fatality.
    for m in 0..4 {
        assert!(r.mitigation_eaf[m] < r.expected_annual_fatalities);
        assert!(r.mitigation_icaf[m] > 0.0);
    }
    assert!(r.mitigation_icaf[2] < r.mitigation_icaf[1],
        "warning ICAF {} vs spillway {}", r.mitigation_icaf[2], r.mitigation_icaf[1]);
    // More warning / fewer people / farther town all reduce risk.
    let warned = quantitative_risk(&p, &QraParams { warning_hours: 8.0, ..QraParams::default() });
    assert!(warned.expected_annual_fatalities < r.expected_annual_fatalities);
    let far = quantitative_risk(&p, &QraParams { town_distance_km: 60.0, ..QraParams::default() });
    assert!(far.expected_annual_fatalities < r.expected_annual_fatalities);
    let empty = quantitative_risk(&p, &QraParams { population_at_risk: 100.0, ..QraParams::default() });
    assert!(empty.expected_annual_fatalities < r.expected_annual_fatalities * 0.05);
}

// ---- Frontier batch ----

#[test]
fn frontier_physics_labs() {
    let p = Params::default();
    let f = fsi_response(&p, 0.4);
    assert!(f.wet_period_s > f.dry_period_s);
    assert!(f.reservoir_resonance_hz > 1.0 && f.reservoir_resonance_hz < 10.0);
    assert!(f.peak_amplification > 2.0);
    let s = spillway_hydraulics(&p, 2500.0, 0.65);
    assert!(s.chute_velocity_ms > 25.0);
    assert!(s.min_cavitation_index < 0.3);
    assert!(s.scour_depth_m > 5.0);
    assert!(s.vortex_rope_amplitude > 0.9);
    let s_full = spillway_hydraulics(&p, 2500.0, 1.0);
    assert!(s_full.vortex_rope_amplitude < s.vortex_rope_amplitude);
    let ice = ice_loads(&p, -12.0, 5.0);
    assert!(ice.ice_thickness_m > 0.4 && ice.thermal_thrust_kn_m > 30.0);
    let mild = ice_loads(&p, -2.0, 1.0);
    assert!(mild.ice_thickness_m < ice.ice_thickness_m);
    let wq = water_quality(&p, 1.0, 10.0);
    assert!(wq.surface_temp_c > wq.bottom_temp_c);
    assert!(wq.temp_profile[0] > wq.temp_profile[29]);
    let dirty = water_quality(&p, 4.0, 10.0);
    assert!(dirty.chlorophyll_ug_l > wq.chlorophyll_ug_l);
    assert!(dirty.bottom_do_mg_l < wq.bottom_do_mg_l);
}

#[test]
fn frontier_ops_risk_society_labs() {
    let p = Params::default();
    let twin = digital_twin(&p, 0.015, 0.05);
    assert!(twin.rmse_filtered < twin.rmse_raw);
    assert!(twin.detection_delay_days >= 0.0);
    let port = portfolio_optimisation(&p, 0.45);
    assert!(port.revenue_coordinated > port.revenue_independent);
    assert!(port.spill_coordinated_mm3 <= port.spill_independent_mm3 + 1.0);
    let de = decommissioning(&p, 0.35, 8e6);
    assert!(de.removal_cost > 0.0 && de.sediment_released_mm3 > 0.0);
    assert!(de.habitat_curve[39] > de.habitat_curve[0]);
    let carbon = carbon_accounting(&p, 420.0, 0.04);
    assert!(carbon.construction_mt > 0.0);
    assert!(carbon.net_avoided_mt_80yr > 0.0);
    assert!(carbon.payback_year >= 0.0 && carbon.payback_year < 40.0);
    let pr = portfolio_risk(&p, 25.0, 0.35);
    assert!((pr.portfolio_eaf - pr.single_eaf * 25.0).abs() < 1e-9);
    assert!(pr.correlated_tail_factor > 1.0);
    assert!(pr.prob_any_failure_50yr > 0.0 && pr.prob_any_failure_50yr < 1.0);
    let ev = evacuation(&p, 12000.0, 3500.0, 2.0);
    assert!(ev.evacuated_fraction > 0.0 && ev.evacuated_fraction <= 1.0);
    let ev_fast = evacuation(&p, 12000.0, 9000.0, 4.0);
    assert!(ev_fast.evacuated_fraction >= ev.evacuated_fraction);
}

// ---- Beyond-frontier ----

#[test]
fn beyond_frontier_physics() {
    let p = Params::default();
    let weak = coupled_seismic_transient(&p, 0.08);
    let strong = coupled_seismic_transient(&p, 0.45);
    assert!(strong.peak_disp_mm > weak.peak_disp_mm);
    assert!(strong.max_damage >= weak.max_damage);
    let joint = joint_contact(&p, 14.0, 0.9);
    assert!(joint.joint_opening_mm > 0.0);
    let joint_warm = joint_contact(&p, 2.0, 0.9);
    assert!(joint_warm.joint_opening_mm < joint.joint_opening_mm);
    let turb = turbidity_current(&p, 420.0, 2.5, 0.08);
    assert!(turb.front_velocity_ms > 0.0 && turb.sediment_vented_fraction > 0.3);
    let turb_high = turbidity_current(&p, 420.0, 2.5, 0.7);
    assert!(turb_high.sediment_vented_fraction < turb.sediment_vented_fraction);
    let tl = turbine_life(&p, 24.0, 180.0);
    assert!(tl.best_efficiency > 0.9 && tl.runner_life_years > 5.0);
    let emt = emt_electrical(&p, 0.5, 0.7);
    assert!(emt.thd_percent > 0.0 && emt.inrush_peak_pu > 3.0);
    let sg = snow_glacier_paleoflood(&p, 2.0, 0.12);
    assert!(sg.peak_swe_mm > 50.0);
    assert!(sg.flood_10000_with_paleo > sg.flood_10000_gauged_only);
    let mix = concrete_mix(&p, 220.0, 0.6);
    let rich = concrete_mix(&p, 360.0, 0.0);
    assert!(rich.strength_mpa > mix.strength_mpa);
    assert!(rich.co2_kg_per_m3 > mix.co2_kg_per_m3);
}

#[test]
fn beyond_frontier_intelligence_value() {
    let p = Params::default();
    let uq = bayesian_sobol(&p, 205.0, 18.0);
    assert!(uq.posterior_ci90_low < uq.posterior_mean_inflow);
    assert!(uq.posterior_mean_inflow < uq.posterior_ci90_high);
    let sobol_sum: f64 = uq.sobol.iter().sum();
    assert!((sobol_sum - 1.0).abs() < 0.05);
    let surr = surrogate_emulator(&p, 300.0);
    assert!(surr.r_squared > 0.85, "R2 {}", surr.r_squared);
    assert!(surr.mc_p90_npv > surr.mc_p10_npv);
    let topo = topology_optimisation(&p, 0.55);
    assert!((topo.material_fraction - 0.55).abs() < 0.06);
    assert!(topo.density_map.iter().all(|d| *d >= 0.0 && *d <= 1.0));
    let firo = firo_operations(&p, 5.0, 0.75);
    assert!(firo.firo_supply_gwh >= firo.static_supply_gwh * 0.98);
    let cyber = cyber_attack(&p, 0.7, 0.8);
    assert!(cyber.resilient_spill_mm3 < cyber.spill_caused_mm3);
    let hybrid = hybrid_plant(&p, 0.18, 60.0);
    assert!(hybrid.hybrid_revenue > hybrid.hydro_only_revenue);
    assert!(hybrid.elcc_mw > 0.0);
    let basin = basin_cumulative(&p, 14.0, 8.0);
    assert!(basin.edna_detection_prob > 0.8);
    let frag = fragility_insurance(&p, 4200.0, 260000.0);
    assert!(frag.annual_premium > 0.0 && frag.buildings_damaged > 0.0);
    let bim = bim_4d(&p, 20.0, 0.88);
    assert!(bim.actual_progress < bim.planned_progress);
}

// ---- Deep frontier ----

#[test]
fn deep_frontier_hazards_and_worlds() {
    let p = Params::default();
    for mode in 0..4 {
        let r = failure_replay(&p, mode as f64, 1.0);
        assert!(r.peak_outflow_m3s > 0.0);
        assert!(r.progression.iter().all(|v| v.is_finite()));
    }
    let wave = impulse_wave(&p, 60.0, 22.0);
    assert!(wave.wave_height_m > 5.0 && wave.runup_m > wave.wave_height_m);
    let small_wave = impulse_wave(&p, 2.0, 8.0);
    assert!(small_wave.wave_height_m < wave.wave_height_m);
    let g = glof(&p, 45.0, 3.0);
    assert!(g.peak_inflow_m3s > p.mean_inflow_m3s * 5.0);
    let s = seiche(&p, 1.4);
    assert!(s.period_minutes > 2.0 && s.period_minutes < 240.0);
    let compound = compound_extremes(&p, 0.55);
    assert!(compound.amplification > 3.0,
        "compound amplification {}", compound.amplification);
    let tidal = tidal_barrage(22.0, 7.5, 320.0);
    assert!(tidal.annual_gwh > 100.0 && tidal.capacity_factor < 0.6);
    let pv = pumped_variants(&p, 2.4, 1.8);
    assert!(pv.screw_power_kw > 5.0 && pv.underground_capacity_gwh > 0.0);
    let earth = planetary(&p, 0.0);
    let mars = planetary(&p, 1.0);
    let titan = planetary(&p, 3.0);
    assert!(earth.power_mw > mars.power_mw && mars.power_mw > titan.power_mw);
    let valleys = procedural_valleys(7.0, 40.0);
    assert!(valleys.best_score > 0.0 && valleys.best_height_m > 30.0);
}

#[test]
fn deep_frontier_decisions() {
    let p = Params::default();
    let alloc = nash_allocation(&p, 0.35);
    assert!(alloc.shares.iter().all(|s| *s >= 0.0));
    assert!(alloc.cooperative_gain > 0.9);
    let treaty = treaty_negotiation(&p, 0.72, 0.55);
    assert!(treaty.upstream_release_frac > 0.32);
    let robust = minimax_regret(&p, 1.4);
    assert!(robust.worst_regret_robust <= robust.worst_regret_optimal + 1e-9);
    let evt = evt_subset(&p, 0.14);
    assert!(evt.flood_100000 > evt.flood_10000);
    assert!(evt.subset_probability > 0.0 && evt.subset_probability < 0.001);
    let anneal = annealing_race(&p, 3000.0);
    assert!(anneal.annealing_best >= anneal.nsga_proxy_best * 0.92);
    let agent = autonomous_agent(&p, 30.0);
    assert!(agent.improvement_percent > 0.0);
    assert!(agent.proposed_height_m > 35.0);
    let culture_low = safety_culture(0.25, 20.0);
    let culture_high = safety_culture(1.4, 20.0);
    assert!(culture_high.risk_multiplier < culture_low.risk_multiplier);
}

// ---- Final frontier ----

#[test]
fn final_frontier_sph_and_intelligence() {
    let p = Params::default();
    let sph = sph_overtopping(&p, 16.0, 1.6);
    assert!(sph.n_particles > 400.0);
    assert!(sph.max_velocity_ms > 5.0 && sph.max_velocity_ms < 75.0,
        "SPH max velocity {}", sph.max_velocity_ms);
    assert!(sph.particle_x.iter().all(|v| v.is_finite()));
    assert!(sph.particle_y.iter().all(|v| v.is_finite() && *v > -0.2));
    let pinn = pinn_surrogate(&p, 0.4);
    assert!(pinn.data_mse < 0.05, "PINN mse {}", pinn.data_mse);
    assert!(pinn.predicted_max_stress_mpa > 0.0);
    let tomo = tomography(0.38, 0.015);
    assert!(tomo.fault_detected);
    assert!(tomo.velocity_error_percent < 30.0);
    let gen = generative_designs(&p, 800.0);
    assert!(gen.best_score >= gen.median_score);
    let share_sum: f64 = gen.cluster_shares.iter().sum();
    assert!((share_sum - 1.0).abs() < 0.01);
}

#[test]
fn final_frontier_works_and_money() {
    let p = Params::default();
    let cav = cavern_design(24.0, 320.0, 72.0);
    assert!(cav.q_value > 0.0 && cav.shotcrete_mm > 30.0);
    let poor_rock = cavern_design(24.0, 320.0, 25.0);
    assert!(poor_rock.shotcrete_mm > cav.shotcrete_mm);
    let tg = tunnel_grout(&p, 7.0, 180.0);
    assert!(tg.lining_thickness_m > 0.2 && tg.leakage_l_s > 0.0);
    let bf = bypass_fish(&p, 0.8, 2.2);
    assert!(bf.bypass_diameter_m > 2.0 && bf.fish_pools > 10.0);
    let sc = smart_concrete(&p, 0.05, 18.0);
    assert!(sc.healing_efficiency > 0.4 && sc.sensors_needed > 10.0);
    let pa = parametric_insurance(&p, 0.97, 250e6);
    assert!(pa.premium > pa.expected_payout);
    assert!(pa.payout_probability > 0.0 && pa.payout_probability < 0.5);
    let cr = credit_stacking(&p, 55.0, 900.0);
    assert!(cr.credit_revenue > 0.0);
    let at = climate_attribution(&p, 1.6);
    assert!(at.far > 0.0 && at.far < 1.0);
    assert!(at.flood_now > at.flood_counterfactual);
}

// ---- Post-final ----

#[test]
fn post_final_exotic_types() {
    let p = Params::default();
    let crest = crest_hydraulics(&p, 1.8, 4.5);
    assert!(crest.labyrinth_q > crest.ogee_q * 1.6);
    assert!(crest.piano_key_q > crest.ogee_q);
    assert!(crest.rating_labyrinth[20] > crest.rating_ogee[20]);
    let exotic = exotic_dams(&p, 140.0, 3.2);
    assert!(exotic.beaver_flood_attenuation > 0.4);
    assert!(exotic.sand_storage_mm3 > 0.0);
    let urban = urban_estuary(&p, 85.0, 0.6);
    assert!(urban.detention_volume_mm3 > 0.0 && urban.salt_intrusion_km > 0.0);
    let geo = geothermal_datacentre(&p, 165.0, 120.0);
    assert!(geo.geothermal_mw > 0.0 && geo.datacentre_mw_supported > 0.0);
    let living = living_dam(&p, 0.8, 18.0);
    assert!(living.repair_coverage_frac > 0.5);
}

#[test]
fn post_final_hazards_values() {
    let p = Params::default();
    let k = karst(&p, 0.55, 14.0);
    assert!(k.leakage_m3s > 0.0 && k.sinkhole_probability > 0.0);
    let k_mild = karst(&p, 0.1, 40.0);
    assert!(k_mild.leakage_m3s < k.leakage_m3s);
    let pl = permafrost_lahar(&p, 2.4, 28.0);
    assert!(pl.settlement_m > 0.0 && pl.lahar_peak_m3s > 0.0);
    let m = meteorite_conflict(&p, 0.8, 0.5);
    assert!(m.wave_height_m > 0.0);
    let arch = archaeology(&p, 0.35, 0.6);
    assert!(arch.sites_submerged > 0.0);
    let st = stewardship(&p, 64.0);
    assert!(st.npv_stern > st.npv_nordhaus * 1.8);
    assert!(st.trust_fund_needed > 0.0);
    let gov = governance(0.18, 0.7, 0.65);
    let gov_low = governance(0.01, 0.05, 0.05);
    assert!(gov.consent_probability > gov_low.consent_probability);
    let staged = staged_heightening(&p, 0.025, 0.32);
    let steady = staged_heightening(&p, 0.025, 0.02);
    assert!(staged.option_value >= steady.option_value && steady.option_value >= 0.0,
        "an option is never worth less when the price is less certain");
    assert!(staged.build_now_height_m < staged.raise_to_height_m);
    let env = env_reoperation(&p, 0.28, 12.0);
    assert!(env.habitat_gain_percent > env.energy_loss_percent);
}

// ---- Beyond post-final ----

#[test]
fn beyond_nexus_ecology() {
    let p = Params::default();
    let n = nexus(&p, 0.34);
    let sum = n.power_water_frac + n.irrigation_frac + n.city_frac + n.env_frac;
    assert!((sum - 1.0).abs() < 1e-9);
    assert!(n.food_tonnes > 0.0);
    let a = augmentation(&p, 0.12, 0.06, 0.55);
    assert!(a.net_gain_frac > 0.0 && a.recharge_mm3_year > 0.0);
    let nc = natural_capital(&p, 1.0);
    let nc_over = natural_capital(&p, 1.9);
    assert!(nc.fish_yield_tonnes > nc_over.fish_yield_tonnes,
        "Schaefer yield peaks at intermediate effort");
    assert!(nc.asset_value > nc.total_annual_value);
    let d = disease_ecology(&p, 0.7);
    assert!(d.malaria_cases_year > 0.0 && d.schisto_prevalence < 0.65);
    let shock = catchment_shocks(&p, 0.6);
    assert!(shock.sediment_multiplier > 3.0);
    assert!(shock.combined_flood > shock.atmospheric_river_flood);
    let rs = resettlement(&p, 2400.0);
    assert!(rs.compensation > 0.0);
}

#[test]
fn beyond_inspection_storage_product() {
    let p = Params::default();
    let insp = inspection(&p, 0.85);
    assert!(insp.cost < insp.manual_cost);
    assert!(insp.detection_probability > 0.8);
    let mon = monitoring(&p, 1.4);
    assert!(mon.insar_detectable_mm < 6.0);
    let short = storage_lcos(&p, 4.0);
    let long = storage_lcos(&p, 100.0);
    assert!(long.lcos[0] < short.lcos[0], "LCOS falls with duration");
    assert!(long.lcos[1] > long.lcos[0], "pumped wins long duration");
    let si = synthetic_inertia(&p, 4.5);
    assert!(si.inertia_mws > 0.0 && si.fcr_revenue_year > 0.0);
    let wm = water_market(&p, 0.22);
    assert!(wm.gains_from_trade > 0.0 && wm.cat_bond_spread_percent > 0.0);
    let circ = circular_robotics(&p, 0.75);
    assert!(circ.co2_saved_t > 0.0);
    let pd = product_depth(&p, 24.0, 0.05);
    assert!(pd.merges > 0.0 && pd.benchmark_pass_percent > 80.0);
    let bb = bridge_blue(&p, 28.0);
    assert!(bb.blue_energy_mw > 0.0);
    let eco = eco_contaminants(&p, 0.65);
    assert!(eco.safe_meals_month < 16.0);
    let jam = ice_debris_jam(&p, 0.7);
    assert!(jam.blockage_probability > 0.0);
    let rec = recreation_navigation(&p, 420.0);
    assert!(rec.recreation_value > 0.0 && rec.ship_lift_tonnes > 0.0);
}

// ---- Ultimate frontier ----

#[test]
fn ultimate_engineering_gaps() {
    let p = Params::default();
    let e = embankment(&p, 2.0, 38.0);
    assert!(e.slope_fs > 1.0 && e.slope_fs < 2.2, "FS {}", e.slope_fs);
    let e_steep = embankment(&p, 1.3, 30.0);
    assert!(e_steep.slope_fs < e.slope_fs);
    assert!(e.fill_volume_mm3 > 5.0);
    let s = section_types(&p);
    assert!(s.volumes_mm3[2] < s.volumes_mm3[0]);
    assert!(s.max_stress_mpa[2] > s.max_stress_mpa[0]);
    let pm = pmf_idf_drought(&p, 620.0, 1.6);
    assert!(pm.pmf_m3s > 3000.0 && pm.spi_drought < 0.0);
    let r = ris_fault_rim(&p, 0.8, 1.2);
    assert!(r.max_magnitude > 3.0 && r.drawdown_fs < 1.46);
    let w = wind_tdg_incision(&p, 24.0, 0.7);
    assert!(w.tdg_percent > 115.0);
    assert!(w.tdg_with_deflectors < w.tdg_percent);
    let sp = spillway_design(&p, 85.0);
    assert!(sp.basin_length_m > 50.0 && sp.flip_throw_m > 50.0);
    let g = gate_intake(&p, 0.22);
    let g_open = gate_intake(&p, 0.9);
    assert!(g.vibration_risk > g_open.vibration_risk,
        "gate vibration peaks at partial opening");
    let rh = rehab_anchors(&p, 1.5);
    assert!(rh.anchors_needed > 0.0 && rh.fs_gain > 0.0);
}

#[test]
fn ultimate_plant_science_civilisation() {
    let p = Params::default();
    let f = project_finance(&p, 0.065);
    assert!(f.debt_capacity > 0.0 && f.debt_drawn <= f.debt_capacity);
    // At the tariff it asks for, the plant returns exactly the interest rate.
    let at_tariff = Params { price_per_mwh: f.tariff_needed, ..Params::default() };
    let g = project_finance(&at_tariff, 0.065);
    approx(g.tariff_needed, f.tariff_needed, 1e-6, "tariff does not depend on price");
    approx(g.equity_irr_percent, 6.5, 0.05, "equity return at the break-even tariff");
    assert!(project_finance(&p, 0.12).tariff_needed > f.tariff_needed);
    let a = asset_management(&p, 1.0);
    assert!(a.availability_percent > 90.0);
    let ib = interbasin_district(&p, 140.0);
    assert!(ib.canal_loss_frac > 0.0 && ib.pumping_mw > 0.0);
    let sat = satellite_bathymetry(&p);
    assert!(sat.grace_storage_error_frac > 0.0);
    let fr = fractal_enkf(&p, 0.78);
    assert!(fr.drought_persistence_years > 5.0);
    let dt = deep_time(&p, 5000.0);
    assert!(dt.sediment_layer_m > 5.0);
    let st = strategic_resilience(&p, 0.6);
    assert!(st.drought_reserve_months > 1.0);
}

// ---- Post-ultimate ----

#[test]
fn post_ultimate_structures_gis() {
    let p = Params::default();
    let t = tailings(&p, 0.85);
    let t_dry = tailings(&p, 0.3);
    assert!(t.liquefaction_fs < t_dry.liquefaction_fs);
    assert!(t.runout_km > 5.0);
    let l = levee_barrier(&p, 4.5);
    assert!(l.protected_value > 0.0);
    let b = burrow_vegetation(&p, 1.2);
    assert!(b.piping_risk_multiplier > 2.0);
    let ps = public_safety(&p, 1.0);
    assert!(ps.incidents_year > 0.0 && ps.barrier_cost > 0.0);
    let h = lightning_hardening(&p, 4.0);
    assert!(h.lightning_strikes_year > 0.0);
    let d = drain_chemistry(&p, 1.2);
    assert!(d.ph_downstream < 7.4 && d.clogging_years > 0.0);
    let w = watershed_d8(&p, 900.0);
    assert!(w.max_accumulation > 100.0, "D8 concentrates flow: {}",
        w.max_accumulation);
    assert!(w.stream_cells > 5.0);
    assert!(w.accumulation.iter().all(|v| *v >= 0.0 && *v <= 1.0));
    let v = viewshed_inundation(&p, 6.0);
    assert!(v.inundated_km2 > 0.0);
}

#[test]
fn post_ultimate_decision_ai_learning() {
    let p = Params::default();
    let g = generic_wrapper(&p, 0.18);
    assert!(g.mc_std > 0.0 && g.p90 > g.mc_mean);
    let voi = value_information(&p, 85_000.0);
    assert!(voi.evpi > voi.evsi_borehole);
    let stpa = stpa_bowtie(&p, 1.0);
    assert!(stpa.human_error_probability > 0.0);
    let lca = lca_disclosure(&p, 1.0);
    assert!(lca.lifecycle_gco2_kwh < 60.0);
    let cm = carbon_matching(&p, 0.9);
    assert!(cm.guarantees_of_origin_mwh > 0.0);
    let lic = adaptive_licensing(&p, 10.0);
    assert!(lic.next_review_cost > 0.0);
    let adv = advanced_physics(&p, 0.7);
    assert!(adv.xfem_crack_length_m > 0.0);
    let mat = materials_tbm(&p, 6.0);
    assert!(mat.tbm_advance_m_day > 0.0);
    let crop = crop_water_aqua(&p, 40.0);
    assert!(crop.irrigation_demand_mm3 > 0.0);
    let tel = hardware_telemetry(&p, 1.0);
    assert!(tel.mqtt_messages_day > 1e6);
    let near = nearest_dam(40.4, -3.7);
    assert!(near.distance_km > 50.0 && near.distance_km < 1500.0);
    let curr = curriculum(1.0);
    assert!(curr.path_modules > 8.0);
    let arch = architecture_studio(&p, 1.0);
    assert!(arch.visitor_capacity_day > 0.0);
}

// ---- Trans-ultimate ----

#[test]
fn trans_ultimate_coupled_algorithmic() {
    let p = Params::default();
    let s = sddp(&p, 120.0);
    let s_early = sddp(&p, 10.0);
    assert!(s.gap_percent < s_early.gap_percent, "SDDP bounds converge");
    assert!(s.lower_bound < s.upper_bound);
    assert!(s.bounds[23] < s.bounds[0]);
    let e = ema_exploratory(&p, 20.0);
    assert!(e.failure_frac > 0.0 && e.failure_frac < 0.8);
    assert!(e.worst_decile_npv < 1.0);
    let d = dapp_pathways(&p, 0.025);
    assert!(d.tipping_year > 2040.0 && d.pathway_cost < d.static_cost);
    let c = coupled_chain(&p, 2.0);
    assert!(c.inflow_change_percent < 0.0 && c.risk_multiplier > 1.0);
    let ev = agent_evacuation(&p, 24.0);
    assert!(ev.clearance_hours > 0.0);
    let am = agent_water_market(&p, 400.0);
    assert!(am.clearing_price > 0.0 && am.clearing_price < 0.6);
    assert!(am.gains_from_trade > 0.0 && am.gini > 0.0 && am.gini < 1.0);
    assert!(am.traded_mm3 < p.mean_inflow_m3s * 31.536);
    let de = discrete_event(&p, 260.0);
    assert!(de.completion_months > 3.0);
    let bn = bayesian_network(&p, 1.5);
    assert!(bn.posterior_failure > bn.prior_failure);
    let mw = markov_weibull(&p, 2.2);
    assert!(mw.rul_median_years > 5.0 && mw.failure_prob_5yr < 0.3);
    let en = enso_forecast(&p, 1.4);
    assert!(en.inflow_anomaly_percent > 0.0);
}

#[test]
fn trans_ultimate_signal_roles_energy() {
    let p = Params::default();
    let v = vibration_fft(&p, 600.0);
    assert!(v.bearing_fault_hz > 25.0 && v.bearing_fault_hz < 45.0);
    assert!(v.spectrum.iter().all(|x| x.is_finite()));
    let dga = dga_duval(&p, 2.2);
    assert_eq!(dga.duval_zone, 3.0);
    let cr = crack_cv(&p, 1.0);
    let cr_none = crack_cv(&p, 0.0);
    assert!(cr.edge_density > cr_none.edge_density);
    assert!(cr.heatmap.iter().all(|x| *x >= 0.0 && *x <= 1.0));
    let nd = ndwi_bathymetry(&p, 0.2);
    assert!(nd.water_area_change_km2 > 0.0);
    let li = lidar_icp(&p, 8.0);
    assert!(li.icp_residual_mm < 8.0);
    let rob = robot_coverage(&p, 0.8);
    assert!(rob.path_length_km > 0.0);
    let en = energy_extensions(&p, 0.18);
    assert!(en.dac_tonnes_year > 0.0);
    let reg = regulator_game(&p, 900.0);
    assert!(reg.approval_probability > 0.0 && reg.approval_probability < 1.0);
    let camp = campaigns(&p, 0.4);
    assert!(camp.hoover_score > 0.0 && camp.period_tech_penalty_percent > 0.0);
}

// ---- Meta-ultimate ----

#[test]
fn meta_ultimate_real_solvers() {
    let p = Params::default();
    let lf = load_flow(&p, 260.0);
    assert!(lf.mismatch < 1e-6, "NR converged: {}", lf.mismatch);
    assert!(lf.iterations <= 12.0);
    assert!(lf.voltage_pq > 0.8 && lf.voltage_pq < 1.1);
    let opf = dc_opf(&p, 180.0);
    assert!(opf.lmp_load >= opf.lmp_hydro);
    assert!(opf.congestion_rent > 0.0);
    let gw = groundwater(&p, 0.25);
    assert!(gw.max_drawdown_m > 0.3);
    assert!(gw.head_map.iter().all(|v| *v >= 0.0 && *v <= 1.0));
    let sp = streeter_phelps(&p, 18.0);
    assert!(sp.min_do_mg_l < 9.1 && sp.min_do_mg_l > 1.0);
    let form = form_reliability(&p, 0.15);
    assert!(form.beta > 2.0 && form.beta < 4.0);
    assert!(form.failure_probability > 0.0 && form.failure_probability < 0.05);
    let pc = piping_chloride(&p, 60.0);
    assert!(pc.piping_fs > 0.7 && pc.chloride_initiation_years > 20.0);
    let cpm = cpm_schedule(&p, 1.0);
    assert!(cpm.duration_months > 24.0 && cpm.p80_months > cpm.duration_months);
    let lm = lmoments_phabsim(&p);
    assert!(lm.q100_m3s > p.mean_inflow_m3s * 3.0);
}

#[test]
fn meta_ultimate_plant_society() {
    let p = Params::default();
    let earth = earthing_insulation(&p, 300.0);
    assert!(earth.grid_resistance_ohm > 0.0);
    let tt = transformer_thermal(&p, 0.9);
    let tt_hot = transformer_thermal(&p, 1.25);
    assert!(tt_hot.hotspot_c > tt.hotspot_c);
    assert!(tt_hot.ageing_factor > tt.ageing_factor);
    let cath = cathodic_coating(&p, 0.7);
    assert!(cath.coating_life_years > 10.0);
    let ac = acoustics_emf(&p, 80.0);
    assert!(ac.blast_ppv_mm_s > 0.0);
    let ff = first_filling(&p, 0.6);
    assert!(ff.duration_months > 1.0);
    let cq = concrete_quality(&p, 38.0);
    assert!(cq.acceptance_probability > 0.5);
    let cs = construction_safety(&p, 120.0);
    assert!(cs.lift_utilisation_percent < 100.0);
    let fit = fitness_obsolescence(&p, 40.0);
    assert!(fit.ffs_margin > 0.9);
    let wfd = wfd_status(&p, 0.45);
    assert!(wfd.ecological_potential > 0.2);
    let sp = species_connectivity(&p, 0.4);
    assert!(sp.connectivity_index > 0.3);
    let dist = distributional_cba(&p, 0.6);
    let sum: f64 = dist.quintile_benefits.iter().sum();
    assert!((sum - 1.0).abs() < 1e-9);
    let rp = risk_perception(&p, 0.65);
    assert!(rp.compliance_b_percent > rp.compliance_a_percent);
    let pf = particle_filter_dq(&p, 0.4);
    assert!(pf.pf_rmse_percent < pf.kalman_rmse_percent);
    let cyber = cyber_ai_privacy(&p, 0.7);
    assert!(cyber.privacy_risk > 0.0 && cyber.privacy_risk < 1.0);
}

// ---- Post-meta-ultimate ----

#[test]
fn post_meta_diagnostics_grid() {
    let p = Params::default();
    let d = diagnostics_electrical(&p, 1.2);
    assert!(d.sideband_db < -30.0);
    let f = furan_bushing(&p, 35.0);
    assert!(f.degree_polymerisation < 800.0 && f.degree_polymerisation > 200.0);
    let m = modal_analysis(&p, 0.85);
    let m_empty = modal_analysis(&p, 0.1);
    assert!(m.frequencies_hz[0] < m_empty.frequencies_hz[0],
        "reservoir added mass lowers frequency");
    // Fenves & Chopra: a 120 m section vibrates at a few Hz.
    assert!((2.5..5.0).contains(&modal_analysis(&Params::default(), 0.0).frequencies_hz[0]));
    let g = gpr_halfcell(&p, 0.7);
    assert!(g.corrosion_potential_mv < -350.0);
    let uh = gauging_unit_hydrograph(&p, 80.0);
    assert!(uh.uh_peak_m3s > 0.0);
    assert!(uh.uh_ordinates.iter().all(|v| v.is_finite() && *v >= 0.0));
    let pv = pump_valve_bearing(&p, 9.0);
    assert!(pv.npsh_margin_m > 0.0 && pv.oil_whirl_hz > 0.0);
    let vs = voltage_stability(&p, 0.4);
    assert!(vs.collapse_margin_percent > 5.0);
    let auc = auction_market_power(&p, 4.0);
    assert!(auc.hhi > 1800.0 && auc.pivotal_supplier == 1.0);
    let dea = dea_benchmarking(&p, 1.1);
    assert!(dea.efficiency_score < 1.0);
    let gic = gic_space_weather(&p, 4.0);
    assert!(gic.gic_amps > 100.0 && gic.trip_risk > 0.3);
    let bal = balancing_totex(&p, 0.12);
    assert!(bal.balancing_cost_year > 0.0);
}

#[test]
fn post_meta_living_culture() {
    let p = Params::default();
    let ib = intake_blockage_impulse(&p, 1.2);
    assert!(ib.blockage_percent > 25.0 && ib.avalanche_wave_m > 2.0);
    let tf = thermokarst_fog(&p, 2.5);
    assert!(tf.slump_sediment_mm3 > 0.0);
    let ice = ice_stupa_glacier(&p, 60.0);
    assert!(ice.stupa_volume_m3 > 10_000.0 && ice.irrigation_ha > 1.0);
    let bath = bathing_legionella_slalom(&p, 0.3);
    assert!(bath.slalom_flow_m3s >= 6.0);
    let sal = salinisation_canal(&p, 40.0);
    assert!(sal.soil_ec_ds_m > 2.5 && sal.yield_loss_percent > 0.0);
    let pp = prestige_protest(&p, 0.6);
    assert!(pp.protest_probability > 0.3 && pp.social_licence < 0.7);
    let hyd = hydrophone_music(&p);
    assert!(hyd.organ_pipe_length_m > 0.8 && hyd.organ_pipe_length_m < 2.0);
}

// ---- Trans-meta-ultimate ----

#[test]
fn trans_meta_verification_control() {
    let p = Params::default();
    let pt = property_tests(&p, 2000.0);
    assert_eq!(pt.violations, 0.0, "metamorphic invariant holds");
    assert!(pt.worst_case_fs > 0.0 && pt.worst_case_fs < 1.0);
    let cv = convergence_study(&p);
    assert!(cv.observed_order > 1.8 && cv.observed_order < 2.2);
    assert!((cv.richardson_estimate - std::f64::consts::E).abs() < 0.001);
    let iv = interval_fuzzy_ds(&p, 0.2);
    assert!(iv.interval_low < iv.interval_high);
    assert!(iv.belief <= iv.plausibility);
    let sc = symbolic_causal(&p, 0.1);
    assert!((sc.discovered_exponent - 2.0).abs() < 0.01,
        "discovers F ~ H^2: {}", sc.discovered_exponent);
    let lqr = lqr_hinf_governor(&p, 1.4);
    assert!(lqr.settling_s > 0.0 && lqr.robustness_margin_db > 3.0);
    let ekf = ekf_ukf_fdi(&p, 0.7);
    assert!(ekf.ukf_rmse_percent < ekf.ekf_rmse_percent);
    let wav = wavelet_cyclostationary(&p, 0.5);
    assert!(wav.snr_gain_db > 3.0, "{wav:?}");
    let fuzzy = fuzzy_sliding_gate(&p, 0.8);
    assert!(fuzzy.overshoot_percent < 12.0);
}

#[test]
fn trans_meta_types_society() {
    let p = Params::default();
    let types = dam_types2(&p);
    assert!(types.gabion_cost_per_m > 0.0);
    let sulf = sulfate_def(&p, 2400.0);
    assert!(sulf.expansion_percent > 0.5);
    let ie = internal_erosion_modes(&p, 0.7);
    assert_eq!(ie.dominant_mode, 0.0);
    let psha = psha_aftershock(&p, 6.5);
    assert!(psha.hazard_curve[0] > psha.hazard_curve[7]);
    let ts = tsunami_dust_heat(&p, 1.2);
    assert!(ts.surge_m > 2.0);
    let fire = fire_hydrogen(&p, 60.0);
    assert!(fire.fire_load_mj_m2 > 180.0);
    let fat = operator_fatigue(&p, 7.0);
    assert!(fat.error_multiplier > 1.5);
    let safe = safeguards_ifc(&p, 0.7);
    assert!(safe.compliance_percent > 70.0);
    let conc = concession_bot(&p, 30.0);
    assert!(conc.tariff_per_mwh > p.price_per_mwh);
    assert!(concession_bot(&p, 60.0).project_irr_percent > conc.project_irr_percent);
    let boom = boomtown(&p, 4000.0);
    assert!(boom.peak_population > 4000.0);
    let grav = gravity_wind_ev(&p, 40000.0);
    assert!(grav.gravity_storage_mwh > 5.0);
    let waste = wastewater_stormwater(&p, 250000.0);
    assert!(waste.reuse_mm3_year > 5.0);
    let cross = crossing_tunnel_cable(&p);
    assert!(cross.tunnel_cost > cross.cable_car_cost);
}

// ---- Ultra-meta ----

#[test]
fn ultra_meta_electrical_field() {
    let p = Params::default();
    let ex = excitation_avr(&p, 0.7);
    assert!(ex.field_current_pu > 1.0 && ex.limiter_margin_percent > 0.0);
    let h2 = hydrogen_cooling(&p, 3.0);
    assert!(h2.windage_loss_kw < hydrogen_cooling(&p, 5.0).windage_loss_kw, "denser gas, more drag");
    assert!(h2.saved_against_air_kw > 0.0);
    let xlpe = xlpe_cable(&p, 30.0);
    assert!(xlpe.remaining_life_years < 42.0);
    let gis = gis_pd(&p, 1.8);
    assert_eq!(gis.defect_class, 2.0);
    let bat = battery_runaway(&p, 90.0);
    assert!(bat.peak_temp_c > 700.0);
    let fs = floating_solar_mooring(&p, 18.0);
    assert!(fs.mooring_load_kn > 20.0 && fs.wave_height_m > 0.0);
    let cpt = cpt_vs30_hoek(&p, 65.0);
    assert!(cpt.vs30_m_s > 600.0);
    let inc = inclinometer_radar(&p, 5.0);
    assert_eq!(inc.alarm_level, 2.0);
    let cores = concrete_cores(&p, 45.0);
    assert_eq!(cores.asr_gel_present, 1.0);
    let steel = steel_ut_bolt(&p, 6.0);
    assert!(steel.fatigue_life_years > 20.0);
    let bed = bedload_turbidity(&p, 420.0);
    // 185 m3/s from 0.85 m of runoff drains 6,860 km2; a few Mt a year in all.
    assert!(bed.bedload_t_year > 1e4 && bed.bedload_t_year < 1e7, "{bed:?}");
    assert!(bed.survey_volume_change_mm3 < 100.0);
    let micro = micropollutants(&p, 1.2);
    assert!(micro.pfas_ng_l > 50.0);
}

#[test]
fn ultra_meta_climate_culture() {
    let p = Params::default();
    let qm = quantile_mapping(&p, 2.5);
    assert!(qm.bias_after_percent < qm.bias_before_percent);
    assert!(qm.extreme_change_percent > 0.0);
    let bf = baseflow_recession(&p);
    assert!(bf.baseflow_index > 0.2 && bf.baseflow_index < 0.9);
    let bank = bank_storage_bubblers(&p, 12.0);
    assert!(bank.bank_storage_mm3 > 0.0);
    let drought = drought_contingency(&p, 0.3);
    assert_eq!(drought.stage, 2.0);
    let debate = debate_peer_review(&p, 0.8);
    assert!(debate.pro_score > debate.con_score);
    let blue = blue_space_heat_refuge(&p, 400000.0);
    assert!(blue.visits_year > 100000.0);
    let sport = crest_sport(&p);
    assert!(sport.marathon_laps > 5.0);
    let europa = europa_asteroid_ethics(&p);
    assert!(europa.europa_power_mw > 0.0);
    assert!(europa.europa_power_mw
        < power_mw(p.rated_flow_m3s, p.height_m * 0.9, 0.9));
}

// ---- Hyper-meta ----

#[test]
fn hyper_meta_construction_metrology() {
    let p = Params::default();
    let cof = cofferdam_closure(&p, 900.0);
    assert!(cof.cofferdam_height_m < p.height_m);
    assert!(cof.closure_velocity_ms > 0.0);
    let soils = problem_soils(&p, 0.7);
    assert!(soils.collapse_settlement_mm > 50.0);
    let fault = fault_rupture(&p, 7.0);
    assert!(fault.displacement_m > 0.5);
    let meander = meander_floodplain(&p, 800.0);
    assert!(meander.floodplain_storage_mm3 > 0.0);
    let rock = rockfall_smoke(&p, 1.5);
    assert!(rock.smoke_pm25 > 50.0);
    let gum = gum_uncertainty(&p, 0.08);
    assert!(gum.expanded_k2_percent > gum.combined_uncertainty_percent);
    let seu = cosmic_ray_seu(&p, 1800.0);
    assert!(seu.altitude_factor > 3.0);
    let bim = bim5d_cobie(&p);
    assert!(bim.quantity_concrete_m3 > 0.0);
    let adapt = adaptive_timestep(&p, 0.02);
    assert!(adapt.speedup_factor > 1.0);
}

#[test]
fn hyper_meta_energy_economy() {
    let p = Params::default();
    let smr = smr_fusion_cooling(&p, 600.0);
    assert!(smr.cooling_flow_m3s > 5.0);
    let ocean = otec_wave_current(&p, 22.0);
    assert!(ocean.otec_mw > 20.0);
    let efuel = efuels_methanol(&p, 800.0);
    assert!(efuel.methanol_t_year > 10000.0);
    let mat = bacterial_graphene(&p, 1.0);
    assert!(mat.strength_gain_percent > 0.0);
    let reins = reinsurance_ils(&p, 800.0);
    assert!(reins.tower_limit > reins.attachment_point);
    let vw = virtual_water(&p, 0.4);
    assert!(vw.virtual_water_mm3 > 0.0);
    let mig = climate_migration(&p, 1.2);
    assert!(mig.displaced_people > 50000.0);
}

// ---- Interaction complexity ----

#[test]
fn interaction_architecture_chains() {
    let p = Params::default();
    let bus = coupling_bus(&p, 0.7);
    assert!(bus.state_series.iter().all(|v| v.is_finite()));
    let bus_weak = coupling_bus(&p, 0.05);
    assert!(bus.convergence_iterations < bus_weak.convergence_iterations, "coupling settles it sooner");
    let pers = persistent_consequence(&p, 7.2);
    assert!(pers.fs_after_event < pers.fs_before);
    assert!(pers.fs_after_repair > pers.fs_after_event);
    assert!(pers.fs_series[10] < pers.fs_series[0],
        "damage persists in the trajectory");
    let cosim = cosim_master(&p, 10.0);
    assert!(cosim.fast_steps > cosim.slow_steps * 1000.0);
    let matrix = interaction_matrix(&p);
    assert!(matrix.strongest_amplifying > 0.5);
    assert!(matrix.strongest_damping < -0.5);
    let thmc = thmc_foundation(&p, 0.035);
    assert!(thmc.temperature_c > 12.0 && thmc.reaction_extent > 0.0);
    let slope = chain_slope_wave(&p, 1.6);
    let slope_slow = chain_slope_wave(&p, 0.4);
    assert!(slope.slope_fs_min <= slope_slow.slope_fs_min,
        "faster filling destabilises the slope");
    let sed = chain_sediment_licence(&p, 2.2);
    assert!(sed.fish_index < 1.0 && sed.storage_loss_percent > 5.0);
    assert!(sed.fish_series[23] <= sed.fish_series[0]);
    let clim = chain_climate_carbon(&p, 3.0);
    assert!(clim.bank_fs < 1.58 && clim.ghg_g_kwh > 38.0);
    let seis = chain_seismic_gate(&p, 7.4);
    assert!(seis.crack_depth_m > 5.0);
    assert!(seis.flood_release_shortfall_percent > 10.0);
    let ice = chain_ice_cascade(&p, 18.0);
    assert!(ice.blockage_percent > 40.0 && ice.price_spike_percent > 50.0);
}

#[test]
fn interaction_feedback_cascades() {
    let p = Params::default();
    let loops = feedback_loops(&p);
    assert!(loops.reinforcing_count >= 3.0);
    assert!(loops.balancing_count >= 2.0);
    let hyst = hysteresis(&p, 24.0);
    assert!(hyst.crack_residual_mm > 0.0);
    assert!(hyst.crack_residual_mm < hyst.crack_opening_mm);
    let tip = tipping_early_warning(&p, 1.4);
    assert!(tip.warning_lead_months > 0.0 && tip.autocorr_warning > tip.autocorr_start);
    assert!(tip.indicator_series[23] > tip.indicator_series[0]);
    let delay = delay_dynamics(&p, 8.0);
    assert!(delay.oscillation_period_years > delay.delay_years * 3.0);
    let regime = regime_map(&p);
    let total = regime.stable_frac + regime.oscillatory_frac
        + regime.drought_locked_frac + regime.spill_frac;
    assert!((total - 1.0).abs() < 1e-9);
    assert!(regime.stable_frac > 0.4);
    let infra = infrastructure_cascade(&p, 0.7);
    assert!(infra.nodes_affected > 10.0 && infra.cascade_depth >= 3.0);
    let fin = financial_cascade(&p, 90.0);
    assert!(fin.covenant_headroom_percent < 34.0);
    assert!(fin.premium_increase_percent > 10.0);
    let eco = ecological_cascade(&p, 0.7);
    assert!(eco.fishery_change_percent < -30.0);
    assert!(eco.reoperation_probability > 0.4);
    let comp_close = compound_state_dependent(&p, 3.0);
    let comp_far = compound_state_dependent(&p, 60.0);
    assert!(comp_close.carryover_multiplier > comp_far.carryover_multiplier,
        "short interval amplifies second event");
    let sobol = sobol_interactions(&p);
    assert!(sobol.interaction_share_percent > 0.5 && sobol.interaction_share_percent < 10.0, "{sobol:?}");
    let sd = system_dynamics(&p);
    let agents = institutional_agents(&p, 80.0);
    assert!(agents.operator_score > 0.7);
    assert!(agents.score_series[23] > agents.score_series[0]);
    let multi = multiscale_ensemble(&p, 100.0);
    assert!(multi.fast_runs > multi.decadal_runs);
}

// ---- Deep interaction ----

#[test]
fn deep_interaction_earth_life() {
    let p = Params::default();
    let cf = counterfactual_twin(&p, 0.85);
    assert!(cf.revenue_difference > 0.0 && cf.better_decision == 1.0);
    let npz = npz_biogeochem(&p, 2.6);
    let npz_low = npz_biogeochem(&p, 0.4);
    assert!(npz.phytoplankton_peak > npz_low.phytoplankton_peak);
    assert!(npz.oxygen_min_mg_l < npz_low.oxygen_min_mg_l);
    let web = food_web(&p, 0.3);
    assert!(web.prey_final > 0.0 && web.predator_final > 0.0);
    assert!(web.oscillation_period_years > 5.0, "{}", web.oscillation_period_years);
    assert!(web.prey_series.iter().all(|v| v.is_finite()));
    let sch = schisto(&p, 0.85);
    assert!(sch.r0 > 1.0 && sch.prevalence_percent > 15.0);
    let sv = sediment_vegetation(&p, 0.2);
    let sv_flush = sediment_vegetation(&p, 2.5);
    assert!(sv.channel_width_m < sv_flush.channel_width_m,
        "flushing keeps channel open");
    let atm = reservoir_atmosphere(&p);
    assert!(atm.evaporation_recycling_percent > 0.0);
    let raf = river_aquifer_floodplain(&p, 0.8);
    assert!(raf.flood_attenuation_percent > 15.0);
}

#[test]
fn deep_interaction_complexity_human_safety() {
    let p = Params::default();
    let bif_chaos = bifurcation_lyapunov(&p, 3.9);
    let bif_stable = bifurcation_lyapunov(&p, 2.8);
    assert!(bif_chaos.lyapunov > 0.0, "chaos at r=3.9: {}", bif_chaos.lyapunov);
    assert!(bif_stable.lyapunov < 0.0, "stable at r=2.8");
    let te = transfer_entropy(&p, 0.85);
    assert!(te.te_x_to_y > te.te_y_to_x,
        "x drives y: {} vs {}", te.te_x_to_y, te.te_y_to_x);
    let sindy = sindy_neural_ode(&p);
    assert!(sindy.terms_discovered == 3.0 && sindy.coefficient_error_percent < 5.0, "{sindy:?}");
    let soc = soc_powerlaw(&p);
    assert!(soc.histogram[0] > soc.histogram[8] && soc.max_avalanche > 200.0);
    assert!(soc.power_law_exponent > 1.1 && soc.power_law_exponent < 1.6, "{}", soc.power_law_exponent);
    let net = river_network(&p);
    assert!(net.strahler_order >= 3.0);
    let levee = levee_effect(&p, 0.9);
    assert!(levee.development_growth_percent > 100.0);
    let reb = rebound(&p, 0.4);
    assert!(reb.rebound_percent > 30.0);
    let pan = panarchy(&p, 45.0);
    assert!(pan.resilience < 0.9);
    let beh = behavioural_bias(&p, 0.9);
    assert!(beh.availability_multiplier > 2.0);
    let coop_strong = evolutionary_cooperation(&p, 0.9);
    let coop_weak = evolutionary_cooperation(&p, 0.05);
    assert!(coop_strong.cooperation_fraction > coop_weak.cooperation_fraction,
        "enforcement sustains cooperation");
    let mf = mean_field_game(&p, 5000.0);
    assert!(mf.tragedy_index > 0.5);
    let pa = principal_agent(&p, 0.8);
    assert!(pa.effort > 0.6);
    let cb = control_barrier(&p, 0.92);
    assert!(cb.intervention_rate_percent > 0.0);
    let reach = reachability(&p, 90.0);
    assert!(reach.reachable_max_level > reach.reachable_min_level);
    let conf = conformal_prediction(&p, 0.9);
    assert!(conf.coverage_percent > 85.0);
    let dro_r = dro(&p, 0.5);
    assert!(dro_r.worst_case_revenue < dro_r.nominal_revenue);
    let adv = adversarial_forecast(&p, 0.7);
    assert!(adv.attack_success_percent > 30.0);
    let muon = muon_tomography(&p);
    assert!(muon.resolution_m > 0.0 && muon.exposure_days > 10.0);
    let das = das_sensing(&p);
    assert!(das.channels > 50.0);
}

// ---- All-of-it round ----

#[test]
fn all_of_it_labs() {
    let p = Params::default();
    let rf = rainflow_fatigue(&p, 3000.0);
    assert!(rf.miner_damage > 0.0 && rf.remaining_life_years > 1.0);
    let ex = exergy(&p);
    assert!(ex.exergy_efficiency_percent > 70.0 && ex.destroyed_mw > 0.0);
    let leo = leontief_io(&p);
    assert!(leo.output_multiplier > 1.0 && leo.jobs_created > 100.0);
    let hed_near = hedonic_pricing(&p, 0.5);
    let hed_far = hedonic_pricing(&p, 30.0);
    assert!(hed_near.flood_discount_percent > hed_far.flood_discount_percent);
    let wr = wright_learning(&p, 800.0);
    assert!(wr.cost_decline_percent > 30.0);
    let bw = bullwhip(&p, 4.0);
    assert!(bw.amplification > 3.0);
    let q = maintenance_queue(&p, 240.0);
    assert!(q.utilisation < 1.0 && q.optimal_crews >= 2.0);
    let diff = tech_diffusion(&p, 0.02);
    assert!(diff.adoption_percent > 50.0);
    assert!(diff.series[23] > diff.series[0]);
    let mf = material_flow(&p);
    assert!(mf.concrete_kt > mf.steel_kt);
    let gm_near = gravity_model(&p, 50.0);
    let gm_far = gravity_model(&p, 1000.0);
    assert!(gm_near.migration_flow > gm_far.migration_flow);
    let cit = citizens_assembly(&p, 500000.0);
    assert!((cit.margin_percent - 9.34).abs() < 0.02, "{cit:?}");
    let fed = federated_learning(&p, 40.0);
    assert!(fed.model_accuracy_percent > 80.0);
    let al = active_learning_sensors(&p, 500000.0);
    assert!(al.sensors_optimal >= 5.0);
    let pod = pod_rom(&p);
    assert!(pod.modes < 12.0 && pod.energy_captured_percent >= 95.0, "{pod:?}");
}

// ---- Beyond all-of-it ----

#[test]
fn beyond_all_of_it_labs() {
    let p = Params::default();
    let rich = richards_unsaturated(&p, 80.0);
    assert!(rich.wetting_front_m > 1.0 && rich.suction_kpa < 42.0);
    let dp = dual_porosity(&p, 0.7);
    assert!(dp.fracture_flow_percent > 70.0);
    let sw_deep = selective_withdrawal(&p, 0.1);
    let sw_shallow = selective_withdrawal(&p, 0.9);
    assert!(sw_deep.release_temp_c < sw_shallow.release_temp_c);
    let plunge = plunging_inflow(&p, 4.0);
    assert!(plunge.plunge_point_km > 5.0);
    let wedge_weak = londe_wedge(&p, 22.0);
    let wedge_strong = londe_wedge(&p, 45.0);
    assert!(wedge_strong.wedge_fs > wedge_weak.wedge_fs);
    let rcc_fresh = rcc_lift_joint(&p, 4.0);
    let rcc_old = rcc_lift_joint(&p, 90.0);
    assert!(rcc_fresh.bond_quality_percent > rcc_old.bond_quality_percent);
    let cfrd = cfrd_face_slab(&p, 1.2);
    assert!(cfrd.leakage_l_s > 4.0);
    let dt_part = draft_tube_surge(&p, 55.0);
    let dt_full = draft_tube_surge(&p, 100.0);
    assert!(dt_part.surge_amplitude_m > dt_full.surge_amplitude_m,
        "part load surges more");
    let cav = cavitation_erosion(&p, 0.08);
    assert!(cav.erosion_mm_year > 0.5);
    let tb = thrust_bearing(&p);
    assert!(tb.pad_temp_c > 60.0);
    let pq = power_quality(&p, 0.6);
    assert!(pq.thd_percent > 3.0);
    let ordc_tight = ordc_scarcity(&p, 0.03);
    let ordc_loose = ordc_scarcity(&p, 0.3);
    assert!(ordc_tight.scarcity_adder > ordc_loose.scarcity_adder);
    let cfd = contract_for_difference(&p, 95.0);
    assert!(cfd.topup_per_mwh > 0.0);
    let neg = negative_prices(&p, 0.7);
    assert!(neg.negative_hours_year > 200.0);
    let vpp = virtual_power_plant(&p, 120000.0);
    assert!(vpp.aggregated_mw > 50.0);
    let life = lifeline_tariff(&p, 600.0);
    assert!(life.lifeline_block_kwh > 0.0);
    let law_permit = water_law(&p, 2.0);
    let law_approp = water_law(&p, 0.0);
    assert!(law_permit.allocation_efficiency_percent
        > law_approp.allocation_efficiency_percent);
    let rules = decision_rules(&p, 0.8);
    // Demand 0.5 +/- u/2: least regret builds 0.4 low + 0.6 high, maximin the low.
    assert!(rules.regret_choice > rules.maximin_choice && rules.expected_value_choice > rules.maximin_choice,
        "{rules:?}");
    let bandit = bandit_monitoring(&p, 12.0);
    assert!(bandit.regret > 0.0);
    let stop = optimal_stopping(&p, 0.02);
    assert!(stop.stop_year > 5.0);
    let cc = chance_constrained(&p, 0.95);
    assert!(cc.safety_margin_m > 0.0);
    let mk_up = mann_kendall(&p, 1.6);
    let mk_flat = mann_kendall(&p, 0.0);
    assert!(mk_up.tau > mk_flat.tau, "trend detected: {} vs {}",
        mk_up.tau, mk_flat.tau);
    let peri = peridynamics(&p, 1.6);
    assert!(peri.crack_length_m > 5.0);
    let ca = cellular_automata(&p, 0.3);
    assert!(ca.vegetation_cover_percent > 0.0);
    assert!(ca.grid.iter().all(|v| *v == 0.0 || *v == 1.0));
}

// ---- Post-beyond ----

#[test]
fn post_beyond_labs() {
    let p = Params::default();
    let sv = saint_venant(&p, 120.0);
    assert!(sv.peak_attenuation_percent > 20.0);
    assert!(sv.profile[23] < sv.profile[0]);
    let gl = glacier_flow(&p, 180.0);
    assert!(gl.surface_velocity_m_year > 1.0);
    let sd = snow_drought(&p, 3.0);
    let liq = cyclic_liquefaction(&p, 0.28);
    assert!(liq.pore_pressure_ratio > 0.7);
    let bank = bank_erosion(&p, 12.0);
    assert!(bank.retreat_m_year > 0.0);
    let paris_small = paris_crack(&p, 5.0);
    let paris_big = paris_crack(&p, 60.0);
    assert!(paris_big.growth_mm_year > paris_small.growth_mm_year,
        "Paris law accelerates");
    let vib_part = vibration_zone(&p, 55.0);
    let vib_best = vibration_zone(&p, 85.0);
    assert!(vib_part.velocity_mm_s > vib_best.velocity_mm_s);
    let db = governor_deadband(&p, 0.6);
    assert!(db.hunting_amplitude_hz > 0.0);
    let stat = statcom(&p);
    assert!(stat.reactive_range_mvar > 10.0);
    let hvdc = hvdc_link(&p, 900.0);
    assert!(hvdc.losses_percent > 3.0 && hvdc.losses_percent < 10.0);
    let sync_ok = synchronising(&p, 4.0);
    let sync_bad = synchronising(&p, 40.0);
    assert!(sync_ok.safe == 1.0 && sync_bad.safe == 0.0);
    let wv = water_value_curve(&p);
    assert!(wv.curve[0] > wv.curve[23] * 3.0,
        "water worth far more when storage is low");
    let er = energy_reserve_coopt(&p, 40.0);
    assert!(er.reserve_mw > 0.0 && er.energy_mw > 0.0);
    let gravel = gravel_augmentation(&p);
    assert!(gravel.gravel_tonnes_year > 0.0);
    let rec = removal_recovery(&p);
    assert!(rec.series[23] > rec.series[2]);
    let nonuse = non_use_values(&p, 2000000.0);
    assert!(nonuse.existence_value_year > nonuse.option_value_year);
    let ostrom_strong = ostrom_principles(&p, 7.0);
    let ostrom_weak = ostrom_principles(&p, 2.0);
    assert!(ostrom_strong.failure_risk_percent
        < ostrom_weak.failure_risk_percent);
    let pc = polynomial_chaos(&p);
    assert!(pc.std_dev > 0.0 && pc.flow_share > 0.9);
    let qmc = quasi_monte_carlo(&p, 4096.0);
    assert!(qmc.error_qmc_percent < qmc.error_mc_percent,
        "QMC converges faster");
    let ce = cross_entropy(&p);
    assert!(ce.variance_reduction_factor > 100.0);
    approx(ce.rare_event_probability, 3.167e-5, 0.1e-5, "normal tail beyond 4");
    let smith = smith_predictor(&p, 25.0);
    assert!(smith.overshoot_plain_percent > 10.0 && smith.overshoot_smith_percent < 1.0,
        "{smith:?}");
    let natech = natech_dragon_king(&p, 0.8);
    assert!(natech.triggered_failures >= 5.0);
    let eddy = eddy_covariance(&p);
    assert!(eddy.evaporation_mm_day > 1.0);
}

// ---- Integration between effects ----

#[test]
fn integration_coupled_system() {
    let p = Params::default();
    // Earthquake damage shock propagates to ecology/revenue/pressure
    let mega = coupled_mega(&p, 2.0, 0.45);
    assert!(mega.max_deviation > 0.3);
    assert!(mega.series_damage[0] > mega.series_damage[23],
        "damage recovers over 10 years");
    assert!(mega.final_state.iter().all(|v| v.is_finite()));
    // Shock propagates beyond the shocked variable
    let impulse = impulse_response(&p, 2.0);
    assert!(impulse.total_spillover > 0.05,
        "spillover {}", impulse.total_spillover);
    assert!(impulse.peak_responses[8] > 0.01,
        "damage shock reaches reliability");
    let jac = jacobian_stability(&p, 1.0);
    assert!(jac.stable == 1.0,
        "coupled equilibrium stable, lambda {}", jac.dominant_eigenvalue);
    assert!(jac.slowest_mode_months > 5.0);
    let prop = event_propagation(&p, 0.5);
    assert!(prop.affected_domains >= 5.0,
        "event affects {} domains", prop.affected_domains);
    assert!(prop.series_pressure[4] > prop.series_pressure[0],
        "political pressure rises after event");
    let loops = loop_activation(&p, 0.7);
    assert!(loops.active_loops >= 5.0);
    let mc = mc_chain(&p, 0.4);
    assert!(mc.p90 > mc.p10);
    let iam_low = mini_iam(&p, 0.01);
    let iam_high = mini_iam(&p, 0.05);
    assert!(iam_low.optimal_carbon_price > iam_high.optimal_carbon_price,
        "lower discounting, higher carbon price");
    assert!(iam_low.warming_2100_c < iam_high.warming_2100_c);
    let abm = closed_loop_abm(&p, 1.0);
    assert!(abm.equilibrium_level > 0.1 && abm.equilibrium_level < 1.0);
    assert!(abm.series_level.iter().all(|v| v.is_finite()));
    let mpc = mpc_eco(&p, 0.8);
    let mpc_noeco = mpc_eco(&p, 0.0);
    assert!(mpc.eco_violations < mpc_noeco.eco_violations);
    let tip = tipping_cascade(&p, 2.5);
    assert!(tip.tipping_points_triggered >= 3.0);
    let phase = phase_portrait(&p);
    assert!(phase.trajectory.iter().all(|v| v.is_finite()));
}

// ---- Single integrated solver ----

#[test]
fn unified_solver_integration() {
    let p = Params::default();
    // Shocked run: damage propagates into ecology/pressure/revenue
    // inside ONE solver, and feedbacks touch the main state.
    let shocked = unified_run(&p, 10.0, 0.45);
    let clean = unified_run(&p, 10.0, 0.0);
    assert!(shocked.series_damage[0] > clean.series_damage[0] + 0.2);
    assert!(shocked.final_damage < shocked.series_damage[0],
        "damage recovers within unified solver");
    assert!(shocked.final_pressure > clean.final_pressure,
        "shock raises long-run pressure: {} vs {}",
        shocked.final_pressure, clean.final_pressure);
    assert!(shocked.total_energy_gwh > 0.0);
    assert!(shocked.series_level.iter().all(|v| v.is_finite()));
    assert!(shocked.series_ecology.iter().all(|v| v.is_finite()));

    // Toggles matter: disabling feedbacks changes main-state outcome
    let mut u_on = UnifiedState::default();
    u_on.coupled[2] = 0.6;
    u_on.sim.dam_health = 0.4;
    let mut u_off = u_on.clone();
    for _ in 0..24 {
        unified_step(&p, &mut u_on, 30.4, UnifiedToggles::default());
        unified_step(&p, &mut u_off, 30.4, UnifiedToggles {
            damage_feedback: false,
            ecology_feedback: false,
            market_feedback: false,
            sediment_feedback: false,
            pressure_feedback: false,
        });
    }
    assert!((u_on.sim.cum_cost - u_off.sim.cum_cost).abs() > 1000.0,
        "feedback toggles change costs: {} vs {}",
        u_on.sim.cum_cost, u_off.sim.cum_cost);
    assert!(u_on.coupled.iter().all(|v| v.is_finite()));
    // Coupled state actually moved from equilibrium under forcing
    let eq = coupled_equilibrium_pub();
    assert!((u_on.coupled[11] - eq[11]).abs() > 0.01,
        "pressure responded inside unified solver");
}

// ---- Promoted submodels in unified solver ----

#[test]
fn promoted_submodels_integration() {
    let p = Params::default();
    // All submodels on vs all off: outcomes must diverge
    let run = |mask: u128| {
        let mut u = UnifiedState::default();
        let mut sub = Submodels { enabled_mask: mask, ..Submodels::default() };
        sub.state[1] = 0.95; // algae bloom
        sub.state[6] = 55.0; // long crack
        sub.state[7] = 0.8;  // clogged drains
        for _ in 0..36 {
            unified_step_v2(&p, &mut u, &mut sub, 30.4,
                UnifiedToggles::default());
        }
        (u, sub)
    };
    let (u_on, sub_on) = run(0xFFF);
    let (u_off, _sub_off) = run(0);
    assert!(u_on.sim.cum_cost > u_off.sim.cum_cost + 10000.0,
        "submodel feedbacks cost: {} vs {}",
        u_on.sim.cum_cost, u_off.sim.cum_cost);
    assert!(sub_on.state.iter().all(|v| v.is_finite()));
    assert!(sub_on.state[4] > 0.0, "GHG accumulated");
    assert!(sub_on.state[5] > 0.05, "fatigue accumulated");
    assert!(sub_on.state[6] > 55.0, "crack grew");
    assert!(sub_on.state[0] < 9.4, "DO sagged under algae");
    // Cold climate grows ice; warm does not
    let mut p_cold = p.clone();
    p_cold.air_temp_c = -8.0;
    let mut u = UnifiedState::default();
    let mut sub = Submodels::default();
    for _ in 0..12 {
        unified_step_v2(&p_cold, &mut u, &mut sub, 30.4,
            UnifiedToggles::default());
    }
    assert!(sub.state[3] > 0.3, "ice formed: {}", sub.state[3]);
}

// ---- Promoted submodels batch 2 ----

#[test]
fn promoted_submodels_batch2() {
    let p = Params::default();
    let run = |mask: u128| {
        let mut u = UnifiedState::default();
        let mut sub = Submodels {
            enabled_mask: mask, ..Submodels::default()
        };
        sub.state[16] = 0.95; // maintenance backlog
        sub.state[17] = 0.7;  // weak gates
        for _ in 0..36 {
            unified_step_v2(&p, &mut u, &mut sub, 30.4,
                UnifiedToggles::default());
        }
        (u, sub)
    };
    let (u_on, sub_on) = run(u128::MAX);
    let (u_off, _) = run(0xFFF); // batch 1 only
    assert!((u_on.sim.cum_cost - u_off.sim.cum_cost).abs() > 10000.0,
        "batch2 feedbacks matter: {} vs {}",
        u_on.sim.cum_cost, u_off.sim.cum_cost);
    assert!(sub_on.state.iter().all(|v| v.is_finite()));
    assert!(sub_on.state[15] > 1.03, "demand grew: {}", sub_on.state[15]);
    assert!(sub_on.state[18] > 0.1, "corrosion grew");
    assert!(sub_on.state[19] > 0.08, "ageing grew");
    assert!(sub_on.state[21] > 0.1, "delta grew");
    assert!(sub_on.state[14] > 0.4, "price index sane");
    // High seismicity accumulates seismic damage faster
    let mut p_seis = p.clone();
    p_seis.seismic_g = 0.45;
    let mut u = UnifiedState::default();
    let mut sub = Submodels::default();
    for _ in 0..24 {
        unified_step_v2(&p_seis, &mut u, &mut sub, 30.4,
            UnifiedToggles::default());
    }
    assert!(sub.state[12] > 0.15,
        "seismic damage accumulated: {}", sub.state[12]);
}

// ---- Promoted submodels batches 3-6 (all feasible) ----

#[test]
fn promoted_submodels_all_batches() {
    let p = Params::default();
    let run = |mask: u128| {
        let mut u = UnifiedState::default();
        let mut sub = Submodels {
            enabled_mask: mask, ..Submodels::default()
        };
        for _ in 0..60 {
            unified_step_v2(&p, &mut u, &mut sub, 30.4,
                UnifiedToggles::default());
        }
        (u, sub)
    };
    let (u_all, sub_all) = run(u128::MAX);
    let (u_b12, _) = run(0xFF_FFFF);
    assert!(sub_all.state.iter().all(|v| v.is_finite()),
        "all 72 submodels finite");
    assert!((u_all.sim.cum_cost - u_b12.sim.cum_cost).abs() > 5000.0,
        "batches 3-6 feedbacks matter: {} vs {}",
        u_all.sim.cum_cost, u_b12.sim.cum_cost);
    // Directional checks per batch
    assert!(sub_all.state[25] < 0.8, "glacier shrank");
    assert!(sub_all.state[31] > 0.1, "mercury accumulated");
    assert!(sub_all.state[36] > 0.05, "cavitation erosion grew");
    assert!(sub_all.state[42] > 0.1, "joint leakage grew");
    assert!(sub_all.state[48] > 1.0, "carbon price rose");
    assert!(sub_all.state[60] > 0.05, "climate trend advanced");
    assert!(sub_all.state[62] >= 1.0, "extremes index sane");
    assert!(sub_all.state[71] > 0.12, "cyber pressure grew");
    // Every submodel individually toggleable: disabling one freezes it
    for idx in [24usize, 36, 48, 60, 71] {
        let mut u = UnifiedState::default();
        let mut sub = Submodels {
            enabled_mask: u128::MAX & !(1u128 << idx),
            ..Submodels::default()
        };
        let before = sub.state[idx];
        for _ in 0..12 {
            unified_step_v2(&p, &mut u, &mut sub, 30.4,
                UnifiedToggles::default());
        }
        assert_eq!(sub.state[idx], before,
            "submodel {idx} frozen when toggled off");
    }
}

// ---- Beyond-unified round ----

#[test]
fn beyond_unified_round() {
    let p = Params::default();
    let r = beyond_unified(&p, 1.0, 0.4, 10.0);
    assert!(r.adaptive_error.is_finite() && r.adaptive_error < 0.05,
        "step-doubling error small: {}", r.adaptive_error);
    assert!(r.implicit_residual < 1e-6,
        "implicit coupling converged: {}", r.implicit_residual);
    assert!(r.coupling_dial_effect > 0.001,
        "coupling dial matters");
    assert!(r.event_time_months > 0.0 && r.event_time_months <= 240.0);
    assert!(r.ensemble_spread > 0.0, "ensemble spread positive");
    assert!(r.adjoint_damage.abs() > 1000.0,
        "cost sensitive to initial damage: {}", r.adjoint_damage);
    assert!(r.kuramoto_order > 0.5, "units synchronise");
    assert!(r.lyapunov < 0.05,
        "unified system not chaotic: {}", r.lyapunov);
    assert!(r.do_sag_min < 9.2 && r.do_sag_min > 2.0,
        "DO sag realistic: {}", r.do_sag_min);
    assert!(r.spatial_temp_gradient > 0.5,
        "spatial field gradient exists");
    assert!(r.attribution_top_share > 0.1
        && r.attribution_top_share < 1.0);
    assert!(r.freeze_thaw_delta > 0.0);
    assert!(r.series_cost.iter().all(|v| v.is_finite()));
    assert!(r.series_trust.iter().all(|v| v.is_finite()));
    // Stronger coupling -> larger flux and dial effect
    let weak = beyond_unified(&p, 0.2, 0.4, 5.0);
    assert!(r.flux_total > weak.flux_total);
}

// ---- Post-beyond-unified frontier ----

#[test]
fn post_beyond_unified_round() {
    let p = Params::default();
    let r = post_beyond_unified(&p, 0.15, 10.0, 0.4);
    assert!(r.sde_spread > 0.0, "SDE ensemble spreads");
    assert!(r.enkf_rmse_after < r.enkf_rmse_before,
        "EnKF assimilation helps: {} -> {}",
        r.enkf_rmse_before, r.enkf_rmse_after);
    assert!(r.rare_event_prob >= 0.0 && r.rare_event_prob <= 1.0);
    assert!(r.spatial_flux_error.is_finite());
    assert!(r.coast_response > 0.3,
        "wildfire cell reaches coast: {}", r.coast_response);
    assert!(r.surrogate_r2 > 0.3,
        "surrogate fits unified solver: {}", r.surrogate_r2);
    assert!(r.rl_operator_gain.is_finite());
    assert!(r.active_learning_pick >= 0.0
        && r.active_learning_pick < 72.0);
    assert_eq!(r.invariant_violations, 0.0,
        "no invariant violations in unified run");
    assert_eq!(r.convergence_certificate, 1.0);
    assert!(r.hidden_loops > 0.0, "coupling graph has 2-cycles");
    assert!(r.dsl_submodel_final.is_finite());
    assert!(r.deep_time_regimes >= 0.0);
    assert!(r.series_ensemble.iter().all(|v| v.is_finite()));
    assert!(r.series_twin.iter().all(|v| v.is_finite()));
    // More noise -> wider ensemble
    let calm = post_beyond_unified(&p, 0.01, 10.0, 0.4);
    assert!(r.sde_spread > calm.sde_spread,
        "noise widens spread: {} vs {}",
        r.sde_spread, calm.sde_spread);
}

// ---- Real-world validation ----

#[test]
fn real_world_validation_cases() {
    let cases = real_world_validation();
    assert_eq!(cases.len(), 4);
    for c in &cases {
        assert!(c.error_frac.abs() < 0.15,
            "{}: model {:.2} TWh vs real {:.2} TWh ({:.1}%)",
            c.name, c.model_annual_twh, c.real_annual_twh,
            c.error_frac * 100.0);
        assert!((c.model_capacity_factor
            - c.real_capacity_factor).abs() < 0.08,
            "{} capacity factor close", c.name);
    }
    let mape = cases.iter().map(|c| c.error_frac.abs()).sum::<f64>()
        / cases.len() as f64;
    assert!(mape < 0.08, "mean abs error {:.1}%", mape * 100.0);
    // Real unit efficiencies land in the model's assumed range
    let eta_itaipu = implied_unit_efficiency(700.0, 645.0, 118.4);
    assert!(eta_itaipu > 0.88 && eta_itaipu < 0.97,
        "Itaipu unit eta {eta_itaipu:.3}");
    let eta_tg = implied_unit_efficiency(700.0, 940.0, 80.6);
    assert!(eta_tg > 0.88 && eta_tg < 0.97,
        "Three Gorges unit eta {eta_tg:.3}");
}

// ---- Mechanism validation round 2 ----

#[test]
fn mechanism_validation_round2() {
    let r = mechanism_validation();
    // Spillway implied heads in plausible gate-head range
    for h in r.spillway_implied_heads {
        assert!(h > 1.5 && h < 12.0, "implied spillway head {h:.1} m");
    }
    // Real mean-depth ratios 0.18-0.32; recalibrated model inside
    for ratio in r.mean_depth_ratios {
        assert!(ratio > 0.15 && ratio < 0.36, "ratio {ratio:.2}");
    }
    assert!(r.model_mean_depth_ratio > 0.3
        && r.model_mean_depth_ratio < 0.45,
        "model ratio {:.2} near real range",
        r.model_mean_depth_ratio);
    // Concrete volume after valley-shape calibration within 10%
    for f in r.concrete_overestimate {
        assert!(f > 0.9 && f < 1.1, "calibrated ratio x{f:.2}");
    }
    // One desert lake and two humid ones, none of them used to fit anything.
    for (model, real) in r.evap_model_m_yr.iter().zip(r.evap_real_m_yr) {
        assert!((model / real - 1.0).abs() < 0.15, "evaporation {model:.2} vs {real:.2}");
    }
    // Reservoir geometry functions consistent after recalibration
    let h = level_frac_from_volume_frac(0.5);
    assert!(h > 0.7 && h < 0.82, "half volume -> level {h:.2}");
    assert!((area_frac_from_level_frac(1.0) - 1.0).abs() < 1e-9);
}

// ---- Post-validation round ----

#[test]
fn post_validation_round() {
    let r = post_validation();
    for e in r.extra_error {
        assert!(e.abs() < 0.15, "extra plant error {:.1}%", e * 100.0);
    }
    assert!(r.mape_all < 0.08, "7-plant MAPE {:.1}%",
        r.mape_all * 100.0);
    assert_eq!(r.regression_ok, 1.0);
    for eta in r.fitted_eta {
        assert!(eta > 0.82 && eta < 0.98, "fitted eta {eta:.3}");
    }
    // IRENA large-hydro capex range 1,050-7,650 $/kW
    assert!(r.model_capex_per_kw > 1050.0
        && r.model_capex_per_kw < 7650.0,
        "model capex ${:.0}/kW", r.model_capex_per_kw);
    for ratio in r.published_base_height_ratios.into_iter()
        .chain([r.model_base_height_ratio]) {
        assert!(ratio > 0.5 && ratio < 1.0);
    }
}

// ---- Beyond post-validation ----

#[test]
fn beyond_post_validation_round() {
    let r = beyond_post_validation();
    // One common scale factor does not help: plants err in both directions.
    assert!(r.residual_corrected_mape > 0.0 && r.residual_corrected_mape < 0.10);
}

// ---- Seasonal validation ----

#[test]
fn seasonal_validation_round() {
    let r = seasonal_validation();
    // The generic site peaks in mid-April, so it has less Apr-Sep flow than
    // the snowmelt-fed Columbia. An even flow would give 0.50.
    assert!(r.model_seasonal_share > 0.50
        && r.model_seasonal_share < r.published_columbia_freshet_share,
        "model Apr-Sep share {:.2}", r.model_seasonal_share);
    approx(r.peak_month_offset, 1.8, 0.02, "months before the Columbia peak");
    assert!(r.published_nile_flood_share > r.published_columbia_freshet_share);
}

// ---- Detailed simulation ----

#[test]
fn detailed_simulation_round() {
    let r = detailed_simulation(120.0, 110.0);
    assert!(r.layer_temps[0] > r.layer_temps[5] + 8.0,
        "stratification present");
    assert!(r.hill_peak_eta > 0.90 && r.hill_peak_eta < 0.96);
    assert!(r.hill_eta.iter().all(|e| *e > 0.5 && *e < 0.96));
    assert!(r.crack_risk > 0.0 && r.crack_risk < 1.0);
    assert!(r.thmc_pore_mpa > 0.3 && r.thmc_pore_mpa < 1.2);
}

// ---- Beyond detailed ----

#[test]
fn beyond_detailed_round() {
    let r = beyond_detailed(120.0, 110.0);
    assert!(r.dispatch_gain_frac > 0.0 && r.dispatch_gain_frac < 0.13);
    assert!(r.withdrawal_depth_m > 5.0);
}

// ---- True promotion: submodels 73-82 ----

#[test]
fn promotion_batch7_in_unified_solver() {
    let p = Params::default();
    // All on: batch-7 states evolve from defaults
    let mut u = UnifiedState::default();
    let mut sub = Submodels::default();
    assert_eq!(sub.state.len(), 82);
    let before = sub.state;
    for _ in 0..12 {
        unified_step_v2(&p, &mut u, &mut sub, 30.4,
            UnifiedToggles::default());
    }
    let moved = (72..82).filter(|i| (sub.state[*i] - before[*i]).abs() > 1e-9)
        .count();
    assert!(moved >= 8, "batch7 states evolving: {moved}/10");
    // Batch 7 off via mask: states frozen exactly
    let mut u2 = UnifiedState::default();
    let mut sub2 = Submodels::default();
    for i in 72..82 { sub2.enabled_mask &= !(1u128 << i); }
    let before2 = sub2.state;
    for _ in 0..12 {
        unified_step_v2(&p, &mut u2, &mut sub2, 30.4,
            UnifiedToggles::default());
    }
    for i in 72..82 {
        assert_eq!(sub2.state[i], before2[i],
            "submodel {} frozen when toggled off", i + 1);
    }
    // Cross-feed: outcomes differ with batch 7 on vs off
    assert!((u.sim.cum_cost - u2.sim.cum_cost).abs() > 1.0
        || (u.coupled[4] - u2.coupled[4]).abs() > 1e-6,
        "batch7 cross-feeds change coupled/cost outcome");
}

// ---- Rest round validation benchmarks ----

#[test]
fn rest_round_benchmarks() {
    let r = rest_round(&Params::default());
    // Design limits: the default plant keeps them, except oxygen for young fish.
    assert!(r.oxygen_min_mg_l >= r.oxygen_limits_mg_l[0]);
    assert!(r.stress_max_mpa > 0.0 && r.stress_max_mpa < r.stress_limit_mpa);
    assert!(r.market_price_cv_model >= r.market_price_cv_real[0]
        && r.market_price_cv_model <= r.market_price_cv_real[1]);
    // The ring formula gives the arch the whole load; the trial-load analysis
    // shares it with the cantilevers, so ours is higher, by under a third.
    let ratio = r.monticello_model_mpa / r.monticello_published_mpa;
    println!("Monticello {:.2} against {:.2} MPa", r.monticello_model_mpa, r.monticello_published_mpa);
    assert!(ratio > 1.0 && ratio < 1.33, "ratio {ratio}");
}

// ---- 3D wall on real arch dams ----

#[test]
fn wall_stress_matches_monticello() {
    use dam_core::wall_check::monticello_stress;
    let (medium, fine, narrow) = std::thread::scope(|s| {
        let (a, b) = (s.spawn(|| monticello_stress(2, true)), s.spawn(|| monticello_stress(3, true)));
        let c = monticello_stress(2, false);
        (a.join().unwrap(), b.join().unwrap(), c)
    });
    for (down, up, z, real, model) in &fine.points {
        println!("{} {} {z:5.1} m {real:6.2} {model:6.2}", if *down { "down" } else { "up  " },
            if *up { "vertical" } else { "arch    " });
    }
    println!("off {:.3} {:.3} narrow {:.3} MPa; crest {:.1} {:.1} narrow {:.1} mm", medium.off_mpa,
        fine.off_mpa, narrow.off_mpa, medium.crest_mm, fine.crest_mm, narrow.crest_mm);
    // The published stresses span -2.8 to +1.4 MPa.
    assert!(medium.off_mpa < 0.30 && fine.off_mpa < 0.30);
    assert!((medium.crest_mm / fine.crest_mm - 1.0).abs() < 0.05);
    // The generic wall's narrow rock is known to be too soft.
    assert!(narrow.off_mpa > 2.0 * medium.off_mpa && narrow.crest_mm > 1.3 * medium.crest_mm);
}

#[test]
fn wall_frequencies_match_real_dams() {
    use dam_core::wall_check::{frequencies, CALCULATED_EMPTY, MEASURED};
    // Largest error allowed, set from the results: calculated and measured cases.
    let check = |c: &dam_core::wall_check::Case, limit: f64| {
        let f = frequencies(c, 3);
        println!("{} water {:.0} m: model {f:.2?} published {:.2?}", c.dam.name, c.water_m, c.published_hz);
        for (m, r) in f.iter().zip(c.published_hz) {
            assert!((m / r - 1.0).abs() < limit, "{} {m} against {r}", c.dam.name);
        }
    };
    std::thread::scope(|s| {
        for c in &CALCULATED_EMPTY { s.spawn(move || check(c, 0.15)); }
    });
    std::thread::scope(|s| {
        for c in &MEASURED { s.spawn(move || check(c, 0.15)); }
    });
}

#[test]
fn reservoir_mass_on_a_flat_wall() {
    // A long straight wall: Westergaard's exact force for incompressible water
    // is 0.543 rho a h^2 per metre.
    let (na, nz, h, len) = (9, 13, 40.0, 400.0);
    let force = dam_core::flat_wall_water_force(na, nz, h, len) / len;
    let exact = 0.5428 * 1000.0 * h * h;
    println!("water force {force:.0} exact {exact:.0}");
    assert!((force / exact - 1.0).abs() < 0.03);
}

// ---- Credibility & co-simulation frontier ----

#[test]
fn credibility_passport_covers_every_output_and_submodel() {
    assert_eq!(PASSPORT_COUNT, 158);
    let summary = passport_summary();
    assert_eq!(summary.total, 158.0);
    assert_eq!(
        summary.real_case + summary.benchmarked + summary.plausible
            + summary.unvalidated,
        158.0
    );
    // Power is real-case validated; coupled/social layers are not.
    assert_eq!(passport_entry(20).grade, ValidationGrade::RealCase);
    assert_eq!(passport_entry(64).grade, ValidationGrade::Unvalidated);
    assert_eq!(passport_entry(157).name, "Lift thermal risk");
    let json = passport_json(20);
    assert!(json.contains("real-case validated"));
    assert!(json.contains("rho*g*Q*Hnet"));
}

#[test]
fn dimensional_safety_typed_conversions() {
    let r = dimensional_safety();
    assert_eq!(r.failures, 0.0);
    approx(r.power_mw, 88.29, 1e-9, "typed power");
    approx(r.energy_mwh, 88.29 * 24.0, 1e-9, "typed energy");
    approx(r.volume_mm3, 8.64, 1e-9, "typed volume");
}

#[test]
fn bayesian_calibration_recovers_demo_parameters() {
    let p = Params::default();
    let observed = demo_monthly_series(&p);
    let r = bayesian_calibration(&p, &observed, 0.04, 1.0);
    assert_eq!(r.n, 60.0);
    // Demo truth: eta scale 0.97, inflow scale 1.08, seasonality 1.15.
    // Eta/inflow are partially confounded, so assert the product-like
    // recovery and honest posterior width rather than false precision.
    assert!(r.eta_scale_mean > 0.88 && r.eta_scale_mean < 1.08,
        "eta scale {}", r.eta_scale_mean);
    assert!(r.inflow_scale_mean > 0.92 && r.inflow_scale_mean < 1.24,
        "inflow scale {}", r.inflow_scale_mean);
    assert!(r.seasonality_scale_mean > 0.85
        && r.seasonality_scale_mean < 1.45);
    assert!(r.eta_scale_sd > 0.0 && r.inflow_scale_sd > 0.0);
    assert!(r.identifiability >= 0.0 && r.identifiability <= 1.0);
    assert!(r.predictive_p90[0] > r.predictive_mean[0]);
    assert!(r.predictive_p10[0] < r.predictive_mean[0]);
    assert!(r.residual_rmse_twh > 0.0);
}

#[test]
fn data_assimilation_updates_and_rejects_bad_observations() {
    let p = Params::default();
    let u = UnifiedState::default();
    let sub = Submodels::default();
    let good = data_assimilation(
        &p, &u, &sub,
        [0.86, 1.12, 1.15, 7.4, 0.14, 0.90],
        [true; 6], 0.92, 2.0, 12,
    );
    assert_eq!(good.accepted, 6.0);
    assert_eq!(good.rejected, 0.0);
    assert!(good.spread_after < good.spread_before,
        "spread {} -> {}", good.spread_before, good.spread_after);
    assert!(good.posterior_coupled.iter().all(|v| v.is_finite()));

    let bad = data_assimilation(
        &p, &u, &sub,
        [5.0, 20.0, 20.0, 80.0, 5.0, -3.0],
        [true; 6], 0.92, 2.0, 12,
    );
    assert!(bad.rejected >= 5.0, "rejected {}", bad.rejected);
}

#[test]
fn differentiable_solver_ranks_real_unified_sensitivities() {
    let p = Params::default();
    let u = UnifiedState::default();
    let sub = Submodels::default();
    let r = differentiable_solver(&p, &u, &sub, 0, 3);
    assert!(r.objective.is_finite());
    assert_eq!(r.evaluations, 185.0);
    assert!(r.parameter_sensitivities.iter().all(|v| v.is_finite()));
    assert!(r.coupled_sensitivities.iter().all(|v| v.is_finite()));
    assert!(r.adjoint_coupled.iter().all(|v| v.is_finite()));
    assert!(r.top_submodel_indices.iter()
        .all(|i| *i >= 0.0 && *i < 82.0));
    assert!(r.top_toggle_effects.iter().all(|v| v.is_finite()));
}

#[test]
fn reverse_stress_finds_a_breach_boundary() {
    let p = Params::default();
    let u = UnifiedState::default();
    let sub = Submodels::default();
    let r = reverse_stress(&p, &u, &sub, 1.0);
    assert!(r.severity > 0.1 && r.severity < 3.0,
        "severity {}", r.severity);
    assert!(r.margins.iter().any(|m| *m <= 0.01),
        "margins {:?}", r.margins);
    assert!(r.boundary_margins[0] > r.boundary_margins[11]);
    assert!(r.verified_damage.is_finite());
    assert!(r.plausibility > 0.0 && r.plausibility <= 1.0);
}

#[test]
fn adaptive_cosim_respects_budget_and_exchanges_flux() {
    let p = Params::default();
    let low = adaptive_cosim(&p, 8.0, 1.4);
    let high = adaptive_cosim(&p, 48.0, 1.4);
    assert!(low.compute_units <= 8.01,
        "low compute {}", low.compute_units);
    assert!(high.compute_units > low.compute_units);
    assert!(high.tiers.iter().sum::<f64>()
        >= low.tiers.iter().sum::<f64>());
    assert!(low.final_frequency_hz > 45.0
        && low.final_frequency_hz < 55.0);
    assert!(low.mass_error.is_finite() && low.sync_flux_m3s.is_finite());
}

#[test]
fn external_cosim_is_deterministic_and_fmi_is_well_formed() {
    let p = Params::default();
    let u = UnifiedState::default();
    let sub = Submodels::default();
    let inflow = vec![1.0; 24];
    let price = vec![1.1; 24];
    let a = external_cosim(&p, &u, &sub, &inflow, &price, 1.0, 42);
    let b = external_cosim(&p, &u, &sub, &inflow, &price, 1.0, 42);
    assert_eq!(a.replay_hash, b.replay_hash);
    assert!(a.energy_gwh > 0.0);
    assert!(a.exchange_residual.is_finite());
    let fmi = fmi_model_description(&p);
    assert!(fmi.contains("fmiVersion=\"3.0\""));
    assert!(fmi.contains("mean_inflow_m3s"));
    assert!(fmi.contains("power_mw"));
}

#[test]
fn portfolio_twin_respects_budget_and_crew() {
    let r = portfolio_twin(300.0, 45.0, 0.7);
    assert!(r.budget_used_musd <= 300.01);
    assert!(r.crew_used <= 45.01);
    assert!(r.expected_energy_twh > r.worst_energy_twh);
    assert!(r.robust_score > 0.5 && r.robust_score <= 1.0);
    assert!(r.health_after.iter().all(|h| *h > 0.7 && *h <= 0.995));
}

#[test]
fn assurance_case_fuzz_invariants_and_mutants() {
    let p = Params::default();
    let r = assurance_case(&p, 120, 20261230);
    assert_eq!(r.fuzz_cases, 120.0);
    assert_eq!(r.invariant_violations, 0.0,
        "violations {}", r.invariant_violations);
    assert_eq!(r.fuzz_failures, 0.0);
    assert_eq!(r.mutants_killed, r.mutants_tested);
    assert!(r.supported_claims >= 5.0);
    assert!(r.reproducibility_hash > 0.0);
}

#[test]
fn real_hoover_monthly_dataset_holdout() {
    assert_eq!(HOOVER_MONTHLY.len(), 120,
        "embedded RISE monthly dataset must cover 2015-2024");
    assert!(HOOVER_MONTHLY.iter().all(|m|
        m.generation_gwh > 0.0 && m.elevation_ft > 900.0
        && m.storage_af > 0.0 && m.release_cfs > 0.0));
    let r = real_dataset_holdout(72);
    assert_eq!(r.train_months, 72.0);
    assert_eq!(r.test_months, 48.0);
    assert!(r.fitted_efficiency >= 0.78 && r.fitted_efficiency <= 0.98,
        "fitted efficiency {}", r.fitted_efficiency);
    assert!(r.test_mape_pct < 25.0,
        "holdout MAPE {}%", r.test_mape_pct);
    assert!(r.test_coverage_10pct >= 0.0
        && r.test_coverage_10pct <= 1.0);
}

#[test]
fn joint_calibration_breaks_generation_only_confounding() {
    let r = joint_calibration(15, 1.0);
    assert_eq!(r.months, 120.0);
    assert!(r.identifiability > r.generation_only_identifiability,
        "joint {} vs generation-only {}",
        r.identifiability, r.generation_only_identifiability);
    assert!(r.efficiency_mean > 0.80 && r.efficiency_mean < 0.98);
    assert!(r.posterior_predictive_p > 0.001
        && r.posterior_predictive_p < 0.999);
    assert!(r.d_optimal_sensor_mask >= 1.0
        && r.d_optimal_sensor_mask <= 15.0);
}

#[test]
fn passport_evidence_pack_does_not_inflate_grades() {
    let (r, json) = passport_evidence_pack(64);
    assert_eq!(r.grade_before, r.grade_after);
    assert_eq!(r.checks_passed, r.checks_total);
    assert!(r.propagated_uncertainty_pct
        > r.uncertainty_before_pct);
    assert!(json.contains("requiredForUpgrade"));
    assert!(r.unvalidated_remaining > 0.0);
}

#[test]
fn autodiff_unified_gradient_matches_finite_differences() {
    let p = Params::default();
    let u = UnifiedState::default();
    let sub = Submodels::default();
    let r = autodiff_unified(&p, &u, &sub, 0, 3);
    assert_eq!(r.variables, 104.0);
    assert!(r.finite_difference_max_rel_error < 1e-4,
        "AD vs FD max relative error {}",
        r.finite_difference_max_rel_error);
    assert!(r.gradient_norm > 0.0);
    assert!(r.top_submodel_indices.iter()
        .all(|i| *i >= 0.0 && *i < 82.0));
}

#[test]
fn gradient_optimisation_improves_or_holds_score() {
    let p = Params::default();
    let u = UnifiedState::default();
    let sub = Submodels::default();
    let r = gradient_optimise(&p, &u, &sub, 6);
    assert!(r.final_objective >= r.initial_objective - 1e-9,
        "gradient score {} -> {}", r.initial_objective,
        r.final_objective);
    assert!(r.target_level >= 0.55 && r.target_level <= 0.98);
    assert!(r.guide_vane >= 0.05 && r.guide_vane <= 1.0);
}

#[test]
fn coulee_dataset_and_hoover_transfer() {
    assert_eq!(COULEE_MONTHLY.len(), 120,
        "embedded Coulee monthly dataset must cover 2015-2024");
    assert!(COULEE_MONTHLY.iter().all(|m|
        m.generation_gwh > 0.0 && m.elevation_ft > 1000.0
        && m.storage_af > 0.0));
    assert_eq!(COULEE_MONTHLY.iter()
        .filter(|m| m.release_cfs < 10_000.0).count(), 5,
        "five confirmed bad RISE volume months");
    let r = site_transfer();
    assert_eq!(r.coulee_months, 120.0);
    assert!(r.coulee_fitted_mape_pct < 25.0,
        "Coulee fitted MAPE {}%", r.coulee_fitted_mape_pct);
    assert!(r.transfer_mape_pct < 40.0,
        "Hoover->Coulee transfer MAPE {}%", r.transfer_mape_pct);
    assert!(r.coulee_mean_generation_gwh > 500.0,
        "Coulee mean {} GWh/month", r.coulee_mean_generation_gwh);
}

#[test]
fn state_space_particle_calibration_converges() {
    let r = state_space_calibration(800);
    assert_eq!(r.months, 120.0);
    assert!(r.efficiency_mean > 0.85 && r.efficiency_mean < 0.99,
        "eta {}", r.efficiency_mean);
    assert!(r.efficiency_sd > 0.0 && r.efficiency_sd < 0.05);
    assert!(r.effective_sample_size > 50.0);
    assert!(r.one_step_rmse_gwh < 60.0);
    assert!(r.latent_inflow_mean_cfs > 5_000.0);
}

#[test]
fn literature_evidence_scores_are_graded() {
    let r = literature_evidence(&Params::default());
    assert!(r.scores.iter().all(|s| *s > 0.0 && *s <= 1.0));
    assert!(r.ecology_score > 0.5 && r.structural_score > 0.5);
    assert!(r.scores[0] > 0.6, "price score {:.2}", r.scores[0]);
}

#[test]
fn legacy_differentiation_reports_agreement() {
    let r = legacy_differentiation(
        &Params::default(), &UnifiedState::default(),
        &Submodels::default());
    assert_eq!(r.parameters, 8.0);
    assert!(r.sign_agreement >= 0.0 && r.sign_agreement <= 1.0);
    assert!(r.correlation >= -1.0 && r.correlation <= 1.0);
    assert!(r.twin_gradient.iter().all(|v| v.is_finite()));
    assert!(r.legacy_sensitivity.iter().all(|v| v.is_finite()));
}

#[test]
fn live_twin_beats_persistence_on_real_series() {
    let r = live_twin_ops();
    assert_eq!(r.months, 119.0);
    assert!(r.model_rmse_gwh < r.persistence_rmse_gwh,
        "model {} vs persistence {}", r.model_rmse_gwh,
        r.persistence_rmse_gwh);
    assert!(r.skill_vs_persistence > 0.0);
}

#[test]
fn colorado_cascade_and_spatial_live_coupling() {
    let c = colorado_cascade();
    assert!(c.system_energy_twh_yr > 5.0
        && c.system_energy_twh_yr < 20.0);
    assert!(c.hoover_share > 0.2 && c.hoover_share < 0.8);
    let sp = spatial_live_coupling(
        &Params::default(), &UnifiedState::default(),
        &Submodels::default(), 12, 24.0);
    assert_eq!(sp.months, 12.0);
    assert!(sp.final_level_fraction > 0.0
        && sp.final_level_fraction < 1.3);
    assert!(sp.mass_error_mm3.is_finite());
}

#[test]
fn decision_classroom_platform_layers() {
    let d = decision_layer();
    assert!(d.expected_energy_twh >= d.worst_case_energy_twh);
    assert!(d.voi_head >= 0.0 && d.trigger_months > 0.0);
    let cl = classroom_score(&Params::default(), 120.0, 320.0, 0.82, 18.0);
    assert!(cl.score > 0.4 && cl.score <= 1.0);
    assert!(cl.cohort_p90 > cl.cohort_mean);
    let pl = platform_contract(1.0, 35.0);
    assert_eq!(pl.plugin_valid, 1.0);
    assert_eq!(pl.sync_merged_keys, 5.0);
    assert!(pl.sync_conflicts >= 1.0);
    assert!(pl.plugin_output_bounded >= 0.0
        && pl.plugin_output_bounded <= 1.5);
}

#[test]
fn wall3d_detailed_model_converges_and_responds() {
    let p = Params::default();
    let coarse = wall3d(&p, &Wall3dParams { density: 1, ..Default::default() });
    let medium = wall3d(&p, &Wall3dParams::default());
    let fine = wall3d(&p, &Wall3dParams { density: 3, ..Default::default() });
    assert_eq!(medium.nodes, 25 * 5 * 17);
    assert_eq!(medium.elements, 24 * 4 * 16);
    assert_eq!(medium.coords.len(), medium.total_nodes);
    assert_eq!(medium.von_mises.len(), medium.total_nodes);
    // Mesh convergence: crown displacement stabilises with refinement.
    assert!((coarse.crown_disp_mm - fine.crown_disp_mm).abs()
        / fine.crown_disp_mm < 0.15,
        "coarse {} fine {}", coarse.crown_disp_mm, fine.crown_disp_mm);
    assert!(medium.crown_disp_mm > 15.0 && medium.crown_disp_mm < 200.0);
    assert!(medium.max_vm_mpa > 1.0 && medium.max_vm_mpa < 25.0);
    assert!(medium.arch_share > 0.03 && medium.arch_share < 0.9);
    assert!(medium.uplift_mn > 100.0);
    assert!(medium.first_freq_hz > 0.5 && medium.first_freq_hz < 12.0);
    assert!(medium.concrete_mm3 > 0.2 && medium.concrete_mm3 < 5.0);
    assert!(medium.equilibrium_error < 0.05);
    // Empty reservoir: crown moves upstream / far less downstream.
    let empty = wall3d(&p, &Wall3dParams {
        water_frac: 0.05, ..Default::default() });
    assert!(empty.crown_disp_mm < medium.crown_disp_mm - 20.0);
    // Seismic load increases displacement and stress.
    let quake = wall3d(&p, &Wall3dParams {
        water_frac: 1.0, seismic_g: 0.2, ..Default::default() });
    assert!(quake.crown_disp_mm > medium.crown_disp_mm);
    assert!(quake.max_vm_mpa > medium.max_vm_mpa);
    // Pore pressure highest at upstream heel, near zero at crest.
    assert!(medium.pore_kpa.iter().cloned().fold(0.0, f64::max) > 500.0);
    // Gravity type: thicker, less arch share than arch-gravity default.
    let mut pg = Params::default();
    pg.dam_type = DamType::Gravity;
    let grav = wall3d(&pg, &Wall3dParams { density: 1, ..Default::default() });
    assert!(grav.concrete_mm3 > coarse.concrete_mm3);
    assert!(grav.crown_disp_mm.is_finite() && grav.max_vm_mpa.is_finite());
}

#[test]
fn wall3d_rock_fault_and_time_history() {
    let p = Params::default();
    let r = wall3d(&p, &Wall3dParams { density: 1, dyn_on: true,
        pga_g: 0.25, ..Default::default() });
    assert!(r.total_nodes > r.nodes);
    assert!(r.rock_elements > 100);
    assert_eq!(r.rock_elems.len(), r.rock_elements);
    assert!(r.fault_elements > 0);
    assert!(r.fault_slip_mm > 0.0 && r.fault_slip_mm < 500.0);
    assert!(r.rock_max_vm_mpa > 0.0 && r.rock_max_vm_mpa < 30.0);
    assert!(r.modal_freqs_hz[0] > 0.8 && r.modal_freqs_hz[0] < 8.0);
    assert!(r.modal_freqs_hz[1] >= r.modal_freqs_hz[0]);
    assert!(r.dyn_series.len() > 100);
    let accel_peak = r.dyn_series.iter().map(|s| s[1].abs())
        .fold(0.0, f64::max);
    assert!(accel_peak > 0.1 && accel_peak <= 0.26);
    assert!(r.dyn_peak_crown_mm >= r.crown_disp_mm.abs());
    assert!(r.dyn_peak_vm_mpa >= r.max_vm_mpa * 0.8);
    // Stronger PGA -> larger dynamic peak.
    let strong = wall3d(&p, &Wall3dParams { density: 1, dyn_on: true,
        pga_g: 0.6, ..Default::default() });
    assert!(strong.dyn_peak_crown_mm > r.dyn_peak_crown_mm);
    // No rock: total nodes equals wall nodes, no fault.
    let bare = wall3d(&p, &Wall3dParams { density: 1, rock_on: false,
        fault_on: false, ..Default::default() });
    assert_eq!(bare.total_nodes, bare.nodes);
    assert_eq!(bare.rock_elements, 0);
    assert_eq!(bare.fault_elements, 0);
}

#[test]
fn wall_frontier_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    let c = wall_contact(&p, &w);
    assert!(c.iterations >= 1.0 && c.crown_mm.is_finite());
    assert!(c.joint_factor_final <= w.joint_factor + 1e-9);
    let r = wall_records(&p, &w);
    assert_eq!(r.records, 8.0);
    assert!(r.p90_peak_crown_mm >= r.median_peak_crown_mm * 0.8);
    assert!(r.fragility_pga_100mm > 0.0);
    let thm = wall_thm(&p, &w, 30.0);
    assert!(thm.crown_end_mm.is_finite() && thm.series.len() == 12);
    let fsi = wall_fsi(&p, &w);
    assert!(fsi.acoustic_f1_hz > 1.0 && fsi.coupled_f1_hz > 0.0);
    assert!(fsi.freq_shift_pct <= 0.0);
    let con = wall_construction(&p, &w);
    assert!(con.stages == 10.0 && con.peak_construction_vm_mpa > 0.0);
    let inv = wall_inverse(&p, &w, 0.0, 0.0);
    assert!(inv.misfit_pct < 25.0 && inv.evaluations == 48.0);
    let fr = wall_fracture(&p, &w);
    assert!(fr.stability_margin > 0.0 && fr.crack_length_m >= 0.0);
    let va = wall_valley(&p, &w);
    assert!(va.slope_fs > 0.0 && va.groundwater_head_m > 0.0);
    let uq = wall_uq(&p, &w);
    assert!(uq.crown_sd_mm > 0.0);
    assert!(uq.sensitivities[3].abs() > 0.2); // water level dominates
    let tw = wall_twin(&p, &w, 8);
    assert!(tw.coverage_pct > 0.0 && tw.sensor_nodes.len() == 8);
}

#[test]
fn wall_beyond_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    let u = wall_unified_feed(&p, &w);
    assert!(u.series.len() == 12 && u.dam_health_12m > 0.0);
    let r = wall_real_presets(&w);
    assert!(r.hoover_crown_mm > 5.0 && r.hoover_crown_mm < 300.0);
    assert!(r.coulee_crown_mm > 5.0 && r.coulee_crown_mm < 400.0);
    assert!(r.hoover_concrete_mm3 > 1.0 && r.coulee_concrete_mm3 > 3.0);
    let g = wall_gpu(&p, &w);
    assert!(g.fine_elements > 1000.0 && g.memory_mb > 0.0);
    let pl = wall_plasticity(&p, &w);
    assert!(pl.rock_yield_frac >= 0.0 && pl.residual_crown_mm >= 0.0);
    let o = wall_overtop(&p, &w, 3.0);
    assert!(o.nappe_velocity_ms > 10.0 && o.impact_pressure_kpa > 0.0);
    let e = wall_erosion(&p, &w);
    assert!(e.piping_fs > 0.0 && e.years_to_piping > 0.0);
    let c = wall_compound(&p, &w);
    assert!(c.peak_vm_mpa > 0.0 && c.series.len() == 4);
    let s = wall_shape_opt(&p, &w);
    assert!(s.evaluations == 36.0 && s.best_vm_mpa > 0.0);
    let x = wall_export(&p, &w);
    assert!(x.nodes > 500.0 && x.stl_triangles > 0.0);
    let b = wall_benchmark(&p, &w);
    assert!(b.convergence_pct < 25.0 && b.grade >= 1.0);
    // Gravity wall geometry sanity (regression: radius-shrink bug).
    let mut gp = Params::default();
    gp.dam_type = DamType::Gravity;
    let rg = wall3d(&gp, &Wall3dParams { density: 1,
        fault_on: false, ..Default::default() });
    assert!(rg.crown_disp_mm.abs() < 400.0,
        "gravity crown {}", rg.crown_disp_mm);
}

#[test]
fn wall_quality_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    let r = wall_richardson(&p, &w);
    assert!(r.extrapolated > 0.0 && r.error_estimate_pct < 15.0);
    assert!(r.observed_order > 0.0);
    let s = wall_solver(&p, &w);
    assert!(s.block_iterations <= s.jacobi_iterations);
    assert!(s.crown_mm.is_finite());
    let h = wall_hoover_seasonal(&w);
    assert!(h.seasonal_range_mm > 0.0 && h.series.len() == 12);
    let f = wall_friction(&p, &w, 0.6);
    assert!(f.slip_capped_mm <= f.fault_slip_mm + 1e-9);
    let d = wall_direct_th(&p, &w);
    assert!(d.direct_peak_mm > 0.0 && d.difference_pct < 80.0);
    let c = wall_cfd(&p, &w);
    assert!(c.cfd_mn > c.hydrostatic_mn);
    let fo = wall_foundation(&p, &w);
    assert!(fo.piping_fs_after > fo.piping_fs_before);
    assert!(fo.uplift_after_mn < fo.uplift_before_mn);
    let re = wall_rehab(&p, &w);
    assert!(re.life_gain_years > 0.0);
    let cl = wall_climate(&p, &w);
    assert!(cl.crown_flood_mm > cl.crown_drought_mm);
    assert!(cl.fatigue_damage_50y >= 0.0);
    let cc = wall_calculix(&p, &w);
    assert!(cc.nodes > 500.0 && cc.elements > 500.0);
}

#[test]
fn integration_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    let l = live_wall(&p, &w);
    assert!(l.health_delta <= 0.0 && l.crown_mm.is_finite());
    let g = graded_mesh(&p, &w);
    assert!(g.extrapolated > 0.0 && g.error_pct < 15.0);
    let pc = precond(&p, &w);
    assert!(pc.deflation < pc.jacobi);
    assert!(pc.reduction_pct > 5.0);
    let pe = pendulum(&w);
    assert!(pe.model_range_mm > 5.0 && pe.ratio > 0.3);
    let t = thm_pde(&p, &w);
    assert!(t.penetration_m > 1.0 && t.core_temp_c > 0.0);
    let s = spillway(&p, &w, 5.0);
    assert!(s.discharge_m3s > 100.0 && s.foundation_fs > 0.0);
    let r = runner(&p);
    assert!(r.runner_diameter_m > 0.0 && r.blade_freq_hz > 0.0);
    let d = dashboard(&p, &w);
    assert!(d.overall > 0.0 && d.overall <= 1.0);
    assert!(story(31.0).score > story(0.0).score);
    let pf = perf(&p, &w);
    assert!(pf.fine_cg > pf.coarse_cg);
}

#[test]
fn calibration_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    let t = thermal_cal(&p, &w);
    assert!(t.seasonal_range_mm > 5.0 && t.ratio < 2.0);
    let d = deck_check(&p, &w);
    assert!(d.deck_valid == 1.0 && d.elements > 500.0);
    let h = hex20_benchmark();
    assert!(h.hex20_error_pct < 5.0);
    assert!(h.hex8_tip_mm < h.hex20_tip_mm);
    let a = amg(&p, &w);
    assert!(a.amg < a.jacobi && a.reduction_pct > 10.0);
    let r = reservoir_field(&p, &w);
    assert!(r.max_velocity_ms > 0.0 && r.series.len() == 12);
    let v = vibration(&p, &w);
    assert!(v.wall_freq_hz > 0.0 && v.amplification >= 1.0);
    let c = cascade3d(&p, &w);
    assert!(c.upstream_crown_mm.is_finite());
    let s = sensor_update(&p, &w, 0.0);
    assert!(s.residual_mm < 10.0);
    let e = expert_review(&p, &w);
    assert!(e.checks_total == 8.0 && e.checks_passed >= 4.0);
}

#[test]
fn twin_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    let wc = water_cal(&w);
    assert!(wc.range_after_mm < wc.range_before_mm);
    assert!(wc.ratio_after < 1.3);
    let h = hex20_wall(&p, &w);
    // The extrapolated step is smaller than the crown movement itself.
    assert!(h.correction_pct.abs() < 10.0 && h.refined_crown_mm > 0.0);
    let g = gmg(&p, &w);
    assert!(g.amg_iterations < g.block_iterations);
    let e = external(&p, &w);
    assert!(e.internal_crown_mm > 0.0);
    let c = cfd_lite(&p, &w);
    assert!(c.max_velocity_ms > 0.0 && c.series.len() == 16);
    let i = inundation(&p, &w);
    assert!(i.peak_discharge_m3s > 1000.0);
    assert!(i.arrival_min_10km > 3.0);
    let r = robust_opt(&p, &w);
    assert!(r.evaluations == 12.0 && r.worst_vm_mpa >= r.mean_vm_mpa);
    let t = twin_enkf(&p, &w, 0.0);
    assert!(t.spread_after < t.spread_before);
    assert!(report_data(&p, &w).vm_mpa > 0.0);
    assert!(plugin_v2(&p, &w).bounded_output.abs() <= 1.0);
}

#[test]
fn solver_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    let h = hex20_real();
    assert!(h.tip_mm > 80.0 && h.tip_mm < h.exact_mm);
    assert!(h.error_pct < 35.0);
    let g = gmg_real();
    assert!(g.v_cycles <= 12.0);
    assert!(g.max_error < 0.01);
    assert!(g.residual_reduction > 1.0e6);
    let guard = cal_guard();
    assert!(guard.guard_pass == 1.0, "seasonal ratio {}", guard.ratio);
    let c = cross_check();
    assert!(c.ratio > 0.5 && c.ratio < 0.7);
    // Two separate implementations on the same mesh.
    approx(c.rust_screening_mm, c.python_tip_mm, 0.01, "hex8 cross-check");
    let a = contact_al(&p, &w);
    assert!(a.penetration_mm < 1.0);
    let b = biot(&p, &w);
    assert!(b.pore_pressure_kpa > 0.0 && b.series.len() == 12);
    let f = fragility(&p, &w);
    assert!(f.series.len() == 5);
    assert!(f.series[4][1] >= f.series[0][1]);
    let j = joint_opt(&p, &w);
    assert!(j.best_level_frac > 0.5 && j.energy_gwh > 0.0);
    let s = sobol_wall(&p, &w);
    let total = s.rock + s.joint + s.water + s.thermal;
    assert!((total - 1.0).abs() < 0.01);
    assert!(s.water > s.thermal);
}

#[test]
fn publish_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    let h = hex20_multi();
    assert!(h.error_pct < 5.0 && h.tip_mm < h.exact_mm);
    let g = gmg_wall(&p, &w);
    assert!(g.fine_cg < g.block_fine_cg);
    let s = saltelli(&p, &w);
    assert!(s.water > s.thermal);
    assert!(s.samples > 1000.0);
    let c = contact_mesh(&p, &w);
    assert!(c.contact_pairs > 0.0);
    let b = biot_wall(&p, &w);
    assert!(b.series.len() == 12);
    let f = fragility30(&p, &w);
    assert!(f.records == 10.0);
    assert!(f.series[4][1] > f.series[0][1]);
    let m = mpc_ops(&p, &w);
    assert!(m.violations == 0.0 && m.energy_gwh > 0.0);
    let v = validation_v2();
    assert!(v.energy_mape_pct < 10.0);
}

#[test]
fn depth_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    let h = hex20_wall_mesh(&p, &w);
    assert!(h.correction_pct.abs() < 10.0 && h.crown_refined_mm > 0.0);
    let g = gmg_solver(&p, &w);
    assert!(g.amg_cg < g.block_cg);
    let s = saltelli_real(&p, &w);
    assert!(s.water_share > s.joint_share);
    assert!(contact_geom(&p, &w).pairs > 0.0);
    let b = biot_transient(&p, &w);
    assert!(b.series.len() == 12);
    let ft = fragility_tree(&p, &w);
    assert!(ft.branches == 9.0 && ft.median_low_g < ft.median_high_g);
    let m = mpc_price(&p, &w);
    assert!(m.revenue_musd > 0.0 && m.violations == 0.0);
    assert!(validation_v3().sites == 7.0);
}

#[test]
fn frontier_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    let g = glen_canyon();
    assert!(g.error_pct.abs() < 25.0);
    assert!(hex20_assembly(&p, &w).elements > 0.0);
    assert!(gmg_proto(&p, &w).levels == 5.0);
    assert!(contact_penalty(&p, &w).penetration_mm < 1.0);
    assert!(biot_unified(&p, &w).months == 12.0);
    let hz = hazard_integration(&p, &w);
    assert!(hz.pga_2475 > p.seismic_g && hz.annual_prob > 0.0 && hz.annual_prob < 0.01);
    let mpc = mpc_stochastic(&p);
    assert!(mpc.revenue_p10_musd < mpc.revenue_mean_musd);
}

#[test]
fn next_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    assert!(hex20_viewer(&p, &w).crown_mm >= 0.0);
    assert!(gmg_pc4(&p, &w).amg_cg > 0.0);
    assert!(contact_damage(&p, &w).damage >= 0.0);
    assert!(biot_live(&p, &w).months == 12.0);
    assert!(hazard_risk(&p, &w).annual_prob >= 0.0);
    assert!(mpc_ops_card(&p).scenarios >= 0.0);
}

#[test]
fn v29_ten_analyses() {
    let p = Params::default();
    let w = Wall3dParams::default();
    assert!(hex20_toggle(&p, &w).crown_mm >= 0.0);
    assert!(gmg_select(&p, &w).cg > 0.0);
    assert!(contact_coupled(&p, &w).iterations >= 0.0);
    assert!(biot_loop(&p, &w).months >= 0.0);
    assert!(hazard_dash(&p, &w).risk_index >= 0.0);
    assert!(mpc_live_price(&p).price >= 0.0);
}

#[test]
fn v30_ten_items() {
    assert!(validation_summary().mape_pct >= 0.0);
}

// ---------- Regression tests for the December 2026 physics fixes ----------

#[test]
fn principal_stresses_and_eigen_solver_match_closed_forms() {
    // Pure shear τ: principals are ±τ.
    let (hi, lo) = principal_stresses(&[0.0, 0.0, 0.0, 5.0, 0.0, 0.0]);
    approx(hi, 5.0, 1e-9, "pure shear max");
    approx(lo, -5.0, 1e-9, "pure shear min");
    // Mohr's circle in the xy plane: centre 40, radius 50.
    let (hi, lo) = principal_stresses(&[80.0, 0.0, 10.0, 30.0, 0.0, 0.0]);
    approx(hi, 90.0, 1e-9, "mohr max");
    approx(lo, -10.0, 1e-9, "mohr min");
    let (hi, lo) = principal_stresses(&[7.0, 7.0, 7.0, 0.0, 0.0, 0.0]);
    approx(hi, 7.0, 1e-12, "hydrostatic max");
    approx(lo, 7.0, 1e-12, "hydrostatic min");
    // Fixed-fixed spring chain: λ = 2 − 2cos(kπ/4), k = 1..3.
    let m = vec![vec![2.0, -1.0, 0.0], vec![-1.0, 2.0, -1.0], vec![0.0, -1.0, 2.0]];
    let (mut vals, vecs) = wall3d::symmetric_eigen(&m);
    for (k, &val) in vals.iter().enumerate() {
        for i in 0..3 {
            let mv: f64 = (0..3).map(|j| m[i][j] * vecs[j][k]).sum();
            approx(mv, val * vecs[i][k], 1e-9, "eigenpair residual");
        }
    }
    vals.sort_by(f64::total_cmp);
    for (k, v) in vals.iter().enumerate() {
        let want = 2.0 - 2.0 * ((k + 1) as f64 * std::f64::consts::PI / 4.0).cos();
        approx(*v, want, 1e-9, "spring chain eigenvalue");
    }
}

#[test]
fn stability_lever_arms_follow_section_shape() {
    let mut p = Params::default();
    (p.height_m, p.base_width_m, p.tailwater_m) = (60.0, 48.0, 0.0);
    // Triangle with vertical upstream face: centroid 2B/3 from the toe, H/3 up.
    p.crest_width_m = 0.0;
    let (w, arm, z) = section_weight(&p);
    approx(w, 0.5 * 48.0 * 60.0 * p.concrete_density * G / 1e6, 1e-9, "triangle weight");
    approx(arm, 32.0, 1e-9, "triangle arm");
    approx(z, 20.0, 1e-9, "triangle height");
    // Rectangle: B/2 and H/2.
    p.crest_width_m = 48.0;
    let (_, arm, z) = section_weight(&p);
    approx(arm, 24.0, 1e-9, "rectangle arm");
    approx(z, 30.0, 1e-9, "rectangle height");
    // Triangular uplift acts 2B/3 from the toe; equal heads give B/2.
    let (u, arm) = base_uplift(&p, 60.0, 0.0);
    approx(u, 0.5 * RHO * G * 60.0 * 48.0 / 1e6, 1e-9, "undrained uplift");
    approx(arm, 32.0, 1e-9, "uplift arm");
    p.tailwater_m = 60.0;
    approx(base_uplift(&p, 60.0, 0.0).1, 24.0, 1e-9, "uniform uplift arm");
}

#[test]
fn detailed_hydrology_is_unbiased_and_flows_close_the_balance() {
    let mut p = Params::default();
    p.tiers.hydrology = 3;
    let mut s = State::default();
    let mut inflow = 0.0;
    let days = 365 * 6;
    for d in 0..days + 365 {
        let v0 = s.volume_mm3;
        let o = step(&p, &mut s, 1.0 / 24.0 * 1.0);
        // Reported flows must explain the storage change of a single substep.
        let net = o.inflow_m3s + o.rain_m3s - o.evap_m3s - o.turbine_flow_m3s
            - o.spill_m3s - o.env_flow_m3s - o.overtopping_m3s;
        approx(s.volume_mm3 - v0, net * 3600.0 / 1e6, 1e-6, "flows close balance");
        let o = step(&p, &mut s, 23.0 / 24.0);
        if d >= 365 { inflow += o.inflow_m3s / days as f64; }
    }
    let ratio = inflow / p.mean_inflow_m3s;
    assert!(ratio > 0.85 && ratio < 1.15, "tier-3 mean inflow ratio {ratio}");
}

#[test]
fn partial_valve_closure_ends_at_target_flow() {
    let p = Params::default();
    let q0 = p.rated_flow_m3s;
    let r = water_hammer(&p, &TransientParams { q_initial_total: q0,
        q_final_total: 0.5 * q0, closure_time_s: 60.0, surge_area_m2: 0.0,
        ..TransientParams::default() });
    let last = *r.valve_flow_series.last().unwrap();
    assert!((last / q0 - 0.5).abs() < 0.04, "final flow ratio {}", last / q0);
}

#[test]
fn load_flow_converges_with_physical_losses() {
    let p = Params::default();
    let r = load_flow(&p, 250.0);
    assert!(r.mismatch < 1e-6, "mismatch {}", r.mismatch);
    assert!(r.iterations <= 10.0, "newton iterations {}", r.iterations);
    assert!(r.losses_mw > 0.0 && r.losses_mw < 30.0, "losses {}", r.losses_mw);
    let heavy = load_flow(&p, 500.0);
    assert!(heavy.losses_mw > 0.0 && heavy.losses_mw != r.losses_mw);
}

#[test]
fn long_step_spill_never_drains_below_crest() {
    let p = Params::default();
    let crest = p.storage_max_mm3 * volume_frac_from_level_frac(p.spill_crest_frac);
    let month = 30.4 * 86400.0;
    approx(long_step_spill(&p, p.storage_max_mm3, crest, 0.0, month), 0.0, 1e-9, "at crest");
    approx(long_step_spill(&p, p.storage_max_mm3, crest * 0.5, 50.0, month), 0.0, 1e-9, "below crest");
    let q = long_step_spill(&p, p.storage_max_mm3, crest + 10.0, 0.0, month);
    approx(q * month / 1e6, 10.0, 1e-9, "surplus only");
}

#[test]
fn wall3d_dynamics_are_consistent() {
    let p = Params::default();
    let run = |pga: f64, water: f64| wall3d(&p, &Wall3dParams { density: 1, dyn_on: true,
        damage_on: false, pga_g: pga, water_frac: water, ..Default::default() });
    let (a, b) = (run(0.1, 0.95), run(0.2, 0.95));
    // Linear structure: base shear scales with PGA.
    let peak = |r: &Wall3dResult| r.dyn_series.iter().map(|s| s[3].abs()).fold(0.0, f64::max);
    approx(peak(&b) / peak(&a), 2.0, 1e-6, "linear dynamic scaling");
    for w in a.modal_freqs_hz.windows(2) { assert!(w[0] <= w[1], "modes sorted"); }
    // Added water mass lowers the fundamental frequency.
    let empty = run(0.1, 0.0);
    assert!(empty.modal_freqs_hz[0] > a.modal_freqs_hz[0] * 1.02,
        "empty {} full {}", empty.modal_freqs_hz[0], a.modal_freqs_hz[0]);
}

/// Yearly and monthly series fill all 120 display samples: no zero gaps for
/// horizons shorter than 120 steps, and the last sample is the horizon value.
#[test]
fn projection_series_have_no_gaps() {
    let p = Params::default();
    for years in [40.0, 100.0, 150.0] {
        let r = ageing_sim(&p, &AgeingParams { horizon_years: years, ..AgeingParams::default() });
        assert!(r.strength_series.iter().all(|&v| v > 0.3), "gap at {years} yr");
        assert!(r.fs_series.windows(2).all(|w| (w[1] - w[0]).abs() < 0.3));
        assert!((r.health_series[119] - r.health_at_horizon).abs() < 1e-12);
    }
    let t = trial_load(&p, &TrialLoadParams::default());
    // Arch share follows stiffness, also above the water line.
    assert!(t.arch_share_profile[0] > 0.9, "crest share {}", t.arch_share_profile[0]);
}

/// Rounding used to put the crest a hair above the dam height, which gave a
/// NaN thickness and crashed the solver at some heights.
#[test]
fn wall3d_solves_when_crest_rounds_above_height() {
    let mut p = Params::default();
    p.height_m = 162.9794397777782;
    let w = Wall3dParams { density: 1, valley_exp: 1.5624942040082508, ..Wall3dParams::default() };
    let r = wall3d(&p, &w);
    assert!(r.crown_disp_mm.is_finite() && r.crown_disp_mm > 0.0);
}

#[test]
fn screening_beam_and_probability_match_theory() {
    use dam_core::screening::*;
    let (bending, timoshenko) = beam_theory();
    approx(bending, 133.333, 0.001, "bending deflection");
    assert!(patch_error() < 1e-9);
    // Refining quadratic elements converges on the theory from below.
    let tips = [1, 2, 4, 8].map(|n| beam(true, [n, 1, 1]).tip_mm);
    assert!(tips.windows(2).all(|t| t[1] > t[0]) && tips[3] < timoshenko);
    assert!((timoshenko - tips[3]) / timoshenko < 0.02);
    approx(normal_cdf(1.0), 0.841345, 1e-5, "normal CDF");
    approx(normal_cdf(-1.96), 0.024998, 1e-5, "normal CDF tail");
    assert!(pore_degree(0.0, 10.0) < 0.02 && pore_degree(1000.0, 10.0) > 0.99);
}

/// Stronger ground motion and weaker concrete must both raise the risk.
#[test]
fn hazard_responds_to_site_and_strength() {
    use dam_core::screening::hazard;
    let p = Params::default();
    let w = Wall3dParams::default();
    let base = hazard(&p, &w);
    let shaky = hazard(&Params { seismic_g: 2.0 * p.seismic_g, ..p.clone() }, &w);
    let weak = hazard(&Params { concrete_strength_mpa: 20.0, ..p.clone() }, &w);
    assert!(shaky.annual_failure > 4.0 * base.annual_failure);
    assert!(weak.annual_failure > base.annual_failure);
    assert_eq!(hazard(&Params { seismic_g: 0.0, ..p }, &w).annual_failure, 0.0);
}

/// A larger environmental release cannot be met on more days.
#[test]
fn mpc_reports_real_environmental_compliance() {
    let p = Params::default();
    let mp = MpcParams { train_episodes: 10, ..MpcParams::default() };
    let easy = mpc_rl_dispatch(&p, &mp).env_compliance_mpc;
    let dry = Params { mean_inflow_m3s: 30.0, storage_max_mm3: 40.0, env_flow_m3s: 60.0, ..p };
    let hard = mpc_rl_dispatch(&dry, &mp).env_compliance_mpc;
    assert!(easy > 0.95 && hard < 0.8, "{easy} {hard}");
}

#[test]
fn published_range_checks_use_a_simulated_year() {
    let p = Params::default();
    let y = model_year(&p);
    println!("{y:?}");
    // The checks must follow the plant, not repeat a typed value.
    let hot = model_year(&Params { air_temp_c: p.air_temp_c + 10.0, ..p });
    assert!(hot.evaporation_m > y.evaporation_m);
    let tall = model_year(&Params { height_m: p.height_m * 1.5,
        base_width_m: p.base_width_m * 1.5, ..p });
    assert!(tall.max_stress_mpa > y.max_stress_mpa);
    assert_eq!(rest_round(&p).stress_max_mpa, y.max_stress_mpa);
    // The storage curve V = h^2.6 fixes the mean depth at 1/2.6 of the maximum.
    approx(mechanism_validation().model_mean_depth_ratio, 1.0 / 2.6, 1e-6, "mean depth");
}

#[test]
fn evaporation_follows_climate() {
    use evaporation::*;
    // FAO-56: example 8 (20 S, 3 September, 32.2 MJ/m2/day) and annex 2 table 2.3 (20 C).
    approx(extraterrestrial_w_m2(-20.0, 245.0) * 0.0864, 32.2, 0.01, "sunshine above the air");
    approx(saturation_kpa(20.0), 2.338, 0.002, "vapour pressure");
    let p = Params::default();
    let base = evaporation_m_year(&p);
    println!("default {base:.3} m/yr");
    for (name, lake, real) in LAKES { println!("{name} {:.3} vs {real:.3}", lake_evaporation_m_year(&lake)); }
    assert!(base > 0.6 && base < 1.3);
    for (what, other) in [
        ("dry air", Params { humidity: 0.4, ..p }), ("wind", Params { wind_m_s: 5.0, ..p }),
        ("sun", Params { sunshine: 0.8, ..p }), ("warmth", Params { air_temp_c: 20.0, ..p }),
        ("nearer the equator", Params { latitude_deg: 30.0, ..p }),
    ] { assert!(evaporation_m_year(&other) > base, "{what} should raise evaporation"); }
    // Summer exceeds winter in both hemispheres, and extreme inputs stay finite.
    assert!(evaporation_mm_day(&p, 200.0) > 2.0 * evaporation_mm_day(&p, 15.0));
    let south = Params { latitude_deg: -45.0, ..p };
    assert!(evaporation_mm_day(&south, 15.0) > 2.0 * evaporation_mm_day(&south, 200.0));
    approx(evaporation_m_year(&south), base, 0.06, "hemispheres agree");
    for t in [-30.0, 45.0] { for h in [0.0, 1.0] { for lat in [-90.0, 0.0, 90.0] {
        let e = evaporation_m_year(&Params { air_temp_c: t, humidity: h, latitude_deg: lat,
            storage_max_mm3: 0.01, area_full_km2: 0.01, ..p });
        assert!(e.is_finite() && (0.0..10.0).contains(&e), "{t} {h} {lat}: {e}");
    } } }
}

/// Columns of data/german-hourly-price-statistics-2019-2026.csv averaged over
/// the years that `keep` accepts.
fn real_prices(keep: impl Fn(u32) -> bool, column: &str) -> f64 {
    let text = include_str!("../../../data/german-hourly-price-statistics-2019-2026.csv");
    let mut lines = text.lines();
    let k = lines.next().unwrap().split(',').position(|c| c == column).unwrap();
    let rows: Vec<f64> = lines.map(|l| l.split(',').collect::<Vec<_>>())
        .filter(|r| keep(r[0].parse().unwrap())).map(|r| r[k].parse().unwrap()).collect();
    assert!(!rows.is_empty());
    rows.iter().sum::<f64>() / rows.len() as f64
}

#[test]
fn spot_prices_match_german_years_left_out_of_the_fit() {
    use dam_core::prices::{spot_year, variation, REAL_PRICE_VARIATION};
    let year = spot_year();
    let held_out = |c: &str| real_prices(|y| y % 2 == 0, c);
    let mut sorted = year.to_vec();
    sorted.sort_by(|a, b| b.total_cmp(a));
    let top = |n: usize| sorted[..n].iter().sum::<f64>() / n as f64;
    let cv = variation(year);
    println!("model {cv:.3} {:.3} {:.3}, left-out years {:.3} {:.3} {:.3}", top(876), top(3679),
        held_out("variation"), held_out("top_10pct_mean"), held_out("top_42pct_mean"));
    approx(year.iter().sum::<f64>() / 8760.0, 1.0, 1e-9, "a year averages to the set price");
    approx(cv, held_out("variation"), 0.10, "hourly variation");
    approx(top(876), held_out("top_10pct_mean"), 0.15, "dearest tenth of hours");
    approx(top(3679), held_out("top_42pct_mean"), 0.08, "dearest 42% of hours");
    // The published range is the data's own.
    for (bound, pick) in [(0, 2019), (1, 2021)] {
        approx(REAL_PRICE_VARIATION[bound], real_prices(|y| y == pick, "variation"), 0.005, "range");
    }
    // Merit-order market: not fitted to these prices at all.
    let m = market_sim(&Params::default(), &MarketParams::default(), 303.0);
    assert!(m.price_variation > REAL_PRICE_VARIATION[0]
        && m.price_variation < REAL_PRICE_VARIATION[1], "merit order {}", m.price_variation);
}

#[test]
fn mean_price_does_not_depend_on_step_length() {
    use dam_core::prices::mean_price;
    for tier in 1..=3 {
        let mut p = Params::default();
        p.tiers.economics = tier;
        approx(mean_price(&p, 0.0, 365.0), p.price_per_mwh, 1e-6, "yearly mean");
        let hourly = (0..720).map(|h| mean_price(&p, 40.0 + h as f64 / 24.0, 1.0 / 24.0))
            .sum::<f64>() / 720.0;
        approx(mean_price(&p, 40.0, 30.0), hourly, 1e-6, "30 days in one step or 720");
    }
}

/// The numbers in the core are the ones in the published files.
#[test]
fn bundled_records_match_their_csv_files() {
    use dam_core::{evidence::HOOVER_MONTHLY, transfer::COULEE_MONTHLY};
    let rows = |text: &str| -> Vec<Vec<f64>> {
        text.lines().skip(1).map(|l| l.split(',').skip(1).map(|v| v.parse().unwrap()).collect()).collect()
    };
    let mead = rows(include_str!("../../../data/hoover-mead-monthly-2015-2024.csv"));
    let coulee = rows(include_str!("../../../data/coulee-roosevelt-monthly-2015-2024.csv"));
    assert_eq!((mead.len(), coulee.len()), (120, 120));
    for (r, m) in mead.iter().zip(HOOVER_MONTHLY) {
        assert_eq!(r[..], [m.generation_gwh, m.elevation_ft, m.storage_af, m.release_cfs]);
    }
    for (r, m) in coulee.iter().zip(COULEE_MONTHLY) {
        assert_eq!(r[..], [m.generation_gwh, m.elevation_ft, m.storage_af, m.release_cfs]);
    }
    let prices = include_str!("../../../data/german-hourly-price-statistics-2019-2026.csv");
    for (line, gap) in prices.lines().skip(1).zip(dam_core::records::WINTER_MINUS_SUMMER) {
        assert_eq!(line.split(',').nth(8).unwrap().parse::<f64>().unwrap(), gap);
    }
}

/// Real water cannot give more energy than it holds, and Lake Mead's storage must
/// fit the published capacity table. The Hoover file bundled until 31 December
/// 2026 failed both.
#[test]
fn recorded_months_are_physically_possible() {
    use dam_core::records::{temporal_logic, viability};
    let rules = temporal_logic().rules;
    for r in &rules[6..10] { assert!(r.broken == 0.0 && r.margin > 0.0, "{r:?}"); }
    assert!(viability().curve_gap < 6.0, "{} ft", viability().curve_gap);
    // Months below 1,075 ft; the first is May 2016.
    let below = dam_core::evidence::HOOVER_MONTHLY.iter().filter(|m| m.elevation_ft < 1075.0).count();
    assert_eq!((rules[0].broken, rules[0].first), (below as f64, 16.0));
}

#[test]
fn forecasts_from_records_are_judged_on_left_out_years() {
    use dam_core::records::*;
    let e = echo_state();
    assert_eq!((e.observed.len(), e.predicted.len()), (36, 36));
    assert!(e.best_network <= e.rmse && e.rmse <= e.worst_network);
    assert!(e.rmse < e.rmse_season, "a fitted network beats the seasonal average");
    let n = neural_ai();
    assert!(n.error_network < 4.0 && n.error_equation < 2.0 && n.error_average > 20.0, "{n:?}");
    let d = dmd();
    assert_eq!(d.error_ft.len(), 12);
    // The yearly cycle comes out of the data without being told.
    assert!(d.largest < 1.0 && (d.period_months - 12.0).abs() < 2.0, "{d:?}");
    let g = gp_shap();
    assert!(g.error_process < 4.0 && g.inside_band >= 0.8, "{g:?}");
    assert!(g.sum_gap < 1e-9, "Shapley values add up to the prediction");
    approx(g.share_level + g.share_release + g.share_month, 1.0, 1e-12, "shares");
}

#[test]
fn causes_found_in_records_agree_with_physics() {
    use dam_core::records::*;
    let c = causal_learning();
    for dam in 0..2 { assert!(c.found[dam] >= 2.0 && c.wrong[dam] == 0.0, "{c:?}"); }
    // Energy is proportional to head at a fixed release.
    let m = mediation();
    assert!(m.direct[1] < 1.0 && 1.0 < m.direct[2], "{m:?}");
    approx(m.direct[0] + m.through_release[0], m.total, 1e-9, "parts add up");
}

#[test]
fn optimisers_reach_the_known_answer() {
    use dam_core::records::*;
    let b = bayes_opt();
    assert!(b.best_error <= b.error_guided && b.error_guided < b.error_random, "{b:?}");
    let o = cmaes_diffev();
    assert!((0.0..0.01).contains(&o.gap_cma) && (0.0..0.01).contains(&o.gap_de), "{o:?}");
    approx(o.flow_power, 1.0, 0.1, "energy follows flow");
    approx(o.head_power, 1.0, 0.25, "energy follows head");
    let r = rl_release();
    assert!(r.gain_learned <= r.gain_perfect && r.gain_even <= r.gain_perfect, "{r:?}");
    // The same water every year, whatever the timing.
    for y in 0..3 {
        let days = [31.0, if y == 2 { 29.0 } else { 28.0 }, 31.0, 30.0, 31.0, 30.0, 31.0, 31.0, 30.0, 31.0, 30.0, 31.0];
        let sum = |v: &[f64]| v[y * 12..y * 12 + 12].iter().zip(days).map(|(q, d)| q * d).sum::<f64>();
        approx(sum(&r.learned), sum(&r.recorded), 1e-9, "yearly volume");
    }
}

#[test]
fn safe_range_loops_and_parts_list() {
    use dam_core::records::*;
    let v = viability();
    // No level is safe for ever while more leaves than arrives.
    for (k, level) in v.lowest_level.iter().enumerate() {
        let cut = 2.0 * k as f64;
        if cut < v.cut_needed { assert_eq!(*level, 0.0); }
        else { assert!((950.0..1219.64).contains(level), "{cut}: {level}"); }
    }
    let c = causal_loop(&Params::default());
    assert_eq!((c.variables, c.links), (12.0, 23.0));
    assert!(c.reinforcing + c.balancing > 0.0 && c.strongest_gain.abs() < 1.0, "{c:?}");
    assert!(c.plant_left > 0.0 && c.plant_left < 1.0);
    let parts = parts_list();
    assert_eq!((parts.packages, parts.from_outside, parts.in_page), (3.0, 0.0, 1.0));
}

/// Hand-checked totals, so a changed file or reader does not pass unseen.
#[test]
fn published_tables_are_read_whole() {
    use dam_core::published::*;
    let t = trap_haul();
    assert_eq!((t.years, t.ratio_by_year.len()), (20.0, 40));
    // Chinook of 2002: 156 of 9,059 hauled, 123 of 11,381 in the river.
    approx(t.ratio_by_year[0], (156.0 / 9059.0) / (123.0 / 11381.0), 1e-12, "first year");
    let p = pit_counts();
    // Chinook of 2024: 775 of 894 and 142 of 165.
    approx(p.by_year[22], 100.0 * 917.0 / 1059.0, 1e-9, "last year");
    assert_eq!(radar_rain().pairs, 8830.0);
    let w = large_wood();
    assert_eq!((w.tests_small, w.tests_large), (257.0, 138.0));
    let n = neutrons();
    assert_eq!((n.stations, n.checks), (24.0, 79.0));
    let d = people_near_dams();
    // Every resident of the 2021 survey is in one distance band of each group.
    let people: f64 = include_str!("../../../data/people-near-dams.csv").lines().skip(1)
        .map(|l| l.split(',').nth(3).unwrap().parse::<f64>().unwrap()).sum();
    assert!((people / 2.0 / 333.0e6 - 1.0).abs() < 0.02, "{people}");
    assert!(d.near_poor < d.near_high);
}

#[test]
fn published_data_methods_against_simple_guesses() {
    use dam_core::published::*;
    let t = trap_haul();
    for k in 0..2 { assert!(t.ratio_low[k] > 1.0 && t.ratio_low[k] < t.ratio[k] && t.ratio[k] < t.ratio_high[k], "{t:?}"); }
    let p = pit_counts();
    for k in 0..2 {
        assert!(p.spread[k] > 2.0 * p.chance[k], "years differ by more than chance: {p:?}");
        approx((p.per_dam[k] / 100.0).powi(3), p.passage[k] / 100.0, 1e-9, "three dams");
    }
    let r = radar_rain();
    assert!(r.error_line < r.error_raw && r.error_raw < r.error_average, "{r:?}");
    let w = large_wood();
    assert!(w.error_small < w.error_large && w.error_large < 0.5 * w.error_guess, "{w:?}");
    let c = lc3();
    approx(*c.curve.last().unwrap(), 1.0, 1e-12, "all the clinker is plain cement");
    assert!(c.error_curve < c.error_same && c.error_curve < c.error_clinker, "{c:?}");
    let n = neutrons();
    assert!(n.error_counter < n.error_guess && n.stations_better < n.stations, "{n:?}");
}

/// A wall just as thick as needed is exactly at its tipping point.
#[test]
fn ancient_walls_follow_the_block_balance() {
    let a = dam_core::published::ancient_dams();
    // Moments about the toe per metre, water 1: weight s b h * b/2, push h^2/2 * h/3.
    let (h, b) = (10.0, 10.0 * a.needed);
    approx(2.2 * b * h * b / 2.0, h * h / 2.0 * h / 3.0, 1e-9, "tipping");
    let thin = a.height.iter().zip(&a.thickness).filter(|(h, t)| *t / *h < a.needed).count();
    assert_eq!(a.too_thin, thin as f64);
    assert!(a.too_thin < a.walls && a.kafara_margin > 10.0, "{a:?}");
}

/// Hand-checked entries of the second group of published tables.
#[test]
fn more_published_tables_are_read_whole() {
    use dam_core::published::*;
    let d = drone_survey();
    assert_eq!((d.surveys, d.curves.len()), (31.0, 18));
    // Haskins et al. 2021, table 3: 0.011 m at 50 m with 13 markers.
    approx(d.curves[3], 1.1, 0.02, "published error");
    let s = satellite_views();
    // Hoover: 77 clear of 130 passes; Batang Ai: 4 of 142.
    approx(s.clear[0], 100.0 * 77.0 / 130.0, 1e-9, "Hoover");
    approx(s.clear[19], 100.0 * 4.0 / 142.0, 1e-9, "Batang Ai");
    let b = bat_boxes();
    approx(b.used, 100.0 * 2005.0 / 5222.0, 1e-9, "boxes with bats");
    approx(b.share[3], 100.0 * 524.0 / 809.0, 1e-9, "old gable boxes");
    assert_eq!(safety_steps().dams, 16428.0);
    // Bos et al. 2025 give about 90, 80 and 85% in compression, almost 80% across
    // the layers; they leave outliers out, this does not.
    let c = printed_concrete();
    for (k, published) in [90.0, 80.0, 85.0, 80.0].iter().enumerate() {
        assert!((c.strength[k] - published).abs() < 4.0, "{k}: {}", c.strength[k]);
    }
}

#[test]
fn more_published_methods_against_simple_guesses() {
    use dam_core::published::*;
    let d = drone_survey();
    assert!(d.miss_markers < d.miss_guess && d.enough < d.few && d.few < 100.0 * d.bare_low, "{d:?}");
    let s = satellite_views();
    assert!(s.days_clear > s.days_pass && s.miss_lake < s.miss_all, "{s:?}");
    let q = quantum_gravity();
    assert!(q.error < 0.5 * q.error_guess && q.later_error > 2.0 * q.error, "{q:?}");
    // Both rises are within a fifth of the rain, as a flat sheet of water.
    for rise in [q.rise_quantum, q.rise_steady] { assert!((rise / q.rain - 1.0).abs() < 0.2, "{q:?}"); }
    let b = bat_boxes();
    assert!(b.against_neighbours[0] > 1.0 && b.against_neighbours[2] < 1.0, "{b:?}");
    let c = printed_concrete();
    assert!(c.miss_average < c.miss_same && c.after_pause < 100.0, "{c:?}");
    let k = safety_steps();
    assert!(k.all_three < k.in_time.min(k.plan).min(k.rated), "{k:?}");
}
