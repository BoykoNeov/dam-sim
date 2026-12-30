//! Raw WebAssembly ABI — no wasm-bindgen. JS writes inputs into the input
//! buffer, calls `dam_step`, reads outputs + updated state from the output
//! buffer. Index layouts are mirrored in `web/app.js` (IN / OUT constants);
//! keep the two in sync.
//!
//! Input:  0 dt_days, 1 dam_type, 2 height, 3 crest_len, 4 base_width,
//! 5 crest_width, 6 arch_radius, 7 arch_angle, 8 concrete_density,
//! 9 strength_mpa, 10 friction, 11 drain_eff, 12 tailwater, 13 spill_width,
//! 14 spill_crest_frac, 15 penstock_len, 16 penstock_diam, 17 rough_mm,
//! 18 turbine_type, 19 units, 20 rated_flow, 21 guide_vane, 22 demand_mw,
//! 23 price, 24 catchment_km2, 25 mean_inflow, 26 seasonality, 27 storminess,
//! 28 storage_max_mm3, 29 area_full_km2, 30 env_flow, 31 target_level_frac,
//! 32 air_temp, 33 seismic_g, 34 discount_rate, 35 carbon_price,
//! 36..43 tiers (hydrology, structure, hydrodynamics, turbine, electrical,
//! management, maintenance, economics),
//! 44..57 state (volume, time_days, turbine_health, dam_health, cum_energy,
//! cum_revenue, cum_cost, soil, snowpack, sediment, freq_dev, penstock_flow,
//! concrete_temp, operating_hours).
//!
//! Output: see `write_outputs` order; state is echoed at 100..113 so the
//! caller can persist it (and run a second state for A/B comparison).

use crate::{step, DamType, Outputs, Params, State, Tiers, TurbineType};

const IN_LEN: usize = 2048;
const OUT_LEN: usize = 131072; // labs + detailed 3D wall node fields
static mut INPUT: [f64; IN_LEN] = [0.0; IN_LEN];
static mut OUTPUT: [f64; OUT_LEN] = [0.0; OUT_LEN];

#[no_mangle]
pub extern "C" fn dam_input_ptr() -> *mut f64 {
    core::ptr::addr_of_mut!(INPUT) as *mut f64
}
#[no_mangle]
pub extern "C" fn dam_output_ptr() -> *mut f64 {
    core::ptr::addr_of_mut!(OUTPUT) as *mut f64
}

fn tier(v: f64) -> u8 { v.clamp(0.0, 3.0) as u8 }

#[no_mangle]
pub extern "C" fn dam_step() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = Params {
        dam_type: DamType::from_i32(i[1] as i32),
        height_m: i[2], crest_len_m: i[3], base_width_m: i[4], crest_width_m: i[5],
        arch_radius_m: i[6], arch_angle_deg: i[7],
        concrete_density: i[8], concrete_strength_mpa: i[9],
        friction_coeff: i[10], drain_effectiveness: i[11],
        tailwater_m: i[12], spill_width_m: i[13], spill_crest_frac: i[14],
        penstock_len_m: i[15], penstock_diam_m: i[16], penstock_rough_mm: i[17],
        turbine_type: TurbineType::from_i32(i[18] as i32),
        units: i[19], rated_flow_m3s: i[20], guide_vane: i[21],
        demand_mw: i[22], price_per_mwh: i[23],
        catchment_km2: i[24], mean_inflow_m3s: i[25], inflow_seasonality: i[26],
        storminess: i[27], storage_max_mm3: i[28], area_full_km2: i[29],
        env_flow_m3s: i[30], target_level_frac: i[31], air_temp_c: i[32],
        seismic_g: i[33], discount_rate: i[34], carbon_price: i[35],
        tiers: Tiers {
            hydrology: tier(i[36]), structure: tier(i[37]), hydrodynamics: tier(i[38]),
            turbine: tier(i[39]), electrical: tier(i[40]), management: tier(i[41]),
            maintenance: tier(i[42]), economics: tier(i[43]),
        },
    };
    let mut s = State {
        volume_mm3: i[44], time_days: i[45], turbine_health: i[46], dam_health: i[47],
        cum_energy_mwh: i[48], cum_revenue: i[49], cum_cost: i[50],
        soil_moisture: i[51], snowpack_mm: i[52], sediment_mm3: i[53],
        freq_dev_hz: i[54], penstock_flow: i[55], concrete_temp_c: i[56],
        operating_hours: i[57],
    };
    let o = step(&p, &mut s, i[0]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    write_outputs(b, &o);
    b[100] = s.volume_mm3; b[101] = s.time_days; b[102] = s.turbine_health;
    b[103] = s.dam_health; b[104] = s.cum_energy_mwh; b[105] = s.cum_revenue;
    b[106] = s.cum_cost; b[107] = s.soil_moisture; b[108] = s.snowpack_mm;
    b[109] = s.sediment_mm3; b[110] = s.freq_dev_hz; b[111] = s.penstock_flow;
    b[112] = s.concrete_temp_c; b[113] = s.operating_hours;
}

fn write_outputs(b: &mut [f64; OUT_LEN], o: &Outputs) {
    let v = [
        o.level_m, o.level_frac, o.area_km2, o.volume_mm3,              // 0-3
        o.inflow_m3s, o.rain_m3s, o.evap_m3s, o.snowmelt_m3s,           // 4-7
        o.turbine_flow_m3s, o.spill_m3s, o.env_flow_m3s, o.overtopping_m3s, // 8-11
        o.gross_head_m, o.penstock_loss_m, o.net_head_m, o.penstock_velocity, // 12-15
        o.turbine_type_used, o.turbine_eta, o.generator_eta, o.transformer_eta, // 16-19
        o.power_mw, o.installed_mw, o.capacity_factor,                  // 20-22
        o.hydraulic_power_mw, o.penstock_loss_mw, o.turbine_loss_mw, o.electrical_loss_mw, // 23-26
        o.freq_hz, o.demand_met_frac,                                   // 27-28
        o.hydrostatic_force_mn_per_m, o.uplift_mn_per_m, o.weight_mn_per_m, // 29-31
        o.sliding_fs, o.overturning_fs, o.base_stress_max_mpa, o.base_stress_min_mpa, // 32-35
        o.arch_stress_mpa, o.thermal_stress_mpa, o.max_stress_mpa, o.stress_safety, // 36-39
        o.concrete_volume_m3,                                           // 40
        o.cavitation_index, o.vibration_mm_s, o.spill_velocity,         // 41-43
        o.jump_conjugate_depth_m, o.jump_energy_loss_frac,              // 44-45
        o.capex, o.opex_per_year, o.revenue_rate_per_day,               // 46-48
        o.npv, o.payback_years, o.lcoe_per_mwh, o.price_now,            // 49-52
        o.turbine_health, o.dam_health, o.rul_years,                    // 53-55
        o.sediment_frac, o.warnings,                                    // 56-57
        o.rule_target_frac, o.guide_vane_used,                          // 58-59
        o.energy_step_mwh, o.mass_balance_error_mm3,                    // 60-61
        o.compute_cost, o.substeps,                                     // 62-63
    ];
    b[..v.len()].copy_from_slice(&v);
}

// ---- Round 2 labs: transient / governor / shallow-water / FEM ----
// Extra inputs (same buffer, indices 58+):
//  58 closure_time_s 59 wall_mm 60 surge_area 61 rating_mpa 62 closure_law
//  63 q_initial_total 64 q_final_total 65 reservoir_head_m
//  66 kp 67 ki 68 kd 69 droop 70 inertia_h 71 servo_rate 72 load_step_frac
//  73 gov_mode 74 freq_step_hz 75 gov_duration_s 76 power0_mw 77 installed_mw
//  78 swe_mode 79 swe_inflow 80 swe_duration 81 manning_n
//  82 fem_youngs_gpa 83 fem_poisson 84 fem_water_depth 85 fem_foundation_ratio
// Outputs (per lab call, from 120): documented in web/app.js lab readers.

use crate::{fem_section, governor_sim, shallow_water, water_hammer, FemParams,
            GovernorParams, SweParams, TransientParams};

fn read_params(i: &[f64]) -> Params {
    Params {
        dam_type: DamType::from_i32(i[1] as i32),
        height_m: i[2], crest_len_m: i[3], base_width_m: i[4], crest_width_m: i[5],
        arch_radius_m: i[6], arch_angle_deg: i[7],
        concrete_density: i[8], concrete_strength_mpa: i[9],
        friction_coeff: i[10], drain_effectiveness: i[11],
        tailwater_m: i[12], spill_width_m: i[13], spill_crest_frac: i[14],
        penstock_len_m: i[15], penstock_diam_m: i[16], penstock_rough_mm: i[17],
        turbine_type: TurbineType::from_i32(i[18] as i32),
        units: i[19], rated_flow_m3s: i[20], guide_vane: i[21],
        demand_mw: i[22], price_per_mwh: i[23],
        catchment_km2: i[24], mean_inflow_m3s: i[25], inflow_seasonality: i[26],
        storminess: i[27], storage_max_mm3: i[28], area_full_km2: i[29],
        env_flow_m3s: i[30], target_level_frac: i[31], air_temp_c: i[32],
        seismic_g: i[33], discount_rate: i[34], carbon_price: i[35],
        tiers: Tiers::default(),
    }
}

#[no_mangle]
pub extern "C" fn dam_transient() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let tp = TransientParams {
        closure_time_s: i[58], wall_mm: i[59], surge_area_m2: i[60],
        rating_mpa: i[61], closure_law: i[62] as u8,
        q_initial_total: i[63], q_final_total: i[64], reservoir_head_m: i[65],
    };
    let r = water_hammer(&p, &tp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.wave_speed; b[121] = r.joukowsky_m; b[122] = r.max_head_m;
    b[123] = r.min_head_m; b[124] = r.max_pressure_mpa; b[125] = r.period_s;
    b[126] = r.steady_head_m; b[127] = r.rating_margin_frac;
    b[128] = r.column_separation as i32 as f64; b[129] = r.surge_dev_m;
    b[130] = r.duration_s;
    b[140..140 + 25].copy_from_slice(&r.max_profile);
    b[170..170 + 25].copy_from_slice(&r.min_profile);
    b[200..200 + 120].copy_from_slice(&r.valve_head_series);
    b[330..330 + 120].copy_from_slice(&r.valve_flow_series);
}

#[no_mangle]
pub extern "C" fn dam_governor() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let gp = GovernorParams {
        kp: i[66], ki: i[67], kd: i[68], droop_frac: i[69],
        inertia_h_s: i[70], servo_rate_per_s: i[71], load_step_frac: i[72],
        mode: i[73] as u8, freq_step_hz: i[74], duration_s: i[75],
        power0_mw: i[76], installed_mw: i[77],
        flow_total_m3s: i[63], head_m: i[65],
    };
    let r = governor_sim(&p, &gp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.nadir_hz; b[121] = r.peak_hz; b[122] = r.settling_s;
    b[123] = r.steady_hz; b[124] = r.max_gate; b[125] = r.min_gate;
    b[126] = r.tw_s; b[127] = r.final_power_mw; b[128] = r.duration_s;
    b[140..140 + 120].copy_from_slice(&r.freq_series);
    b[270..270 + 120].copy_from_slice(&r.gate_series);
    b[400..400 + 120].copy_from_slice(&r.power_series);
}

#[no_mangle]
pub extern "C" fn dam_swe() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let sp = SweParams {
        mode: i[78] as u8, inflow_m3s: i[79], duration_s: i[80],
        manning_n: i[81], reservoir_depth_m: 0.0, flat_terrain: false,
    };
    let r = shallow_water(&p, &sp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.max_depth_m; b[121] = r.inundated_km2; b[122] = r.front_x_m;
    b[123] = r.volume_m3; b[124] = r.max_velocity; b[125] = r.steps;
    b[126] = r.domain_len_m; b[127] = r.domain_wid_m;
    b[140..140 + r.peak_depth.len()].copy_from_slice(&r.peak_depth);
    let off = 140 + r.depth.len();
    b[off..off + r.terrain.len()].copy_from_slice(&r.terrain);
}

#[no_mangle]
pub extern "C" fn dam_fem() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let fp = FemParams {
        youngs_gpa: i[82], poisson: i[83], water_depth_m: i[84],
        foundation_ratio: i[85], include_uplift: true,
        mesh_nx: 14, mesh_ny: 18,
    };
    let r = fem_section(&p, &fp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.max_compressive_mpa; b[121] = r.max_tensile_mpa;
    b[122] = r.max_von_mises_mpa; b[123] = r.max_displacement_mm;
    b[124] = r.heel_stress_mpa; b[125] = r.toe_stress_mpa;
    b[126] = r.reaction_vertical_mn; b[127] = r.reaction_horizontal_mn;
    b[128] = r.nx as f64; b[129] = r.ny as f64;
    b[130] = r.node_x.len() as f64; b[131] = r.elem_nodes.len() as f64;
    // Layout: 140 node_x, then node_y, disp_x, disp_y (nn each),
    // then elem node triples (3*ne), elem von Mises (ne), elem pmax (ne).
    let nn = r.node_x.len();
    let ne = r.elem_nodes.len();
    let mut o = 140usize;
    b[o..o + nn].copy_from_slice(&r.node_x); o += nn;
    b[o..o + nn].copy_from_slice(&r.node_y); o += nn;
    b[o..o + nn].copy_from_slice(&r.disp_x); o += nn;
    b[o..o + nn].copy_from_slice(&r.disp_y); o += nn;
    for el in &r.elem_nodes {
        b[o] = el[0] as f64; b[o + 1] = el[1] as f64; b[o + 2] = el[2] as f64;
        o += 3;
    }
    b[o..o + ne].copy_from_slice(&r.elem_von_mises); o += ne;
    b[o..o + ne].copy_from_slice(&r.elem_principal_max);
}

// ---- Round 3 labs ----
// Inputs 86 pga_g 87 soil_factor 88 damping 89 fail_mode 90 defect_m
// 91 erodibility 92 gate_stuck_frac 93 flood_peak_mult 94 fail_duration_days
// 95 anomaly_type 96 anomaly_severity 97 sediment_yield 98 sediment_strategy
// 99 horizon_years 100 dredge_cost_per_m3
use crate::{failure_cascade, sediment_projection, seismic_analysis, surveillance,
            FailureParams, SedimentParams, SeismicParams};

#[no_mangle]
pub extern "C" fn dam_seismic() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let sp = SeismicParams {
        pga_g: i[86], soil_factor: i[87], damping_frac: i[88],
        duration_s: 20.0, water_depth_m: i[84], youngs_gpa: i[82],
    };
    let r = seismic_analysis(&p, &sp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.period_s; b[121] = r.sa_g; b[122] = r.crest_accel_g;
    b[123] = r.base_shear_mn; b[124] = r.westergaard_mn;
    b[125] = r.sliding_fs; b[126] = r.overturning_fs;
    b[127] = r.yield_accel_g; b[128] = r.newmark_disp_mm; b[129] = r.damage_code;
    b[140..200].copy_from_slice(&r.spectrum);
    b[210..330].copy_from_slice(&r.accel_series[..120]);
    b[340..460].copy_from_slice(&r.disp_series[..120]);
}

#[no_mangle]
pub extern "C" fn dam_failure() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let fp = FailureParams {
        mode: i[89] as u8, defect_m: i[90], erodibility: i[91],
        gate_stuck_frac: i[92], flood_peak_mult: i[93],
        duration_days: i[94], initial_level_frac: i[84] / p.height_m.max(1.0),
    };
    let r = failure_cascade(&p, &fp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.failed as i32 as f64; b[121] = r.time_to_failure_h;
    b[122] = r.peak_outflow_m3s; b[123] = r.released_mm3;
    b[124] = r.warning_time_h; b[125] = r.max_level_frac;
    b[126] = r.final_breach_width_m;
    b[140..260].copy_from_slice(&r.level_series);
    b[270..390].copy_from_slice(&r.outflow_series);
    b[400..520].copy_from_slice(&r.breach_series);
}

#[no_mangle]
pub extern "C" fn dam_surveillance() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    // State: dam_health at input 47; level passed at 84.
    let r = surveillance(&p, i[84], i[47], i[95] as u8, i[96], p.air_temp_c);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.overall; b[121] = r.seepage_ls; b[122] = r.uplift_ratio;
    b[140..150].copy_from_slice(&r.values);
    b[150..160].copy_from_slice(&r.expected);
    b[160..170].copy_from_slice(&r.status);
}

#[no_mangle]
pub extern "C" fn dam_sediment() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let sp = SedimentParams {
        yield_t_km2_yr: i[97], strategy: i[98] as u8,
        horizon_years: i[99], dredge_cost_per_m3: i[100],
    };
    let r = sediment_projection(&p, &sp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.trap_eff; b[121] = r.annual_deposit_mm3;
    b[122] = r.life_to_80pct_years; b[123] = r.life_to_50pct_years;
    b[124] = r.life_to_20pct_years; b[125] = r.capacity_at_horizon_frac;
    b[126] = r.strategy_cost_total;
    b[140..260].copy_from_slice(&r.capacity_series);
}

// ---- Round 4 labs ----
// Inputs 101 pump_mw 102 usable_mm3 103 lower_mm3 104 solar_penetration
// 105 eta_pump 106 eta_turbine 107 gas_price 108 market_carbon
// 109 renewable_penetration 110 reserve_frac 111 coordinated
// 112 cascade_flood_mult 113 travel_hours 114 passage_type 115 ramping_mw_h
// 116 start_cost 117 water_value. Installed/head via 77/65 as before.
use crate::{cascade_sim, ecology_assessment, market_sim, pumped_storage,
            unit_commitment, CascadeParams, CommitmentParams, EcologyParams,
            MarketParams, PumpedParams};

#[no_mangle]
pub extern "C" fn dam_pumped() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let pp = PumpedParams {
        pump_mw: i[101], gen_mw: i[77], eta_pump: i[105], eta_turbine: i[106],
        usable_storage_mm3: i[102], lower_storage_mm3: i[103],
        head_m: i[65], solar_penetration: i[104], days: 7,
    };
    let r = pumped_storage(&p, &pp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.revenue_optimal; b[121] = r.revenue_threshold;
    b[122] = r.round_trip_eff; b[123] = r.cycles;
    b[124] = r.energy_generated_mwh; b[125] = r.energy_pumped_mwh;
    b[140..308].copy_from_slice(&r.price_series);
    b[320..488].copy_from_slice(&r.storage_series);
    b[500..668].copy_from_slice(&r.power_series);
}

#[no_mangle]
pub extern "C" fn dam_market() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let mp = MarketParams {
        gas_price: i[107], carbon_price_mkt: i[108],
        renewable_penetration: i[109], reserve_frac: i[110],
    };
    let r = market_sim(&p, &mp, i[77]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.avg_price; b[121] = r.capture_price;
    b[122] = r.revenue_optimised; b[123] = r.revenue_baseload;
    b[124] = r.ancillary_revenue; b[125] = r.capacity_revenue;
    b[126] = r.energy_mwh; b[127] = r.dispatch_hours; b[128] = r.scarcity_hours;
    b[140..260].copy_from_slice(&r.price_duration);
    b[270..390].copy_from_slice(&r.daily_price);
    b[400..520].copy_from_slice(&r.daily_hydro_mw);
}

#[no_mangle]
pub extern "C" fn dam_cascade() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let cp = CascadeParams {
        coordinated: i[111] > 0.5, flood_mult: i[112], travel_hours: i[113],
    };
    let r = cascade_sim(&p, &cp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.total_energy_gwh;
    b[121] = r.energy_per_plant_gwh[0]; b[122] = r.energy_per_plant_gwh[1];
    b[123] = r.energy_per_plant_gwh[2];
    b[124] = r.total_spill_mm3; b[125] = r.outlet_peak_m3s;
    b[126] = r.inflow_peak_m3s; b[127] = r.peak_attenuation_frac;
    b[140..260].copy_from_slice(&r.inflow_series);
    b[270..390].copy_from_slice(&r.outlet_series);
}

#[no_mangle]
pub extern "C" fn dam_ecology() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let ep = EcologyParams {
        passage_type: i[114] as u8, ramping_mw_per_h: i[115], installed_mw: i[77],
    };
    let r = ecology_assessment(&p, &ep);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.tennant_class; b[121] = r.habitat_index;
    b[122] = r.passage_survival; b[123] = r.turbine_mortality;
    b[124] = r.population_index; b[125] = r.energy_loss_frac;
    b[126] = r.do_mg_l; b[127] = r.temp_deviation_c; b[128] = r.stranding_risk;
    b[140..181].copy_from_slice(&r.habitat_sweep);
    b[190..231].copy_from_slice(&r.energy_loss_sweep);
}

#[no_mangle]
pub extern "C" fn dam_commitment() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let cp = CommitmentParams {
        start_cost: i[116], water_value: i[117],
        demand_peak_mw: p.demand_mw, installed_mw: i[77],
    };
    let r = unit_commitment(&p, &cp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.cost_optimal; b[121] = r.cost_all_online;
    b[122] = r.starts; b[123] = r.avg_efficiency; b[124] = r.shortfall_mwh;
    b[140..164].copy_from_slice(&r.demand_series);
    b[170..194].copy_from_slice(&r.units_series);
    b[200..224].copy_from_slice(&r.efficiency_series);
}

// ---- Round 5 labs ----
// Inputs 118 placement_m3_day 119 lift_m 120 cement_kg 121 cooling
// 122 diversion_return_years 123 delta_t 124 precip_change 125 extreme_mult
// 126 climate_horizon 127 aar_reactivity 128 freeze_thaw 129 corrosion_mm_yr
// 130 rehab_strategy 131 rehab_year 132 ageing_horizon
use crate::{ageing_sim, climate_sim, construction_sim, AgeingParams,
            ClimateParams, ConstructionParams};

#[no_mangle]
pub extern "C" fn dam_construction() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let cp = ConstructionParams {
        placement_m3_day: i[118], lift_height_m: i[119], cement_kg_m3: i[120],
        cooling: i[121], diversion_return_years: i[122], placement_temp_c: 12.0,
    };
    let r = construction_sim(&p, &cp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.concrete_volume_m3; b[121] = r.duration_years;
    b[122] = r.first_power_years; b[123] = r.total_cost; b[124] = r.idc_frac;
    b[125] = r.peak_temp_c; b[126] = r.cracking_index;
    b[127] = r.diversion_exceedance_prob; b[128] = r.expected_delay_months;
    b[140..260].copy_from_slice(&r.progress_series);
    b[270..390].copy_from_slice(&r.cost_series);
    b[400..520].copy_from_slice(&r.temp_series);
}

#[no_mangle]
pub extern "C" fn dam_climate() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let cp = ClimateParams {
        delta_t_c: i[123], precip_change_frac: i[124], extreme_mult: i[125],
        horizon_years: i[126] as usize,
    };
    let r = climate_sim(&p, &cp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.mean_energy_base_gwh; b[121] = r.mean_energy_climate_gwh;
    b[122] = r.firm_energy_base_gwh; b[123] = r.firm_energy_climate_gwh;
    b[124] = r.spill_change_frac; b[125] = r.drought_years_base;
    b[126] = r.drought_years_climate; b[127] = r.inflow_change_frac;
    b[140..260].copy_from_slice(&r.energy_base_series);
    b[270..390].copy_from_slice(&r.energy_climate_series);
}

#[no_mangle]
pub extern "C" fn dam_ageing() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let ap = AgeingParams {
        aar_reactivity: i[127], freeze_thaw: i[128], corrosion_mm_yr: i[129],
        rehab_strategy: i[130] as u8, rehab_year: i[131], horizon_years: i[132],
    };
    let r = ageing_sim(&p, &ap);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.health_at_horizon; b[121] = r.strength_factor_at_horizon;
    b[122] = r.expansion_mm; b[123] = r.steel_loss_mm;
    b[124] = r.sliding_fs_at_horizon; b[125] = r.life_years; b[126] = r.rehab_cost;
    b[140..260].copy_from_slice(&r.health_series);
    b[270..390].copy_from_slice(&r.fs_series);
    b[400..520].copy_from_slice(&r.strength_series);
}

// ---- Beyond: stochastic hydrology ----
// Inputs 133 traces 134 years 135 cv 136 phi 137 firm_mw
use crate::{stochastic_hydrology, StochasticParams};

#[no_mangle]
pub extern "C" fn dam_stochastic() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let sp = StochasticParams {
        traces: i[133] as usize, years: i[134] as usize,
        cv: i[135], phi: i[136], firm_mw: i[137],
    };
    let r = stochastic_hydrology(&p, &sp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.mean_energy_gwh; b[121] = r.firm_energy_p90_gwh;
    b[122] = r.firm_energy_p95_gwh; b[123] = r.time_reliability;
    b[124] = r.volumetric_reliability; b[125] = r.resilience;
    b[126] = r.vulnerability_gwh; b[127] = r.max_drought_months;
    b[128] = r.env_compliance; b[129] = r.energy_hist_lo; b[130] = r.energy_hist_hi;
    b[140..152].copy_from_slice(&r.storage_band_p10);
    b[160..172].copy_from_slice(&r.storage_band_p50);
    b[180..192].copy_from_slice(&r.storage_band_p90);
    b[200..220].copy_from_slice(&r.energy_hist);
}

// ---- Beyond: NSGA-II optimisation ----
// Inputs 138 population 139 generations
use crate::{optimise_design, OptimiseParams};

#[no_mangle]
pub extern "C" fn dam_optimise() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let op = OptimiseParams {
        population: i[138] as usize, generations: i[139] as usize, seed: 7,
    };
    let r = optimise_design(&p, &op);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.front_size; b[121] = r.hypervolume;
    b[122] = r.hypervolume_initial; b[123] = r.feasible_frac;
    b[124] = r.knee_index; b[125] = r.evaluations;
    b[140..204].copy_from_slice(&r.height);
    b[210..274].copy_from_slice(&r.base_ratio);
    b[280..344].copy_from_slice(&r.storage);
    b[350..414].copy_from_slice(&r.rated_flow);
    b[420..484].copy_from_slice(&r.env_flow);
    b[490..554].copy_from_slice(&r.npv);
    b[560..624].copy_from_slice(&r.safety);
    b[630..694].copy_from_slice(&r.ecology);
}

// ---- Beyond: 3D FEM arch ----
// Inputs 140 water_level_frac 141 mesh_scale; material via 82-85
use crate::{fem3d_arch, Fem3dParams};

#[no_mangle]
pub extern "C" fn dam_fem3d() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let fp = Fem3dParams {
        youngs_gpa: i[82], poisson: i[83], foundation_ratio: i[85],
        water_level_frac: i[140], mesh_scale: i[141] as usize,
    };
    let r = fem3d_arch(&p, &fp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.max_displacement_mm; b[121] = r.crown_displacement_mm;
    b[122] = r.max_von_mises_mpa; b[123] = r.max_tensile_mpa;
    b[124] = r.arch_load_share; b[125] = r.abutment_thrust_mn;
    b[126] = r.foundation_reaction_mn; b[127] = r.gravity_max_vm_mpa;
    b[128] = r.gravity_crown_disp_mm; b[129] = r.nodes; b[130] = r.elements;
    b[131] = r.cg_iterations; b[132] = r.equilibrium_error;
    b[140..236].copy_from_slice(&r.vm_slice);
    b[240..264].copy_from_slice(&r.crown_profile);
}

// ---- Beyond: grid transient stability ----
// Inputs 142 fault_duration 143 fault_severity 144 pss_gain 145 loading
// 146 hydro_inertia_h
use crate::{grid_stability, GridParams};

#[no_mangle]
pub extern "C" fn dam_grid() {
    let i = unsafe { &*(&raw const INPUT) };
    let gp = GridParams {
        fault_duration_s: i[142], fault_severity: i[143], pss_gain: i[144],
        loading: i[145], hydro_inertia_h: i[146],
    };
    let r = grid_stability(&gp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.stable; b[121] = r.max_separation_deg;
    b[122] = r.critical_clearing_s; b[123] = r.damping_ratio;
    b[124] = r.peak_freq_dev_hz;
    b[140..380].copy_from_slice(&r.angle1);
    b[390..630].copy_from_slice(&r.angle2);
    b[640..880].copy_from_slice(&r.angle3);
    b[890..1130].copy_from_slice(&r.freq_dev);
}

// ---- Beyond: 2D sediment morphodynamics ----
// Inputs 147 grain_mm 148 flush_mode 149 morph_years; yield via 97
use crate::{morphodynamics, MorphParams};

#[no_mangle]
pub extern "C" fn dam_morph() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let mp = MorphParams {
        grain_mm: i[147], flush_mode: i[148] as u8, years: i[149],
        sed_yield_t_km2: i[97],
    };
    let r = morphodynamics(&p, &mp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.deposited_mm3; b[121] = r.capacity_loss_frac;
    b[122] = r.trap_efficiency; b[123] = r.delta_front_frac;
    b[124] = r.max_deposition_m; b[125] = r.near_dam_deposition_m;
    b[126] = r.exported_frac;
    b[140..1292].copy_from_slice(&r.bed_change);
    b[1300..1348].copy_from_slice(&r.profile_initial);
    b[1360..1408].copy_from_slice(&r.profile_final);
}

// ---- Final: trial load, relays, calibration ----
// Inputs 150 trial_level 151 temp_drop 152 joint_spacing 153 fault_location
// 154 pickup 155 tms 156 curve 157 breaker_ms 158 source_strength
// 159 series_length 160.. series values (monthly flows)
use crate::{calibrate_series, protection_relays, trial_load, RelayParams, TrialLoadParams};

#[no_mangle]
pub extern "C" fn dam_trial_load() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let tp = TrialLoadParams {
        water_level_frac: i[150], temp_drop_c: i[151], joint_spacing_m: i[152],
    };
    let r = trial_load(&p, &tp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.mean_arch_share; b[121] = r.max_arch_stress_mpa;
    b[122] = r.max_cantilever_stress_mpa; b[123] = r.joint_opening_mm;
    b[124] = r.crack_depth_m; b[125] = r.cracked_fs; b[126] = r.iterations;
    b[140..164].copy_from_slice(&r.arch_share_profile);
    b[170..194].copy_from_slice(&r.arch_stress_profile);
    b[200..224].copy_from_slice(&r.cant_stress_profile);
}

#[no_mangle]
pub extern "C" fn dam_relays() {
    let i = unsafe { &*(&raw const INPUT) };
    let rp = RelayParams {
        fault_location_frac: i[153], pickup_pu: i[154], tms: i[155],
        curve: i[156] as u8, breaker_ms: i[157], source_strength: i[158],
    };
    let r = protection_relays(&rp, 0.228);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fault_current_pu; b[121] = r.primary_trip_ms;
    b[122] = r.backup_trip_ms; b[123] = r.coordination_margin_ms;
    b[124] = r.distance_zone; b[125] = r.distance_trip_ms;
    b[126] = r.total_clearing_ms; b[127] = r.cct_margin_ms;
    b[140..200].copy_from_slice(&r.curve_current);
    b[210..270].copy_from_slice(&r.curve_time);
    b[280..340].copy_from_slice(&r.backup_time);
}

#[no_mangle]
pub extern "C" fn dam_calibrate() {
    let i = unsafe { &*(&raw const INPUT) };
    let n = (i[159] as usize).min(600);
    let series: Vec<f64> = i[160..160 + n].to_vec();
    let r = calibrate_series(&series);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.n; b[121] = r.mean_flow; b[122] = r.cv; b[123] = r.phi_annual;
    b[124] = r.seasonality; b[125] = r.peak_month; b[126] = r.q05;
    b[127] = r.q50; b[128] = r.q95; b[129] = r.nse_seasonal;
    b[140..152].copy_from_slice(&r.monthly_means);
    b[160..200].copy_from_slice(&r.fdc_observed);
    b[210..250].copy_from_slice(&r.fdc_model);
}

// ---- Frontier: nonlinear cracking FEM ----
// Inputs 700 overload 701 tensile_strength 702 fracture_energy 703 fault
use crate::{nonlinear_fem, NonlinearFemParams};

#[no_mangle]
pub extern "C" fn dam_nonlinear_fem() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let np = NonlinearFemParams {
        overload: i[700], tensile_strength_mpa: i[701],
        fracture_energy: i[702], fault_weakness: i[703], load_steps: 11,
    };
    let r = nonlinear_fem(&p, &np);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.cracked_fraction; b[121] = r.max_damage;
    b[122] = r.crest_disp_mm; b[123] = r.linear_crest_disp_mm;
    b[124] = r.failure_lambda; b[125] = r.residual_stiffness;
    b[140..392].copy_from_slice(&r.damage_map);
    b[400..424].copy_from_slice(&r.lambda_curve);
    b[430..454].copy_from_slice(&r.disp_curve);
}

// ---- Frontier: MPC + RL dispatch ----
// Inputs 704 horizon_days 705 train_episodes 706 forecast_skill
use crate::{mpc_rl_dispatch, MpcParams};

#[no_mangle]
pub extern "C" fn dam_mpc_rl() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let mp = MpcParams {
        horizon_days: i[704] as usize, train_episodes: i[705] as usize,
        forecast_skill: i[706],
    };
    let r = mpc_rl_dispatch(&p, &mp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.revenue_rule; b[121] = r.revenue_mpc; b[122] = r.revenue_rl;
    b[123] = r.spill_rule_mm3; b[124] = r.spill_mpc_mm3; b[125] = r.spill_rl_mm3;
    b[140..260].copy_from_slice(&r.storage_rule);
    b[270..390].copy_from_slice(&r.storage_mpc);
    b[400..520].copy_from_slice(&r.storage_rl);
    b[530..650].copy_from_slice(&r.price_series);
}

// ---- Frontier: QRA ----
// Inputs 707 population 708 town_distance 709 warning_hours 710 susceptibility
use crate::{quantitative_risk, QraParams};

#[no_mangle]
pub extern "C" fn dam_qra() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let qp = QraParams {
        population_at_risk: i[707], town_distance_km: i[708],
        warning_hours: i[709], erosion_susceptibility: i[710],
    };
    let r = quantitative_risk(&p, &qp);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.expected_annual_fatalities; b[121] = r.individual_risk;
    b[122] = r.alarp_zone; b[123] = r.breach_peak_m3s;
    b[124] = r.inundation_depth_m; b[125] = r.arrival_hours;
    b[140..144].copy_from_slice(&r.mode_prob);
    b[150..154].copy_from_slice(&r.mode_fatalities);
    b[160..168].copy_from_slice(&r.fn_n);
    b[170..178].copy_from_slice(&r.fn_f);
    b[180..184].copy_from_slice(&r.mitigation_eaf);
    b[190..194].copy_from_slice(&r.mitigation_icaf);
}

// ---- Frontier batch labs ----
// Inputs 711..727 (see web/app.js)
use crate::{carbon_accounting, decommissioning, digital_twin, evacuation,
    fsi_response, ice_loads, portfolio_optimisation, portfolio_risk,
    spillway_hydraulics, water_quality};

#[no_mangle]
pub extern "C" fn dam_fsi() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = fsi_response(&read_params(i), i[711]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.dry_period_s; b[121] = r.wet_period_s;
    b[122] = r.reservoir_resonance_hz; b[123] = r.peak_amplification;
    b[124] = r.peak_freq_hz;
    b[140..200].copy_from_slice(&r.freq_curve);
    b[210..270].copy_from_slice(&r.amp_curve);
    b[280..340].copy_from_slice(&r.compressible_amp_curve);
}
#[no_mangle]
pub extern "C" fn dam_spillway_hyd() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = spillway_hydraulics(&read_params(i), i[712], i[713]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.chute_velocity_ms; b[121] = r.inception_distance_m;
    b[122] = r.air_concentration; b[123] = r.min_cavitation_index;
    b[124] = if r.aerator_needed { 1.0 } else { 0.0 };
    b[125] = r.scour_depth_m; b[126] = r.vortex_rope_freq_hz;
    b[127] = r.vortex_rope_amplitude;
    b[140..180].copy_from_slice(&r.velocity_profile);
    b[190..230].copy_from_slice(&r.cavitation_profile);
}
#[no_mangle]
pub extern "C" fn dam_ice() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ice_loads(&read_params(i), i[714], i[715]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.ice_thickness_m; b[121] = r.thermal_thrust_kn_m;
    b[122] = r.thrust_vs_hydrostatic; b[123] = r.freeze_up_day;
    b[124] = r.frazil_blockage_prob;
    b[140..180].copy_from_slice(&r.thickness_curve);
}
#[no_mangle]
pub extern "C" fn dam_water_quality() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = water_quality(&read_params(i), i[716], i[717]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.surface_temp_c; b[121] = r.bottom_temp_c;
    b[122] = r.thermocline_depth_m; b[123] = r.bottom_do_mg_l;
    b[124] = r.chlorophyll_ug_l; b[125] = r.trophic_index;
    b[126] = r.ghg_t_co2e_per_mwh;
    b[140..170].copy_from_slice(&r.temp_profile);
}
#[no_mangle]
pub extern "C" fn dam_digital_twin() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = digital_twin(&read_params(i), i[718], i[719]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.rmse_raw; b[121] = r.rmse_filtered;
    b[122] = r.detection_delay_days; b[123] = r.false_alarms;
    b[140..260].copy_from_slice(&r.true_series);
    b[270..390].copy_from_slice(&r.raw_series);
    b[400..520].copy_from_slice(&r.filtered_series);
}
#[no_mangle]
pub extern "C" fn dam_portfolio() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = portfolio_optimisation(&read_params(i), i[720]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.revenue_independent; b[121] = r.revenue_coordinated;
    b[122] = r.energy_independent_gwh; b[123] = r.energy_coordinated_gwh;
    b[124] = r.spill_independent_mm3; b[125] = r.spill_coordinated_mm3;
}
#[no_mangle]
pub extern "C" fn dam_decommission() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = decommissioning(&read_params(i), i[721], i[722] * 1e6);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.removal_cost; b[121] = r.rehab_cost;
    b[122] = r.sediment_released_mm3; b[123] = r.turbidity_months;
    b[124] = r.habitat_recovery_years; b[125] = r.npv_remove;
    b[126] = r.npv_keep;
    b[140..180].copy_from_slice(&r.habitat_curve);
}
#[no_mangle]
pub extern "C" fn dam_carbon() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = carbon_accounting(&read_params(i), i[723], i[724]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.construction_mt; b[121] = r.payback_year;
    b[122] = r.net_avoided_mt_80yr; b[123] = r.lifecycle_g_per_kwh;
    b[140..180].copy_from_slice(&r.cumulative_net);
}
#[no_mangle]
pub extern "C" fn dam_portfolio_risk() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = portfolio_risk(&read_params(i), i[725], i[726]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.single_eaf; b[121] = r.portfolio_eaf;
    b[122] = r.prob_any_failure_50yr; b[123] = r.correlated_tail_factor;
    b[140..148].copy_from_slice(&r.fn_n);
    b[150..158].copy_from_slice(&r.fn_f);
}
#[no_mangle]
pub extern "C" fn dam_evacuation() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = evacuation(&read_params(i), i[707], i[727], i[709]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.clearance_hours; b[121] = r.arrival_hours;
    b[122] = r.evacuated_fraction; b[123] = r.bottleneck_capacity_per_h;
    b[140..146].copy_from_slice(&r.zones_cleared);
}

// ---- Beyond-frontier labs ----
// Inputs 728..757 (see web/app.js)
use crate::{basin_cumulative, bayesian_sobol, bim_4d, concrete_mix,
    coupled_seismic_transient, cyber_attack, emt_electrical, firo_operations,
    fragility_insurance, hybrid_plant, joint_contact, snow_glacier_paleoflood,
    surrogate_emulator, topology_optimisation, turbidity_current, turbine_life};

#[no_mangle]
pub extern "C" fn dam_coupled_seismic() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = coupled_seismic_transient(&read_params(i), i[728]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.peak_disp_mm; b[121] = r.residual_disp_mm;
    b[122] = r.max_damage; b[123] = r.peak_accel_g;
    b[140..260].copy_from_slice(&r.disp_series);
    b[270..390].copy_from_slice(&r.damage_series);
}
#[no_mangle]
pub extern "C" fn dam_joint() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = joint_contact(&read_params(i), i[729], i[730]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.joint_opening_mm; b[121] = r.joint_sliding_mm;
    b[122] = r.contact_pressure_mpa;
    b[123] = if r.grout_needed { 1.0 } else { 0.0 };
    b[140..164].copy_from_slice(&r.opening_profile);
}
#[no_mangle]
pub extern "C" fn dam_turbidity() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = turbidity_current(&read_params(i), i[731], i[732], i[733]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.plunge_depth_m; b[121] = r.front_velocity_ms;
    b[122] = r.arrival_at_dam_hours; b[123] = r.withdrawal_temp_c;
    b[124] = r.sediment_vented_fraction;
}
#[no_mangle]
pub extern "C" fn dam_turbine_life() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = turbine_life(&read_params(i), i[734], i[735]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.best_efficiency; b[121] = r.erosion_mm_per_year;
    b[122] = r.runner_life_years; b[123] = r.fatigue_crack_mm_10yr;
    b[140..170].copy_from_slice(&r.hill_curve);
}
#[no_mangle]
pub extern "C" fn dam_emt() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = emt_electrical(&read_params(i), i[736], i[737]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.thd_percent; b[121] = r.inrush_peak_pu;
    b[122] = r.inrush_decay_s; b[123] = r.black_start_success;
    b[140..155].copy_from_slice(&r.harmonic_spectrum);
}
#[no_mangle]
pub extern "C" fn dam_snow_glacier() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = snow_glacier_paleoflood(&read_params(i), i[738], i[739]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.peak_swe_mm; b[121] = r.melt_peak_month;
    b[122] = r.glacier_contribution_frac; b[123] = r.glacier_gone_year;
    b[124] = r.flood_10000_with_paleo; b[125] = r.flood_10000_gauged_only;
    b[140..164].copy_from_slice(&r.swe_curve);
}
#[no_mangle]
pub extern "C" fn dam_concrete_mix() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = concrete_mix(&read_params(i), i[740], i[741]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.creep_coefficient; b[121] = r.shrinkage_microstrain;
    b[122] = r.strength_mpa; b[123] = r.heat_rise_c;
    b[124] = r.cost_per_m3; b[125] = r.co2_kg_per_m3;
    b[126] = r.crack_risk_index;
}
#[no_mangle]
pub extern "C" fn dam_uq() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bayesian_sobol(&read_params(i), i[742], i[743]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.posterior_mean_inflow; b[121] = r.posterior_ci90_low;
    b[122] = r.posterior_ci90_high;
    b[140..145].copy_from_slice(&r.sobol);
}
#[no_mangle]
pub extern "C" fn dam_surrogate() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = surrogate_emulator(&read_params(i), i[744]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.r_squared; b[121] = r.rmse_percent;
    b[122] = r.mc_mean_npv; b[123] = r.mc_p10_npv;
    b[124] = r.mc_p90_npv; b[125] = r.speedup_factor;
}
#[no_mangle]
pub extern "C" fn dam_topology() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = topology_optimisation(&read_params(i), i[745]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.material_fraction; b[121] = r.compliance_ratio;
    b[140..332].copy_from_slice(&r.density_map);
}
#[no_mangle]
pub extern "C" fn dam_firo() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = firo_operations(&read_params(i), i[746], i[747]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.static_supply_gwh; b[121] = r.firo_supply_gwh;
    b[122] = r.static_flood_risk; b[123] = r.firo_flood_risk;
    b[140..200].copy_from_slice(&r.storage_static);
    b[210..270].copy_from_slice(&r.storage_firo);
}
#[no_mangle]
pub extern "C" fn dam_cyber() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cyber_attack(&read_params(i), i[748], i[749]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.undetected_hours; b[121] = r.max_level_error_m;
    b[122] = r.spill_caused_mm3; b[123] = r.resilient_spill_mm3;
    b[124] = r.detection_probability;
}
#[no_mangle]
pub extern "C" fn dam_hybrid() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = hybrid_plant(&read_params(i), i[750], i[751]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.solar_mw; b[121] = r.solar_gwh;
    b[122] = r.hydrogen_t_per_year; b[123] = r.elcc_mw;
    b[124] = r.hybrid_revenue; b[125] = r.hydro_only_revenue;
    b[126] = r.evaporation_saved_mm3;
}
#[no_mangle]
pub extern "C" fn dam_basin() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = basin_cumulative(&read_params(i), i[752], i[753]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.cumulative_impact_index; b[121] = r.free_flowing_km_lost;
    b[122] = r.edna_detection_prob; b[123] = r.species_at_risk;
}
#[no_mangle]
pub extern "C" fn dam_fragility() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = fragility_insurance(&read_params(i), i[754], i[755] * 1000.0);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.buildings_damaged; b[121] = r.economic_loss;
    b[122] = r.annual_premium; b[123] = r.premium_per_household;
    b[140..160].copy_from_slice(&r.damage_curve);
}
#[no_mangle]
pub extern "C" fn dam_bim() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bim_4d(&read_params(i), i[756], i[757]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.planned_progress; b[121] = r.actual_progress;
    b[122] = r.schedule_variance_days; b[123] = r.cost_variance;
    b[140..170].copy_from_slice(&r.planned_curve);
    b[180..210].copy_from_slice(&r.actual_curve);
}

// ---- Deep frontier labs ----
// Inputs 758..782 (see web/app.js)
use crate::{annealing_race, autonomous_agent, compound_extremes,
    evt_subset, failure_replay, glof, impulse_wave, minimax_regret,
    nash_allocation, planetary, procedural_valleys, pumped_variants,
    safety_culture, seiche, tidal_barrage, treaty_negotiation};

#[no_mangle]
pub extern "C" fn dam_failure_replay() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = failure_replay(&read_params(i), i[758], i[759]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.time_to_failure_hours; b[121] = r.peak_outflow_m3s;
    b[122] = r.warning_hours; b[123] = if r.survives { 1.0 } else { 0.0 };
    b[140..180].copy_from_slice(&r.progression);
}
#[no_mangle]
pub extern "C" fn dam_impulse_wave() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = impulse_wave(&read_params(i), i[760], i[761]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.wave_height_m; b[121] = r.runup_m;
    b[122] = r.overtopping_mm3; b[123] = r.freeboard_m;
}
#[no_mangle]
pub extern "C" fn dam_glof() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = glof(&read_params(i), i[762], i[763]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.peak_inflow_m3s; b[121] = r.level_rise_m;
    b[122] = r.spill_required_m3s;
    b[123] = if r.overtops { 1.0 } else { 0.0 };
    b[140..180].copy_from_slice(&r.hydrograph);
}
#[no_mangle]
pub extern "C" fn dam_seiche() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = seiche(&read_params(i), i[764]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.period_minutes; b[121] = r.amplitude_m;
    b[122] = r.damping_hours;
    b[140..200].copy_from_slice(&r.series);
}
#[no_mangle]
pub extern "C" fn dam_compound() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = compound_extremes(&read_params(i), i[765]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.joint_probability; b[121] = r.independent_probability;
    b[122] = r.amplification; b[123] = r.expected_loss;
}
#[no_mangle]
pub extern "C" fn dam_tidal() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = tidal_barrage(i[766], i[767], i[768]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.annual_gwh; b[121] = r.capacity_mw;
    b[122] = r.capacity_factor; b[123] = r.basin_resonance_hours;
    b[140..188].copy_from_slice(&r.output_curve);
}
#[no_mangle]
pub extern "C" fn dam_pumped_variants() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = pumped_variants(&read_params(i), i[769], i[770]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.seawater_round_trip; b[121] = r.underground_capacity_gwh;
    b[122] = r.screw_power_kw; b[123] = r.screw_efficiency;
}
#[no_mangle]
pub extern "C" fn dam_planetary() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = planetary(&read_params(i), i[771]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.power_mw; b[121] = r.hydrostatic_mpa;
    b[122] = r.wave_speed_ms; b[123] = r.earth_equivalent_height_m;
}
#[no_mangle]
pub extern "C" fn dam_valleys() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = procedural_valleys(i[772], i[773]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.best_score; b[121] = r.best_height_m;
    b[122] = r.best_storage_mm3;
    b[140..180].copy_from_slice(&r.scores);
}
#[no_mangle]
pub extern "C" fn dam_nash() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = nash_allocation(&read_params(i), i[774]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.total_welfare; b[121] = r.cooperative_gain;
    b[140..144].copy_from_slice(&r.shares);
    b[150..154].copy_from_slice(&r.utilities);
}
#[no_mangle]
pub extern "C" fn dam_treaty() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = treaty_negotiation(&read_params(i), i[775], i[776]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.upstream_release_frac; b[121] = r.downstream_satisfaction;
    b[122] = r.upstream_revenue; b[123] = r.compensation;
    b[124] = if r.agreement { 1.0 } else { 0.0 };
    b[140..164].copy_from_slice(&r.rounds_series);
}
#[no_mangle]
pub extern "C" fn dam_robust() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = minimax_regret(&read_params(i), i[777]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.robust_height_m; b[121] = r.optimal_height_m;
    b[122] = r.worst_regret_robust; b[123] = r.worst_regret_optimal;
    b[140..164].copy_from_slice(&r.regret_curve);
}
#[no_mangle]
pub extern "C" fn dam_evt() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = evt_subset(&read_params(i), i[778]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.gev_location; b[121] = r.gev_scale; b[122] = r.gev_shape;
    b[123] = r.flood_10000; b[124] = r.flood_100000;
    b[125] = r.subset_probability;
}
#[no_mangle]
pub extern "C" fn dam_annealing() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = annealing_race(&read_params(i), i[779]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.annealing_best; b[121] = r.nsga_proxy_best;
    b[122] = r.annealing_height; b[123] = r.evaluations;
    b[140..180].copy_from_slice(&r.convergence);
}
#[no_mangle]
pub extern "C" fn dam_agent() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = autonomous_agent(&read_params(i), i[780]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.proposed_height_m; b[121] = r.proposed_base_ratio;
    b[122] = r.improvement_percent; b[123] = r.iterations;
    b[140..170].copy_from_slice(&r.score_curve);
}
#[no_mangle]
pub extern "C" fn dam_culture() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = safety_culture(i[781], i[782]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.risk_multiplier; b[121] = r.near_misses_per_year;
    b[122] = r.inspection_coverage; b[123] = r.drift_index;
    b[140..170].copy_from_slice(&r.risk_curve);
}

// ---- Final frontier labs ----
// Inputs 783..802 (see web/app.js)
use crate::{bypass_fish, cavern_design, climate_attribution,
    credit_stacking, generative_designs, parametric_insurance,
    pinn_surrogate, smart_concrete, sph_overtopping, tomography,
    tunnel_grout};

#[no_mangle]
pub extern "C" fn dam_sph() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = sph_overtopping(&read_params(i), i[783], i[784]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.n_particles; b[121] = r.max_velocity_ms;
    b[122] = r.overtopped_fraction; b[123] = r.kinetic_energy_mj;
    b[140..440].copy_from_slice(&r.particle_x);
    b[450..750].copy_from_slice(&r.particle_y);
    b[760..1060].copy_from_slice(&r.particle_v);
}
#[no_mangle]
pub extern "C" fn dam_pinn() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = pinn_surrogate(&read_params(i), i[785]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.data_mse; b[121] = r.physics_residual;
    b[122] = r.predicted_max_stress_mpa; b[123] = r.fem_reference_mpa;
    b[140..332].copy_from_slice(&r.field);
}
#[no_mangle]
pub extern "C" fn dam_tomography() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = tomography(i[786], i[787]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.velocity_error_percent;
    b[121] = if r.fault_detected { 1.0 } else { 0.0 };
    b[140..236].copy_from_slice(&r.recovered_map);
    b[250..346].copy_from_slice(&r.true_map);
}
#[no_mangle]
pub extern "C" fn dam_generative() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = generative_designs(&read_params(i), i[788]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.n_designs; b[121] = r.best_score; b[122] = r.median_score;
    b[140..144].copy_from_slice(&r.cluster_shares);
    b[150..190].copy_from_slice(&r.scores);
}
#[no_mangle]
pub extern "C" fn dam_cavern() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cavern_design(i[789], i[790], i[791]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.q_value; b[121] = r.rock_bolts_per_m2;
    b[122] = r.shotcrete_mm; b[123] = r.convergence_mm;
    b[124] = r.support_cost_per_m;
}
#[no_mangle]
pub extern "C" fn dam_tunnel_grout() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = tunnel_grout(&read_params(i), i[792], i[793]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.lining_thickness_m;
    b[121] = if r.steel_liner_needed { 1.0 } else { 0.0 };
    b[122] = r.grout_rows; b[123] = r.residual_permeability_lugeon;
    b[124] = r.leakage_l_s;
}
#[no_mangle]
pub extern "C" fn dam_bypass_fish() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bypass_fish(&read_params(i), i[794], i[795]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.bypass_diameter_m; b[121] = r.bypass_capacity_m3s;
    b[122] = r.sediment_bypassed_frac; b[123] = r.fish_pools;
    b[124] = r.pool_drop_m; b[125] = r.fish_passage_efficiency;
}
#[no_mangle]
pub extern "C" fn dam_smart_concrete() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = smart_concrete(&read_params(i), i[796], i[797]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.sensors_needed; b[121] = r.healing_efficiency;
    b[122] = r.crack_closure_mm; b[123] = r.added_cost_percent;
    b[124] = r.service_life_gain_years;
}
#[no_mangle]
pub extern "C" fn dam_parametric() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = parametric_insurance(&read_params(i), i[798], i[799] * 1e6);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.trigger_level_m; b[121] = r.payout_probability;
    b[122] = r.expected_payout; b[123] = r.premium; b[124] = r.basis_risk;
}
#[no_mangle]
pub extern "C" fn dam_credits() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = credit_stacking(&read_params(i), i[800], i[801]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.carbon_credits_t; b[121] = r.biodiversity_credits;
    b[122] = r.credit_revenue; b[123] = r.share_of_energy_revenue;
}
#[no_mangle]
pub extern "C" fn dam_attribution() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = climate_attribution(&read_params(i), i[802]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.far; b[121] = r.risk_ratio;
    b[122] = r.flood_now; b[123] = r.flood_counterfactual;
}

// ---- Post-final labs ----
// Inputs 803..828 (see web/app.js)
use crate::{archaeology, crest_hydraulics, env_reoperation, exotic_dams,
    geothermal_datacentre, governance, karst, living_dam,
    meteorite_conflict, permafrost_lahar, staged_heightening,
    stewardship, urban_estuary};

#[no_mangle]
pub extern "C" fn dam_crest() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = crest_hydraulics(&read_params(i), i[803], i[804]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.labyrinth_q; b[121] = r.piano_key_q; b[122] = r.siphon_q;
    b[123] = r.ogee_q; b[124] = r.vortex_capacity;
    b[140..164].copy_from_slice(&r.rating_labyrinth);
    b[170..194].copy_from_slice(&r.rating_ogee);
}
#[no_mangle]
pub extern "C" fn dam_exotic() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = exotic_dams(&read_params(i), i[805], i[806]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.rubber_height_m; b[121] = r.rubber_cost_ratio;
    b[122] = r.sand_storage_mm3; b[123] = r.sand_evap_saved_frac;
    b[124] = r.underground_yield_m3s;
    b[125] = r.beaver_network_storage_mm3;
    b[126] = r.beaver_flood_attenuation;
}
#[no_mangle]
pub extern "C" fn dam_urban_estuary() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = urban_estuary(&read_params(i), i[807], i[808]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.detention_volume_mm3; b[121] = r.peak_reduction_frac;
    b[122] = r.salt_intrusion_km; b[123] = r.flushing_flow_m3s;
    b[124] = r.protected_properties;
}
#[no_mangle]
pub extern "C" fn dam_geothermal_dc() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = geothermal_datacentre(&read_params(i), i[809], i[810]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.geothermal_mw; b[121] = r.datacentre_mw_supported;
    b[122] = r.cooling_water_saved_frac; b[123] = r.combined_revenue;
}
#[no_mangle]
pub extern "C" fn dam_living() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = living_dam(&read_params(i), i[811], i[812]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.growth_rate_mm_year; b[121] = r.strength_gain_percent;
    b[122] = r.repair_coverage_frac; b[123] = r.carbon_stored_t;
}
#[no_mangle]
pub extern "C" fn dam_karst() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = karst(&read_params(i), i[813], i[814]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.leakage_m3s; b[121] = r.sinkhole_probability;
    b[122] = r.grout_cost; b[123] = r.storage_loss_frac_year;
}
#[no_mangle]
pub extern "C" fn dam_permafrost_lahar() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = permafrost_lahar(&read_params(i), i[815], i[816]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.settlement_m; b[121] = r.thaw_depth_m;
    b[122] = r.lahar_peak_m3s; b[123] = r.lahar_arrival_hours;
}
#[no_mangle]
pub extern "C" fn dam_meteorite() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = meteorite_conflict(&read_params(i), i[817], i[818]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.wave_height_m; b[121] = r.overtopping_mm3;
    b[122] = if r.geneva_protected { 1.0 } else { 0.0 };
    b[123] = r.resilience_score;
}
#[no_mangle]
pub extern "C" fn dam_archaeology() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = archaeology(&read_params(i), i[819], i[820]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.sites_submerged; b[121] = r.survey_cost;
    b[122] = r.salvage_value; b[123] = r.delay_months;
}
#[no_mangle]
pub extern "C" fn dam_stewardship() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = stewardship(&read_params(i), i[821]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.npv_stern; b[121] = r.npv_nordhaus;
    b[122] = r.trust_fund_needed; b[123] = r.annual_stewardship_cost;
    b[140..165].copy_from_slice(&r.value_curve_stern);
    b[170..195].copy_from_slice(&r.value_curve_nordhaus);
}
#[no_mangle]
pub extern "C" fn dam_governance() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = governance(i[822], i[823], i[824]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.consent_probability; b[121] = r.benefit_share_percent;
    b[122] = r.delay_risk; b[123] = r.legitimacy_score;
}
#[no_mangle]
pub extern "C" fn dam_staged() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = staged_heightening(&read_params(i), i[825], i[826]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.build_now_height_m; b[121] = r.raise_to_height_m;
    b[122] = r.option_value; b[123] = r.staged_npv;
    b[124] = r.full_now_npv;
}
#[no_mangle]
pub extern "C" fn dam_env_reop() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = env_reoperation(&read_params(i), i[827], i[828]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.energy_loss_percent; b[121] = r.habitat_gain_percent;
    b[122] = r.pulse_flow_m3s; b[123] = r.ramping_limit_m3s_h;
    b[124] = r.compliance_score;
}

// ---- Beyond post-final labs ----
// Inputs 829..850 (see web/app.js)
use crate::{augmentation, bridge_blue, catchment_shocks, circular_robotics,
    disease_ecology, eco_contaminants, fmea, ice_debris_jam, inspection,
    monitoring, natural_capital, nexus, product_depth, recreation_navigation,
    resettlement, standards_check, storage_lcos, synthetic_inertia,
    water_market};

#[no_mangle]
pub extern "C" fn dam_nexus() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = nexus(&read_params(i), i[829]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.power_water_frac; b[121] = r.irrigation_frac;
    b[122] = r.city_frac; b[123] = r.env_frac;
    b[124] = r.food_tonnes; b[125] = r.nexus_score;
}
#[no_mangle]
pub extern "C" fn dam_augmentation() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = augmentation(&read_params(i), i[830], i[831], i[832]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.recharge_mm3_year; b[121] = r.seeding_gain_mm3;
    b[122] = r.evap_saved_mm3; b[123] = r.net_gain_frac;
}
#[no_mangle]
pub extern "C" fn dam_natural_capital() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = natural_capital(&read_params(i), i[833]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.carbon_value; b[121] = r.purification_value;
    b[122] = r.flood_regulation_value; b[123] = r.fish_yield_tonnes;
    b[124] = r.fishery_revenue; b[125] = r.total_annual_value;
    b[126] = r.asset_value;
}
#[no_mangle]
pub extern "C" fn dam_recreation_nav() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = recreation_navigation(&read_params(i), i[834]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.recreation_value; b[121] = r.whitewater_days;
    b[122] = r.lock_transits_year; b[123] = r.ship_lift_tonnes;
    b[124] = r.tourism_jobs;
}
#[no_mangle]
pub extern "C" fn dam_bridge_blue() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bridge_blue(&read_params(i), i[835]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.bridge_value_year; b[121] = r.co2_saved_t_year;
    b[122] = r.blue_energy_mw; b[123] = r.blue_energy_gwh;
}
#[no_mangle]
pub extern "C" fn dam_disease() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = disease_ecology(&read_params(i), i[836]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.malaria_cases_year; b[121] = r.schisto_prevalence;
    b[122] = r.dalys_year; b[123] = r.mitigation_cost;
    b[124] = r.risk_score;
}
#[no_mangle]
pub extern "C" fn dam_eco_contaminants() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = eco_contaminants(&read_params(i), i[837]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fish_mercury_mg_kg; b[121] = r.safe_meals_month;
    b[122] = r.fouling_cost_year; b[123] = r.hyacinth_coverage;
    b[124] = r.hab_risk;
}
#[no_mangle]
pub extern "C" fn dam_catchment_shocks() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = catchment_shocks(&read_params(i), i[838]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.sediment_multiplier; b[121] = r.peak_flow_multiplier;
    b[122] = r.rain_on_snow_flood; b[123] = r.atmospheric_river_flood;
    b[124] = r.combined_flood;
}
#[no_mangle]
pub extern "C" fn dam_ice_debris() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ice_debris_jam(&read_params(i), i[839]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.ice_jam_stage_rise_m; b[121] = r.blockage_probability;
    b[122] = r.spill_capacity_reduction; b[123] = r.boom_effectiveness;
}
#[no_mangle]
pub extern "C" fn dam_resettlement() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = resettlement(&read_params(i), i[840]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.compensation; b[121] = r.livelihood_cost;
    b[122] = r.income_recovery_frac; b[123] = r.years_to_restore;
    b[124] = r.grievance_risk;
}
#[no_mangle]
pub extern "C" fn dam_inspection() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = inspection(&read_params(i), i[841]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.drone_hours; b[121] = r.area_covered_m2;
    b[122] = r.defects_detected; b[123] = r.rov_hours;
    b[124] = r.cost; b[125] = r.manual_cost;
    b[126] = r.detection_probability;
}
#[no_mangle]
pub extern "C" fn dam_monitoring() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = monitoring(&read_params(i), i[842]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.insar_detectable_mm; b[121] = r.dts_leak_location_m;
    b[122] = r.acoustic_events_day; b[123] = r.false_alarm_rate;
    b[124] = r.detection_days;
}
#[no_mangle]
pub extern "C" fn dam_fmea() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = fmea(&read_params(i), i[843]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120..124].copy_from_slice(&r.rpn_before);
    b[124..128].copy_from_slice(&r.rpn_after);
    b[128] = r.powerhouse_flood_depth_m;
    b[129] = r.oil_containment_m3;
    b[130] = r.sf6_saved_t_co2e;
}
#[no_mangle]
pub extern "C" fn dam_standards() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = standards_check(&read_params(i), i[844]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.score_percent; b[121] = r.checks_passed;
    b[122] = r.checks_total; b[123] = r.readiness;
    b[140..146].copy_from_slice(&r.category_scores);
}
#[no_mangle]
pub extern "C" fn dam_storage_lcos() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = storage_lcos(&read_params(i), i[845]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120..125].copy_from_slice(&r.lcos);
    b[125] = r.cheapest_index;
    b[126] = r.pumped_advantage_percent;
}
#[no_mangle]
pub extern "C" fn dam_synthetic_inertia() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = synthetic_inertia(&read_params(i), i[846]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.inertia_mws; b[121] = r.rocof_hz_s;
    b[122] = r.fcr_revenue_year; b[123] = r.nadir_improvement_hz;
}
#[no_mangle]
pub extern "C" fn dam_water_market() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = water_market(&read_params(i), i[847]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.traded_volume_mm3; b[121] = r.gains_from_trade;
    b[122] = r.drought_premium; b[123] = r.drought_payout_probability;
    b[124] = r.cat_bond_spread_percent;
}
#[no_mangle]
pub extern "C" fn dam_circular() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = circular_robotics(&read_params(i), i[848]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.steel_recycled_t; b[121] = r.co2_saved_t;
    b[122] = r.sediment_reuse_mm3;
    b[123] = r.printed_cost_saving_percent;
    b[124] = r.time_saving_percent;
}
#[no_mangle]
pub extern "C" fn dam_product_depth() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = product_depth(&read_params(i), i[849], i[850]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.merges; b[121] = r.conflicts_resolved;
    b[122] = r.audit_entries; b[123] = r.eia_completeness_percent;
    b[124] = r.benchmark_pass_percent;
    b[125] = r.tactile_scale_denominator;
}

// ---- Ultimate-frontier labs ----
// Inputs 851..876 (see web/app.js)
use crate::{asset_management, deep_time, embankment, frontier_ai,
    gate_intake, gp_surrogate_shap, fractal_enkf, interbasin_district,
    lowtech_archive, metamaterial_lattice, plant_grid_depth, pmf_idf_drought,
    project_finance, rehab_anchors, ris_fault_rim, satellite_bathymetry,
    section_types, spillway_design, strategic_resilience,
    wind_tdg_incision};

#[no_mangle]
pub extern "C" fn dam_embankment() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = embankment(&read_params(i), i[851], i[852]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.slope_fs; b[121] = r.pore_pressure_ratio;
    b[122] = r.filter_d15_mm; b[123] = r.riprap_d50_m;
    b[124] = r.liquefaction_fs; b[125] = r.settlement_m;
    b[126] = r.fill_volume_mm3;
}
#[no_mangle]
pub extern "C" fn dam_section_types() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = section_types(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120..125].copy_from_slice(&r.volumes_mm3);
    b[125..130].copy_from_slice(&r.max_stress_mpa);
    b[130..135].copy_from_slice(&r.cost_index);
}
#[no_mangle]
pub extern "C" fn dam_pmf() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = pmf_idf_drought(&read_params(i), i[853], i[854]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.pmp_mm; b[121] = r.pmf_m3s; b[122] = r.idf_100yr_mm_h;
    b[123] = r.spi_drought; b[124] = r.spei_drought;
    b[125] = r.spill_margin_frac;
}
#[no_mangle]
pub extern "C" fn dam_ris() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ris_fault_rim(&read_params(i), i[855], i[856]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.max_magnitude; b[121] = r.pore_pressure_front_km;
    b[122] = r.fault_offset_m; b[123] = r.rim_slope_fs;
    b[124] = r.drawdown_fs;
}
#[no_mangle]
pub extern "C" fn dam_wind_tdg() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = wind_tdg_incision(&read_params(i), i[857], i[858]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.wave_height_m; b[121] = r.runup_m;
    b[122] = r.freeboard_needed_m; b[123] = r.tdg_percent;
    b[124] = r.tdg_with_deflectors; b[125] = r.incision_m_decade;
}
#[no_mangle]
pub extern "C" fn dam_spillway_design() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = spillway_design(&read_params(i), i[859]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.basin_length_m; b[121] = r.basin_depth_m;
    b[122] = r.flip_throw_m; b[123] = r.morning_glory_capacity;
    b[124] = r.fuse_plug_trigger_m;
}
#[no_mangle]
pub extern "C" fn dam_gate_intake() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gate_intake(&read_params(i), i[860]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.downpull_kn; b[121] = r.vibration_risk;
    b[122] = r.vortex_submergence_m; b[123] = r.trash_rack_loss_m;
    b[124] = r.approach_velocity_ms;
}
#[no_mangle]
pub extern "C" fn dam_rehab() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = rehab_anchors(&read_params(i), i[861]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.anchor_force_mn; b[121] = r.anchors_needed;
    b[122] = r.fs_gain; b[123] = r.buttress_volume_mm3;
    b[124] = r.rehab_cost; b[125] = r.life_extension_years;
}
#[no_mangle]
pub extern "C" fn dam_plant_grid() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = plant_grid_depth(&read_params(i), i[862]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.variable_speed_gain_percent; b[121] = r.s_curve_margin;
    b[122] = r.runaway_ratio; b[123] = r.line_sag_m;
    b[124] = r.corona_loss_kw_km; b[125] = r.galloping_amplitude_m;
}
#[no_mangle]
pub extern "C" fn dam_finance() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = project_finance(&read_params(i), i[863]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.debt_capacity; b[121] = r.min_dscr;
    b[122] = r.equity_irr_percent; b[123] = r.tariff_needed;
    b[124] = r.green_bond_saving;
}
#[no_mangle]
pub extern "C" fn dam_asset_mgmt() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = asset_management(&read_params(i), i[864]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.availability_percent; b[121] = r.spares_cost;
    b[122] = r.outage_days_year; b[123] = r.alarm_rate_hour;
    b[124] = r.operator_score;
}
#[no_mangle]
pub extern "C" fn dam_interbasin() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = interbasin_district(&read_params(i), i[865]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.transfer_m3s; b[121] = r.pumping_mw;
    b[122] = r.canal_loss_frac; b[123] = r.rebound_frac;
    b[124] = r.heat_pump_cop; b[125] = r.district_heat_mw;
}
#[no_mangle]
pub extern "C" fn dam_satellite() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = satellite_bathymetry(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.swot_level_error_cm; b[121] = r.grace_storage_error_frac;
    b[122] = r.bathymetry_volume_error_frac; b[123] = r.revisit_days;
}
#[no_mangle]
pub extern "C" fn dam_fractal_enkf() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = fractal_enkf(&read_params(i), i[866]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.hurst; b[121] = r.drought_persistence_years;
    b[122] = r.enkf_rmse_reduction_percent;
    b[123] = r.ensemble_spread_frac;
}
#[no_mangle]
pub extern "C" fn dam_gp_shap() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gp_surrogate_shap(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.prediction_mpa; b[121] = r.uncertainty_mpa;
    b[122] = r.cokriging_gain_percent;
    b[140..144].copy_from_slice(&r.shap);
}
#[no_mangle]
pub extern "C" fn dam_frontier_ai() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = frontier_ai(&read_params(i), i[867]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.ppo_revenue; b[121] = r.qlearning_revenue;
    b[122] = r.qaoa_energy_gap_percent; b[123] = r.diffusion_best_score;
}
#[no_mangle]
pub extern "C" fn dam_metamaterial() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = metamaterial_lattice(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.isolation_transmissibility;
    b[121] = r.tmd_reduction_percent;
    b[122] = r.lattice_density_frac;
    b[123] = r.lattice_strength_ratio;
    b[124] = r.piezo_power_kw;
}
#[no_mangle]
pub extern "C" fn dam_deep_time() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = deep_time(&read_params(i), i[868]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.sediment_layer_m; b[121] = r.island_species_gain;
    b[122] = r.rewilding_recovery_percent;
    b[123] = r.stratigraphy_years;
}
#[no_mangle]
pub extern "C" fn dam_lowtech() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = lowtech_archive(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.manual_operation_frac;
    b[121] = r.archive_longevity_years;
    b[122] = r.seed_varieties;
    b[123] = r.refuge_capacity_people;
}
#[no_mangle]
pub extern "C" fn dam_strategic() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = strategic_resilience(&read_params(i), i[869]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.drought_reserve_months;
    b[121] = r.pandemic_staffing_frac;
    b[122] = r.supply_shock_delay_months;
    b[123] = r.sovereign_risk_premium_percent;
}

// ---- Post-ultimate labs ----
// Inputs 870..892 (see web/app.js)
use crate::{adaptive_licensing, advanced_physics, architecture_studio,
    burrow_vegetation, carbon_matching, crop_water_aqua, curriculum,
    drain_chemistry, generic_wrapper, hardware_telemetry, lca_disclosure,
    levee_barrier, lightning_hardening, materials_tbm, model_trust,
    nearest_dam, neural_ai, public_safety, stpa_bowtie, tailings,
    value_information, viewshed_inundation, watershed_d8};

#[no_mangle]
pub extern "C" fn dam_tailings() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = tailings(&read_params(i), i[870]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.liquefaction_fs; b[121] = r.runout_km;
    b[122] = r.release_volume_mm3; b[123] = r.warning_hours;
    b[124] = r.closure_cost;
}
#[no_mangle]
pub extern "C" fn dam_levee_barrier() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = levee_barrier(&read_params(i), i[871]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.levee_fs; b[121] = r.polder_pump_mw;
    b[122] = r.barrier_closure_hours; b[123] = r.surge_excluded_m;
    b[124] = r.protected_value;
}
#[no_mangle]
pub extern "C" fn dam_burrow() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = burrow_vegetation(&read_params(i), i[872]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.piping_risk_multiplier; b[121] = r.burrows_per_km;
    b[122] = r.root_damage_index; b[123] = r.inspection_cost_year;
}
#[no_mangle]
pub extern "C" fn dam_public_safety() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = public_safety(&read_params(i), i[873]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.incidents_year; b[121] = r.risk_reduction_percent;
    b[122] = r.barrier_cost; b[123] = r.detection_probability;
}
#[no_mangle]
pub extern "C" fn dam_hardening() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = lightning_hardening(&read_params(i), i[874]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.lightning_strikes_year;
    b[121] = r.earthing_resistance_ohm;
    b[122] = r.stray_current_ma; b[123] = r.blast_standoff_m;
    b[124] = r.emp_hardening_score;
}
#[no_mangle]
pub extern "C" fn dam_drain_chemistry() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = drain_chemistry(&read_params(i), i[875]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.clogging_years; b[121] = r.drain_flow_loss_percent;
    b[122] = r.amd_load_t_year; b[123] = r.treatment_cost_year;
    b[124] = r.ph_downstream;
}
#[no_mangle]
pub extern "C" fn dam_watershed_d8() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = watershed_d8(&read_params(i), i[876]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.max_accumulation; b[121] = r.watershed_cells;
    b[122] = r.stream_cells; b[123] = r.relief_m;
    b[140..140 + 432].copy_from_slice(&r.accumulation);
}
#[no_mangle]
pub extern "C" fn dam_viewshed() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = viewshed_inundation(&read_params(i), i[877]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.visible_frac; b[121] = r.inundated_km2;
    b[122] = r.connected_frac; b[123] = r.population_in_zone;
}
#[no_mangle]
pub extern "C" fn dam_model_trust() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = model_trust(i[878]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.pedigree_score; b[121] = r.validation_cases;
    b[122] = r.fuzz_failures; b[123] = r.confidence;
}
#[no_mangle]
pub extern "C" fn dam_generic_wrapper() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = generic_wrapper(&read_params(i), i[879]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.mc_mean; b[121] = r.mc_std; b[122] = r.p90;
    b[140..145].copy_from_slice(&r.tornado);
}
#[no_mangle]
pub extern "C" fn dam_value_info() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = value_information(&read_params(i), i[880]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.evpi; b[121] = r.evsi_borehole;
    b[122] = r.borehole_cost; b[123] = r.net_value;
    b[124] = r.optimal_boreholes;
}
#[no_mangle]
pub extern "C" fn dam_stpa() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = stpa_bowtie(&read_params(i), i[881]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.unsafe_control_actions; b[121] = r.bowtie_barriers;
    b[122] = r.human_error_probability; b[123] = r.residual_risk_frac;
}
#[no_mangle]
pub extern "C" fn dam_lca() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = lca_disclosure(&read_params(i), i[882]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.lifecycle_gco2_kwh; b[121] = r.epd_score;
    b[122] = r.taxonomy_aligned_frac;
    b[123] = r.disclosure_completeness;
}
#[no_mangle]
pub extern "C" fn dam_carbon_matching() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = carbon_matching(&read_params(i), i[883]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.cfe_score_percent;
    b[121] = r.guarantees_of_origin_mwh;
    b[122] = r.cannibalisation_discount_percent;
    b[123] = r.vppa_value;
}
#[no_mangle]
pub extern "C" fn dam_licensing() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = adaptive_licensing(&read_params(i), i[884]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.review_interval_years; b[121] = r.conditions;
    b[122] = r.maturity_score; b[123] = r.next_review_cost;
}
#[no_mangle]
pub extern "C" fn dam_advanced_physics() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = advanced_physics(&read_params(i), i[885]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.thm_coupling_index; b[121] = r.xfem_crack_length_m;
    b[122] = r.mpm_runout_m; b[123] = r.lbm_channel_velocity;
}
#[no_mangle]
pub extern "C" fn dam_neural_ai() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = neural_ai(&read_params(i), i[886]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fno_speedup; b[121] = r.fno_error_percent;
    b[122] = r.gnn_cascade_gain_percent;
    b[123] = r.transformer_skill;
}
#[no_mangle]
pub extern "C" fn dam_materials_tbm() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = materials_tbm(&read_params(i), i[887]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.uhpc_strength_mpa;
    b[121] = r.geopolymer_co2_saving_percent;
    b[122] = r.tbm_advance_m_day; b[123] = r.crane_lifts;
    b[124] = r.pour_count;
}
#[no_mangle]
pub extern "C" fn dam_crop_water() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = crop_water_aqua(&read_params(i), i[888]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.irrigation_demand_mm3;
    b[121] = r.yield_gain_percent;
    b[122] = r.treatment_capacity_m3s;
    b[123] = r.aquaculture_tonnes;
}
#[no_mangle]
pub extern "C" fn dam_telemetry() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = hardware_telemetry(&read_params(i), i[889]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.mqtt_messages_day; b[121] = r.modbus_registers;
    b[122] = r.sensor_kit_cost; b[123] = r.latency_ms;
}
#[no_mangle]
pub extern "C" fn dam_nearest() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = nearest_dam(i[890], i[891]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.distance_km; b[121] = r.bearing_deg;
    b[122] = r.dam_index;
}
#[no_mangle]
pub extern "C" fn dam_curriculum() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = curriculum(i[892]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.path_modules; b[121] = r.estimated_hours;
    b[122] = r.mastery_percent; b[123] = r.campaign_level;
}
#[no_mangle]
pub extern "C" fn dam_architecture() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = architecture_studio(&read_params(i), i[893]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.lighting_kw; b[121] = r.visitor_capacity_day;
    b[122] = r.monument_score; b[123] = r.tour_minutes;
}

// ---- Trans-ultimate labs ----
// Inputs 894..914 (see web/app.js)
use crate::{agent_evacuation, agent_water_market, bayesian_network,
    campaigns, coupled_chain, crack_cv, dapp_pathways, dga_duval,
    discrete_event, ema_exploratory, energy_extensions, enso_forecast,
    lidar_icp, markov_weibull, ndwi_bathymetry, regulator_game,
    robot_coverage, safety_case, sddp, vibration_fft};

#[no_mangle]
pub extern "C" fn dam_sddp() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = sddp(&read_params(i), i[894]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.lower_bound; b[121] = r.upper_bound;
    b[122] = r.gap_percent; b[123] = r.policy_value;
    b[140..164].copy_from_slice(&r.bounds);
}
#[no_mangle]
pub extern "C" fn dam_ema() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ema_exploratory(&read_params(i), i[895]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.scenarios; b[121] = r.failure_frac;
    b[122] = r.robust_frac; b[123] = r.worst_decile_npv;
}
#[no_mangle]
pub extern "C" fn dam_dapp() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = dapp_pathways(&read_params(i), i[896]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.tipping_year; b[121] = r.pathway_cost;
    b[122] = r.static_cost; b[123] = r.options_preserved;
}
#[no_mangle]
pub extern "C" fn dam_coupled_chain() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = coupled_chain(&read_params(i), i[897]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.inflow_change_percent;
    b[121] = r.energy_change_percent;
    b[122] = r.revenue_change_percent;
    b[123] = r.risk_multiplier;
    b[124] = r.uncertainty_band_percent;
}
#[no_mangle]
pub extern "C" fn dam_agent_evac() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = agent_evacuation(&read_params(i), i[898]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.clearance_hours; b[121] = r.congestion_index;
    b[122] = r.evacuated_frac; b[123] = r.bottleneck_flow_vph;
}
#[no_mangle]
pub extern "C" fn dam_agent_market() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = agent_water_market(&read_params(i), i[899]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.clearing_price; b[121] = r.traded_mm3;
    b[122] = r.efficiency_frac; b[123] = r.gini;
}
#[no_mangle]
pub extern "C" fn dam_discrete_event() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = discrete_event(&read_params(i), i[900]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.batch_utilisation; b[121] = r.crane_cycles_day;
    b[122] = r.completion_months; b[123] = r.queue_wait_min;
}
#[no_mangle]
pub extern "C" fn dam_bayes_net() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bayesian_network(&read_params(i), i[901]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.posterior_failure; b[121] = r.prior_failure;
    b[122] = r.evidence_strength; b[123] = r.most_informative_node;
}
#[no_mangle]
pub extern "C" fn dam_markov_weibull() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = markov_weibull(&read_params(i), i[902]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.rul_median_years; b[121] = r.failure_prob_5yr;
    b[122] = r.optimal_spares; b[123] = r.outage_window_days;
}
#[no_mangle]
pub extern "C" fn dam_enso() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = enso_forecast(&read_params(i), i[903]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.inflow_anomaly_percent;
    b[121] = r.esp_spread_percent;
    b[122] = r.forecast_skill;
    b[123] = r.drought_probability;
}
#[no_mangle]
pub extern "C" fn dam_vibration() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = vibration_fft(&read_params(i), i[904]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.peak_freq_hz; b[121] = r.bearing_fault_hz;
    b[122] = r.rms_mm_s; b[123] = r.anomaly_score;
    b[140..204].copy_from_slice(&r.spectrum);
}
#[no_mangle]
pub extern "C" fn dam_dga() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = dga_duval(&read_params(i), i[905]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.duval_zone; b[121] = r.fault_type_code;
    b[122] = r.total_gas_ppm; b[123] = r.action_level;
}
#[no_mangle]
pub extern "C" fn dam_crack_cv() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = crack_cv(&read_params(i), i[906]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.edge_density; b[121] = r.crack_length_m;
    b[122] = r.max_width_mm;
    b[140..140 + 432].copy_from_slice(&r.heatmap);
}
#[no_mangle]
pub extern "C" fn dam_ndwi() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ndwi_bathymetry(&read_params(i), i[907]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.water_area_change_km2;
    b[121] = r.volume_change_mm3;
    b[122] = r.classification_accuracy;
    b[123] = r.shoreline_shift_m;
}
#[no_mangle]
pub extern "C" fn dam_lidar() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = lidar_icp(&read_params(i), i[908]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.icp_residual_mm; b[121] = r.deformation_mm;
    b[122] = r.points_millions; b[123] = r.coverage_percent;
}
#[no_mangle]
pub extern "C" fn dam_robot() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = robot_coverage(&read_params(i), i[909]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.path_length_km; b[121] = r.coverage_percent;
    b[122] = r.swarm_hours; b[123] = r.rov_tether_drag_n;
    b[124] = r.pig_success_probability;
}
#[no_mangle]
pub extern "C" fn dam_energy_ext() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = energy_extensions(&read_params(i), i[910]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.alden_survival_percent;
    b[121] = r.eel_passage_percent;
    b[122] = r.wetland_removal_percent;
    b[123] = r.dac_tonnes_year;
    b[124] = r.desal_m3_day;
    b[125] = r.ammonia_tonnes_year;
    b[126] = r.battery_fade_percent_year;
    b[127] = r.microgrid_saving_percent;
}
#[no_mangle]
pub extern "C" fn dam_safety_case() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = safety_case(&read_params(i), i[911]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.gsn_nodes; b[121] = r.hazop_actions;
    b[122] = r.lopa_sil; b[123] = r.assurance_score;
}
#[no_mangle]
pub extern "C" fn dam_regulator() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = regulator_game(&read_params(i), i[912]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.approval_probability;
    b[121] = r.conditions_imposed;
    b[122] = r.budget_overrun_percent;
    b[123] = r.public_benefit_score;
}
#[no_mangle]
pub extern "C" fn dam_campaigns() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = campaigns(&read_params(i), i[913]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.hoover_score; b[121] = r.mars_score;
    b[122] = r.period_tech_penalty_percent;
    b[123] = r.tournament_seed;
}

// ---- Meta-ultimate labs ----
// Inputs 914..937 (see web/app.js)
use crate::{acoustics_emf, bid_fidic_delay, cathodic_coating,
    commissioning_tests, concrete_quality, construction_safety,
    cpm_schedule, cyber_ai_privacy, dc_opf, distributional_cba,
    earthing_insulation, first_filling, fitness_obsolescence,
    form_reliability, groundwater, lmoments_phabsim, load_flow,
    particle_filter_dq, piping_chloride, protection_depth,
    risk_perception, species_connectivity, streeter_phelps,
    transformer_thermal, wfd_status};

#[no_mangle]
pub extern "C" fn dam_load_flow() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = load_flow(&read_params(i), i[914]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.iterations; b[121] = r.mismatch;
    b[122] = r.voltage_pv; b[123] = r.voltage_pq;
    b[124] = r.angle_pv_deg; b[125] = r.angle_pq_deg;
    b[126] = r.losses_mw;
}
#[no_mangle]
pub extern "C" fn dam_dc_opf() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = dc_opf(&read_params(i), i[915]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.dispatch_hydro_mw; b[121] = r.dispatch_thermal_mw;
    b[122] = r.lmp_hydro; b[123] = r.lmp_load;
    b[124] = r.congestion_rent;
}
#[no_mangle]
pub extern "C" fn dam_groundwater() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = groundwater(&read_params(i), i[916]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.max_drawdown_m; b[121] = r.theis_drawdown_m;
    b[122] = r.sustainable_yield_m3s;
    b[140..140 + 432].copy_from_slice(&r.head_map);
}
#[no_mangle]
pub extern "C" fn dam_streeter_phelps() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = streeter_phelps(&read_params(i), i[917]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.min_do_mg_l; b[121] = r.critical_distance_km;
    b[122] = r.tp_mg_l; b[123] = r.trophic_class;
    b[140..164].copy_from_slice(&r.do_curve);
}
#[no_mangle]
pub extern "C" fn dam_form() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = form_reliability(&read_params(i), i[918]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.beta; b[121] = r.failure_probability;
    b[122] = r.design_point_r; b[123] = r.design_point_s;
    b[124] = r.alpha_r; b[125] = r.alpha_s;
}
#[no_mangle]
pub extern "C" fn dam_piping_chloride() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = piping_chloride(&read_params(i), i[919]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.critical_head_m; b[121] = r.piping_fs;
    b[122] = r.chloride_initiation_years;
    b[123] = r.carbonation_depth_mm;
}
#[no_mangle]
pub extern "C" fn dam_cpm() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cpm_schedule(&read_params(i), i[920]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.duration_months; b[121] = r.critical_activities;
    b[122] = r.p80_months; b[123] = r.float_months;
}
#[no_mangle]
pub extern "C" fn dam_lmoments() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = lmoments_phabsim(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.l_cv; b[121] = r.l_skew; b[122] = r.q100_m3s;
    b[123] = r.wua_peak_flow; b[124] = r.wua_max_ha;
}
#[no_mangle]
pub extern "C" fn dam_protection_depth() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = protection_depth(&read_params(i), i[921]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.diff_restraint_percent;
    b[121] = r.neg_seq_percent;
    b[122] = r.trv_peak_pu; b[123] = r.ssr_risk;
    b[124] = r.loss_of_field_margin;
}
#[no_mangle]
pub extern "C" fn dam_earthing() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = earthing_insulation(&read_params(i), i[922]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.grid_resistance_ohm;
    b[121] = r.touch_voltage_v;
    b[122] = r.step_voltage_v;
    b[123] = r.bil_margin_percent;
}
#[no_mangle]
pub extern "C" fn dam_transformer_thermal() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = transformer_thermal(&read_params(i), i[923]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.hotspot_c; b[121] = r.ageing_factor;
    b[122] = r.life_years; b[123] = r.load_factor_max;
}
#[no_mangle]
pub extern "C" fn dam_cathodic() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cathodic_coating(&read_params(i), i[924]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.current_demand_a; b[121] = r.anode_mass_kg;
    b[122] = r.coating_life_years; b[123] = r.corrosion_class;
}
#[no_mangle]
pub extern "C" fn dam_acoustics_emf() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = acoustics_emf(&read_params(i), i[925]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.reverberation_s; b[121] = r.blast_ppv_mm_s;
    b[122] = r.emf_ut; b[123] = r.corona_noise_db;
}
#[no_mangle]
pub extern "C" fn dam_first_filling() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = first_filling(&read_params(i), i[926]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.stages; b[121] = r.duration_months;
    b[122] = r.trigger_displacement_mm;
    b[123] = r.trigger_seepage_l_s;
}
#[no_mangle]
pub extern "C" fn dam_commissioning() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = commissioning_tests(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.gibson_efficiency_percent;
    b[121] = r.load_rejection_overspeed_percent;
    b[122] = r.governor_droop_percent;
    b[123] = r.guarantee_margin_percent;
}
#[no_mangle]
pub extern "C" fn dam_concrete_quality() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = concrete_quality(&read_params(i), i[927]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.acceptance_probability;
    b[121] = r.rebound_strength_mpa;
    b[122] = r.upv_km_s;
    b[123] = r.characteristic_strength_mpa;
}
#[no_mangle]
pub extern "C" fn dam_bid_fidic() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bid_fidic_delay(&read_params(i), i[928]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.winning_score; b[121] = r.abnormally_low_flag;
    b[122] = r.contractor_risk_percent;
    b[123] = r.delay_weeks; b[124] = r.delay_cost;
}
#[no_mangle]
pub extern "C" fn dam_construction_safety() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = construction_safety(&read_params(i), i[929]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.lift_utilisation_percent;
    b[121] = r.gallery_o2_percent;
    b[122] = r.rescue_time_min; b[123] = r.ltifr;
}
#[no_mangle]
pub extern "C" fn dam_fitness() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = fitness_obsolescence(&read_params(i), i[930]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.ffs_margin; b[121] = r.obsolescence_risk;
    b[122] = r.printed_spare_lead_days;
    b[123] = r.life_extension_years;
}
#[no_mangle]
pub extern "C" fn dam_wfd() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = wfd_status(&read_params(i), i[931]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.status_class; b[121] = r.ecological_potential;
    b[122] = r.hmwb_designated; b[123] = r.mitigation_measures;
}
#[no_mangle]
pub extern "C" fn dam_species_conn() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = species_connectivity(&read_params(i), i[932]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.connectivity_index; b[121] = r.patches;
    b[122] = r.corridor_km; b[123] = r.offset_ratio;
}
#[no_mangle]
pub extern "C" fn dam_distributional() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = distributional_cba(&read_params(i), i[933]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120..125].copy_from_slice(&r.quintile_benefits);
    b[125] = r.gini_change;
    b[126] = r.women_time_saved_h_day;
    b[127] = r.weighted_bcr;
}
#[no_mangle]
pub extern "C" fn dam_risk_perception() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = risk_perception(&read_params(i), i[934]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.compliance_a_percent;
    b[121] = r.compliance_b_percent;
    b[122] = r.trust_score; b[123] = r.salience_score;
}
#[no_mangle]
pub extern "C" fn dam_particle_filter() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = particle_filter_dq(&read_params(i), i[935]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.pf_rmse_percent;
    b[121] = r.kalman_rmse_percent;
    b[122] = r.data_quality_score;
    b[123] = r.rating_shift_percent;
}
#[no_mangle]
pub extern "C" fn dam_cyber_ai() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cyber_ai_privacy(&read_params(i), i[936]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.zones; b[121] = r.conduits;
    b[122] = r.model_card_completeness;
    b[123] = r.privacy_risk;
}

// ---- Post-meta-ultimate labs ----
// Inputs 937..955 (see web/app.js)
use crate::{ancient_dams, auction_market_power, balancing_totex,
    bathing_legionella_slalom, dea_benchmarking, diagnostics_electrical,
    furan_bushing, gauging_unit_hydrograph, gic_space_weather,
    gpr_halfcell, hydrophone_music, ice_stupa_glacier,
    intake_blockage_impulse, modal_analysis, prestige_protest, press_story,
    pump_valve_bearing, salinisation_canal, thermokarst_fog,
    voltage_stability};

#[no_mangle]
pub extern "C" fn dam_diagnostics() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = diagnostics_electrical(&read_params(i), i[937]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.sideband_db; b[121] = r.elcid_ma;
    b[122] = r.interturn_severity; b[123] = r.broken_bar_count;
}
#[no_mangle]
pub extern "C" fn dam_furan() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = furan_bushing(&read_params(i), i[938]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.degree_polymerisation;
    b[121] = r.tan_delta_percent;
    b[122] = r.oltc_wear_percent;
    b[123] = r.remaining_life_years;
}
#[no_mangle]
pub extern "C" fn dam_modal() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = modal_analysis(&read_params(i), i[939]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120..125].copy_from_slice(&r.frequencies_hz);
    b[125] = r.damping_percent;
    b[126] = r.model_update_error_percent;
    b[127] = r.damage_index;
}
#[no_mangle]
pub extern "C" fn dam_gpr() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gpr_halfcell(&read_params(i), i[940]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.rebar_cover_mm;
    b[121] = r.corrosion_potential_mv;
    b[122] = r.maturity_strength_mpa;
    b[123] = r.delamination_frac;
}
#[no_mangle]
pub extern "C" fn dam_gauging_uh() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gauging_unit_hydrograph(&read_params(i), i[941]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.adcp_uncertainty_percent;
    b[121] = r.loop_rating_shift_percent;
    b[122] = r.uh_peak_m3s;
    b[140..156].copy_from_slice(&r.uh_ordinates);
}
#[no_mangle]
pub extern "C" fn dam_pump_valve() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = pump_valve_bearing(&read_params(i), i[942]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.npsh_margin_m;
    b[121] = r.pat_efficiency_percent;
    b[122] = r.valve_dissipation_percent;
    b[123] = r.oil_whirl_hz;
}
#[no_mangle]
pub extern "C" fn dam_voltage_stability() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = voltage_stability(&read_params(i), i[943]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.collapse_margin_percent;
    b[121] = r.eigenvalue_damping_percent;
    b[122] = r.agc_response_mw_min;
    b[123] = r.qv_sensitivity;
}
#[no_mangle]
pub extern "C" fn dam_auction() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = auction_market_power(&read_params(i), i[944]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.clearing_price; b[121] = r.hhi;
    b[122] = r.pivotal_supplier; b[123] = r.consumer_surplus;
}
#[no_mangle]
pub extern "C" fn dam_dea() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = dea_benchmarking(&read_params(i), i[945]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.efficiency_score;
    b[121] = r.frontier_gap_percent;
    b[122] = r.price_cap_change_percent;
    b[123] = r.totex_incentive;
}
#[no_mangle]
pub extern "C" fn dam_gic() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gic_space_weather(&read_params(i), i[946]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.gic_amps; b[121] = r.saturation_percent;
    b[122] = r.harmonic_thd_percent; b[123] = r.trip_risk;
}
#[no_mangle]
pub extern "C" fn dam_balancing() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = balancing_totex(&read_params(i), i[947]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.balancing_cost_year; b[121] = r.imbalance_mwh;
    b[122] = r.totex_saving; b[123] = r.flexibility_value;
}
#[no_mangle]
pub extern "C" fn dam_intake_blockage() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = intake_blockage_impulse(&read_params(i), i[948]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.blockage_percent;
    b[121] = r.output_loss_percent;
    b[122] = r.avalanche_wave_m;
    b[123] = r.iceberg_wave_m;
}
#[no_mangle]
pub extern "C" fn dam_thermokarst_fog() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = thermokarst_fog(&read_params(i), i[949]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.slump_sediment_mm3;
    b[121] = r.fog_yield_l_m2_day;
    b[122] = r.dew_yield_l_m2_day;
    b[123] = r.shoreline_retreat_m_year;
}
#[no_mangle]
pub extern "C" fn dam_ice_stupa() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ice_stupa_glacier(&read_params(i), i[950]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.stupa_volume_m3; b[121] = r.melt_delay_days;
    b[122] = r.glacier_melt_reduction_percent;
    b[123] = r.irrigation_ha;
}
#[no_mangle]
pub extern "C" fn dam_bathing() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bathing_legionella_slalom(&read_params(i), i[951]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.ecoli_cfu_100ml; b[121] = r.legionella_risk;
    b[122] = r.slalom_flow_m3s; b[123] = r.bathing_class;
}
#[no_mangle]
pub extern "C" fn dam_salinisation() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = salinisation_canal(&read_params(i), i[952]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.soil_ec_ds_m; b[121] = r.drainage_need_mm;
    b[122] = r.yield_loss_percent;
    b[123] = r.canal_automation_saving_percent;
}
#[no_mangle]
pub extern "C" fn dam_ancient() {
    let r = ancient_dams();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.oldest_age_years;
    b[121] = r.survival_rate_percent;
    b[122] = r.dujiangyan_age_years;
    b[123] = r.heritage_score;
}
#[no_mangle]
pub extern "C" fn dam_prestige_protest() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = prestige_protest(&read_params(i), i[953]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.prestige_index;
    b[121] = r.protest_probability;
    b[122] = r.social_licence;
    b[123] = r.diplomacy_leverage;
}
#[no_mangle]
pub extern "C" fn dam_press_story() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = press_story(&read_params(i), i[954]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.reach_people; b[121] = r.sentiment;
    b[122] = r.headline_score; b[123] = r.correction_risk;
}
#[no_mangle]
pub extern "C" fn dam_hydrophone() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = hydrophone_music(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.dominant_freq_hz;
    b[121] = r.soundscape_index;
    b[122] = r.fish_chorus_db;
    b[123] = r.organ_pipe_length_m;
}

// ---- Trans-meta-ultimate labs ----
// Inputs 955..972 (see web/app.js)
use crate::{boomtown, concession_bot, convergence_study, crossing_tunnel_cable,
    ekf_ukf_fdi, fire_hydrogen, fuzzy_sliding_gate,
    golden_benchmark, gravity_wind_ev, habitat_features,
    internal_erosion_modes, interval_fuzzy_ds, lqr_hinf_governor,
    operator_fatigue, property_tests, psha_aftershock, safeguards_ifc,
    sulfate_def, symbolic_causal, tsunami_dust_heat,
    wastewater_stormwater, wavelet_cyclostationary};

#[no_mangle]
pub extern "C" fn dam_property() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = property_tests(&read_params(i), i[955]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.trials;
    b[121] = r.violations;
    b[122] = r.invariant_coverage_percent;
    b[123] = r.worst_case_fs;
}
#[no_mangle]
pub extern "C" fn dam_convergence() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = convergence_study(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120..124].copy_from_slice(&r.errors);
    b[124] = r.observed_order;
    b[125] = r.richardson_estimate;
    b[126] = r.grid_convergence_index_percent;
}
#[no_mangle]
pub extern "C" fn dam_interval_fuzzy() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = interval_fuzzy_ds(&read_params(i), i[956]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.interval_low;
    b[121] = r.interval_high;
    b[122] = r.belief;
    b[123] = r.plausibility;
    b[124] = r.fuzzy_centroid;
}
#[no_mangle]
pub extern "C" fn dam_symbolic() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = symbolic_causal(&read_params(i), i[957]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.discovered_exponent;
    b[121] = r.fit_r2;
    b[122] = r.causal_effect_mwh;
    b[123] = r.counterfactual_revenue;
}
#[no_mangle]
pub extern "C" fn dam_golden() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = golden_benchmark(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.golden_cases;
    b[121] = r.regressions;
    b[122] = r.median_lab_ms;
    b[123] = r.slowest_lab_ms;
}
#[no_mangle]
pub extern "C" fn dam_lqr() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = lqr_hinf_governor(&read_params(i), i[958]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.gain_k1;
    b[121] = r.gain_k2;
    b[122] = r.settling_s;
    b[123] = r.robustness_margin_db;
}
#[no_mangle]
pub extern "C" fn dam_ekf() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ekf_ukf_fdi(&read_params(i), i[959]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.ekf_rmse_percent;
    b[121] = r.ukf_rmse_percent;
    b[122] = r.detection_delay_days;
    b[123] = r.false_alarm_rate;
}
#[no_mangle]
pub extern "C" fn dam_wavelet() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = wavelet_cyclostationary(&read_params(i), i[960]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.snr_gain_db;
    b[121] = r.cyclic_freq_hz;
    b[122] = r.retained_energy_percent;
    b[123] = r.denoised_rmse_percent;
}
#[no_mangle]
pub extern "C" fn dam_fuzzy_gate() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = fuzzy_sliding_gate(&read_params(i), i[961]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.overshoot_percent;
    b[121] = r.settling_min;
    b[122] = r.chattering_index;
    b[123] = r.level_rmse_m;
}
#[no_mangle]
pub extern "C" fn dam_types2_lab() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = crate::dam_types2(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.gabion_cost_per_m;
    b[121] = r.timber_life_years;
    b[122] = r.asphalt_core_leakage_l_s;
    b[123] = r.geomembrane_life_years;
}
#[no_mangle]
pub extern "C" fn dam_sulfate() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = sulfate_def(&read_params(i), i[962]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.expansion_percent;
    b[121] = r.years_to_distress;
    b[122] = r.def_risk;
    b[123] = r.thaumasite_risk;
}
#[no_mangle]
pub extern "C" fn dam_internal_erosion() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = internal_erosion_modes(&read_params(i), i[963]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.suffusion_index;
    b[121] = r.contact_erosion_index;
    b[122] = r.hydraulic_fracture_fs;
    b[123] = r.dominant_mode;
}
#[no_mangle]
pub extern "C" fn dam_psha() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = psha_aftershock(&read_params(i), i[964]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120..128].copy_from_slice(&r.hazard_curve);
    b[128] = r.mce_pga_g;
    b[129] = r.aftershock_probability;
    b[130] = r.near_fault_factor;
}
#[no_mangle]
pub extern "C" fn dam_tsunami_dust() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = tsunami_dust_heat(&read_params(i), i[965]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.surge_m;
    b[121] = r.sand_encroachment_m_year;
    b[122] = r.heatwave_derating_percent;
    b[123] = r.dust_soiling_percent;
}
#[no_mangle]
pub extern "C" fn dam_fire_hydrogen() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = fire_hydrogen(&read_params(i), i[966]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fire_load_mj_m2;
    b[121] = r.explosion_overpressure_kpa;
    b[122] = r.detection_time_s;
    b[123] = r.suppression_coverage_percent;
}
#[no_mangle]
pub extern "C" fn dam_fatigue() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = operator_fatigue(&read_params(i), i[967]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fatigue_score;
    b[121] = r.error_multiplier;
    b[122] = r.ergonomics_score;
    b[123] = r.optimal_shift_h;
}
#[no_mangle]
pub extern "C" fn dam_safeguards() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = safeguards_ifc(&read_params(i), i[968]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.compliance_percent;
    b[121] = r.gap_count;
    b[122] = r.equator_category;
    b[123] = r.action_plan_months;
}
#[no_mangle]
pub extern "C" fn dam_concession() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = concession_bot(&read_params(i), i[969]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.tariff_per_mwh;
    b[121] = r.equity_irr_percent;
    b[122] = r.transfer_year;
    b[123] = r.availability_payment;
}
#[no_mangle]
pub extern "C" fn dam_boomtown() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = boomtown(&read_params(i), i[970]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.peak_population;
    b[121] = r.rent_inflation_percent;
    b[122] = r.local_hire_percent;
    b[123] = r.mitigation_cost;
}
#[no_mangle]
pub extern "C" fn dam_habitat_features() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = habitat_features(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.pollinator_ha;
    b[121] = r.bat_roosts;
    b[122] = r.swift_bricks;
    b[123] = r.biodiversity_gain_percent;
}
#[no_mangle]
pub extern "C" fn dam_gravity_wind() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gravity_wind_ev(&read_params(i), i[971]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.gravity_storage_mwh;
    b[121] = r.crest_wind_mw;
    b[122] = r.ev_charged_per_day;
    b[123] = r.round_trip_percent;
}
#[no_mangle]
pub extern "C" fn dam_wastewater() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = wastewater_stormwater(&read_params(i), i[972]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.reuse_mm3_year;
    b[121] = r.stormwater_capture_percent;
    b[122] = r.nutrient_recovery_t;
    b[123] = r.quality_class;
}
#[no_mangle]
pub extern "C" fn dam_crossing() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = crossing_tunnel_cable(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.tunnel_cost;
    b[121] = r.cable_car_capacity_pph;
    b[122] = r.cable_car_cost;
    b[123] = r.travel_time_min;
}

// ---- Ultra-meta labs ----
// Inputs 973..991 (see web/app.js)
use crate::{bank_storage_bubblers, baseflow_recession, battery_runaway,
    bedload_turbidity, blue_space_heat_refuge, concrete_cores,
    cpt_vs30_hoek, crest_sport, debate_peer_review, drought_contingency,
    europa_asteroid_ethics, excitation_avr, floating_solar_mooring,
    gis_pd, hydrogen_cooling, inclinometer_radar, micropollutants,
    oral_history_placenames, pit_hydroacoustic, quantile_mapping,
    radar_qpe_gpm, steel_ut_bolt, xlpe_cable};

#[no_mangle]
pub extern "C" fn dam_excitation() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = excitation_avr(&read_params(i), i[973]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.field_current_pu;
    b[121] = r.limiter_margin_percent;
    b[122] = r.diode_failure_risk;
    b[123] = r.ceiling_voltage_pu;
}
#[no_mangle]
pub extern "C" fn dam_hydrogen_cooling() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = hydrogen_cooling(&read_params(i), i[974]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.purity_percent;
    b[121] = r.windage_loss_kw;
    b[122] = r.seal_oil_flow_l_min;
    b[123] = r.brush_wear_mm_1000h;
}
#[no_mangle]
pub extern "C" fn dam_xlpe() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = xlpe_cable(&read_params(i), i[975]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.water_tree_density;
    b[121] = r.sheath_current_a;
    b[122] = r.remaining_life_years;
    b[123] = r.tan_delta;
}
#[no_mangle]
pub extern "C" fn dam_gis_pd() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gis_pd(&read_params(i), i[976]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.pd_magnitude_pc;
    b[121] = r.sf6_decomposition_ppm;
    b[122] = r.defect_class;
    b[123] = r.intervention_months;
}
#[no_mangle]
pub extern "C" fn dam_battery_runaway() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = battery_runaway(&read_params(i), i[977]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.propagation_time_min;
    b[121] = r.peak_temp_c;
    b[122] = r.second_life_soh_percent;
    b[123] = r.vent_gas_m3;
}
#[no_mangle]
pub extern "C" fn dam_floating_solar() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = floating_solar_mooring(&read_params(i), i[978]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.mooring_load_kn;
    b[121] = r.wave_height_m;
    b[122] = r.biofouling_loss_percent;
    b[123] = r.anchor_count;
}
#[no_mangle]
pub extern "C" fn dam_cpt() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cpt_vs30_hoek(&read_params(i), i[979]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.vs30_m_s;
    b[121] = r.site_class;
    b[122] = r.hoek_brown_mb;
    b[123] = r.rock_mass_strength_mpa;
}
#[no_mangle]
pub extern "C" fn dam_inclinometer() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = inclinometer_radar(&read_params(i), i[980]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.displacement_mm;
    b[121] = r.rate_mm_month;
    b[122] = r.shear_zone_depth_m;
    b[123] = r.alarm_level;
}
#[no_mangle]
pub extern "C" fn dam_cores() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = concrete_cores(&read_params(i), i[981]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.core_strength_mpa;
    b[121] = r.pullout_strength_mpa;
    b[122] = r.asr_gel_present;
    b[123] = r.delamination_percent;
}
#[no_mangle]
pub extern "C" fn dam_steel_ut() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = steel_ut_bolt(&read_params(i), i[982]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.flaw_size_mm;
    b[121] = r.bolt_tension_kn;
    b[122] = r.weld_acceptance_percent;
    b[123] = r.fatigue_life_years;
}
#[no_mangle]
pub extern "C" fn dam_bedload() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bedload_turbidity(&read_params(i), i[983]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.bedload_t_year;
    b[121] = r.turbidity_ntu;
    b[122] = r.survey_volume_change_mm3;
    b[123] = r.calibration_r2;
}
#[no_mangle]
pub extern "C" fn dam_pit() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = pit_hydroacoustic(&read_params(i), i[984]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.detection_efficiency_percent;
    b[121] = r.fish_count;
    b[122] = r.benthic_index;
    b[123] = r.diatom_index;
}
#[no_mangle]
pub extern "C" fn dam_micropollutants() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = micropollutants(&read_params(i), i[985]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.microplastics_per_l;
    b[121] = r.pfas_ng_l;
    b[122] = r.geosmin_ng_l;
    b[123] = r.treatment_removal_percent;
}
#[no_mangle]
pub extern "C" fn dam_radar_qpe() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = radar_qpe_gpm(&read_params(i), i[986]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.merged_rainfall_mm;
    b[121] = r.gauge_bias_percent;
    b[122] = r.satellite_skill;
    b[123] = r.flood_warning_lead_h;
}
#[no_mangle]
pub extern "C" fn dam_quantile_map() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = quantile_mapping(&read_params(i), i[987]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.bias_before_percent;
    b[121] = r.bias_after_percent;
    b[122] = r.extreme_change_percent;
    b[123] = r.mean_change_percent;
}
#[no_mangle]
pub extern "C" fn dam_baseflow() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = baseflow_recession(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.baseflow_index;
    b[121] = r.recession_constant_days;
    b[122] = r.soil_moisture_mm;
    b[123] = r.quickflow_percent;
}
#[no_mangle]
pub extern "C" fn dam_bank_storage() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bank_storage_bubblers(&read_params(i), i[988]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.bank_storage_mm3;
    b[121] = r.bubbler_airflow_m3_min;
    b[122] = r.mixing_depth_m;
    b[123] = r.do_gain_mg_l;
}
#[no_mangle]
pub extern "C" fn dam_drought_contingency() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = drought_contingency(&read_params(i), i[989]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.stage;
    b[121] = r.restriction_saving_percent;
    b[122] = r.months_of_supply;
    b[123] = r.trigger_storage_percent;
}
#[no_mangle]
pub extern "C" fn dam_debate() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = debate_peer_review(&read_params(i), i[990]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.pro_score;
    b[121] = r.con_score;
    b[122] = r.reviewer_agreement;
    b[123] = r.decision_confidence;
}
#[no_mangle]
pub extern "C" fn dam_oral_history() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = oral_history_placenames(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.interviews;
    b[121] = r.place_names;
    b[122] = r.archive_hours;
    b[123] = r.language_vitality;
}
#[no_mangle]
pub extern "C" fn dam_blue_space() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = blue_space_heat_refuge(&read_params(i), i[991]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.wellbeing_gain_percent;
    b[121] = r.heat_refuge_capacity;
    b[122] = r.visits_year;
    b[123] = r.mortality_reduction_percent;
}
#[no_mangle]
pub extern "C" fn dam_crest_sport() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = crest_sport(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.marathon_laps;
    b[121] = r.rowing_course_m;
    b[122] = r.surf_wave_m;
    b[123] = r.participants_year;
}
#[no_mangle]
pub extern "C" fn dam_europa() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = europa_asteroid_ethics(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.europa_power_mw;
    b[121] = r.asteroid_water_t;
    b[122] = r.automation_ethics_score;
    b[123] = r.oversight_level;
}

// ---- Hyper-meta labs ----
// Inputs 992..1016 (see web/app.js)
use crate::{cofferdam_closure, problem_soils, fault_rupture, nappe_gate_abrasion, meander_floodplain, rockfall_smoke, gum_uncertainty, ptp_gnss, cosmic_ray_seu, photogrammetry_thermal, inspection_robots, bim5d_cobie, cmaes_diffev, adaptive_timestep, smr_fusion_cooling, otec_wave_current, efuels_methanol, bacterial_graphene, phasechange_aerogel, reinsurance_ils, pension_carbon_border, virtual_water, climate_migration, election_grievance, refinance_icold};

#[no_mangle]
pub extern "C" fn dam_cofferdam_closure() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cofferdam_closure(&read_params(i), i[992]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.cofferdam_height_m;
    b[121] = r.closure_velocity_ms;
    b[122] = r.rock_size_m;
    b[123] = r.overtopping_risk;
}
#[no_mangle]
pub extern "C" fn dam_problem_soils() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = problem_soils(&read_params(i), i[993]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.dispersivity_index;
    b[121] = r.collapse_settlement_mm;
    b[122] = r.swell_pressure_kpa;
    b[123] = r.lateral_spreading_m;
}
#[no_mangle]
pub extern "C" fn dam_fault_rupture() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = fault_rupture(&read_params(i), i[994]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.displacement_m;
    b[121] = r.crack_width_mm;
    b[122] = r.gallery_offset_mm;
    b[123] = r.repair_months;
}
#[no_mangle]
pub extern "C" fn dam_nappe_gate_abrasion() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = nappe_gate_abrasion(&read_params(i), i[995]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.nappe_oscillation_hz;
    b[121] = r.seal_leakage_l_s;
    b[122] = r.abrasion_mm_year;
    b[123] = r.vibration_risk;
}
#[no_mangle]
pub extern "C" fn dam_meander_floodplain() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = meander_floodplain(&read_params(i), i[996]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.migration_m_year;
    b[121] = r.avulsion_probability;
    b[122] = r.floodplain_storage_mm3;
    b[123] = r.habitat_gain_percent;
}
#[no_mangle]
pub extern "C" fn dam_rockfall_smoke() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = rockfall_smoke(&read_params(i), i[997]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.rockfall_energy_kj;
    b[121] = r.barrier_height_m;
    b[122] = r.smoke_pm25;
    b[123] = r.ash_turbidity_ntu;
}
#[no_mangle]
pub extern "C" fn dam_gum_uncertainty() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gum_uncertainty(&read_params(i), i[998]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.combined_uncertainty_percent;
    b[121] = r.expanded_k2_percent;
    b[122] = r.dominant_contributor;
    b[123] = r.traceability_levels;
}
#[no_mangle]
pub extern "C" fn dam_ptp_gnss() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ptp_gnss(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.time_offset_ns;
    b[121] = r.gnss_precision_mm;
    b[122] = r.total_station_mm;
    b[123] = r.network_redundancy;
}
#[no_mangle]
pub extern "C" fn dam_cosmic_ray_seu() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cosmic_ray_seu(&read_params(i), i[1000]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.upset_rate_per_year;
    b[121] = r.mtbf_years;
    b[122] = r.ecc_correction_percent;
    b[123] = r.altitude_factor;
}
#[no_mangle]
pub extern "C" fn dam_photogrammetry_thermal() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = photogrammetry_thermal(&read_params(i), i[1001]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.gsd_cm;
    b[121] = r.orthomosaic_accuracy_cm;
    b[122] = r.thermal_leak_delta_c;
    b[123] = r.algae_cover_percent;
}
#[no_mangle]
pub extern "C" fn dam_inspection_robots() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = inspection_robots(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.climbing_coverage_percent;
    b[121] = r.snake_gallery_m;
    b[122] = r.quadruped_patrol_km;
    b[123] = r.cost_saving_percent;
}
#[no_mangle]
pub extern "C" fn dam_bim5d_cobie() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bim5d_cobie(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.clash_count;
    b[121] = r.quantity_concrete_m3;
    b[122] = r.cost_variance_percent;
    b[123] = r.cobie_assets;
}
#[no_mangle]
pub extern "C" fn dam_cmaes_diffev() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cmaes_diffev(&read_params(i), i[1004]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.cmaes_best;
    b[121] = r.diffev_best;
    b[122] = r.evaluations;
    b[123] = r.convergence_ratio;
}
#[no_mangle]
pub extern "C" fn dam_adaptive_timestep() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = adaptive_timestep(&read_params(i), i[1005]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.mean_step_days;
    b[121] = r.error_estimate_percent;
    b[122] = r.speedup_factor;
    b[123] = r.rejected_steps_percent;
}
#[no_mangle]
pub extern "C" fn dam_smr_fusion_cooling() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = smr_fusion_cooling(&read_params(i), i[1006]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.cooling_flow_m3s;
    b[121] = r.thermal_plume_c;
    b[122] = r.capacity_factor_loss_percent;
    b[123] = r.water_consumption_mm3;
}
#[no_mangle]
pub extern "C" fn dam_otec_wave_current() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = otec_wave_current(&read_params(i), i[1007]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.otec_mw;
    b[121] = r.wave_mw;
    b[122] = r.current_mw;
    b[123] = r.capacity_factor_percent;
}
#[no_mangle]
pub extern "C" fn dam_efuels_methanol() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = efuels_methanol(&read_params(i), i[1008]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.methanol_t_year;
    b[121] = r.saf_litres_year;
    b[122] = r.co2_recycled_t;
    b[123] = r.cost_per_litre;
}
#[no_mangle]
pub extern "C" fn dam_bacterial_graphene() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bacterial_graphene(&read_params(i), i[1009]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.healing_efficiency_percent;
    b[121] = r.strength_gain_percent;
    b[122] = r.carbon_saving_percent;
    b[123] = r.cost_premium_percent;
}
#[no_mangle]
pub extern "C" fn dam_phasechange_aerogel() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = phasechange_aerogel(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.thermal_storage_mwh;
    b[121] = r.gallery_temp_swing_c;
    b[122] = r.insulation_r_value;
    b[123] = r.payback_years;
}
#[no_mangle]
pub extern "C" fn dam_reinsurance_ils() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = reinsurance_ils(&read_params(i), i[1011]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.tower_limit;
    b[121] = r.attachment_point;
    b[122] = r.ils_spread_bps;
    b[123] = r.expected_loss;
}
#[no_mangle]
pub extern "C" fn dam_pension_carbon_border() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = pension_carbon_border(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.allocation_percent;
    b[121] = r.portfolio_yield_percent;
    b[122] = r.cbam_cost_year;
    b[123] = r.ets_price;
}
#[no_mangle]
pub extern "C" fn dam_virtual_water() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = virtual_water(&read_params(i), i[1013]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.virtual_water_mm3;
    b[121] = r.food_equivalent_t;
    b[122] = r.trade_balance_mm3;
    b[123] = r.water_productivity;
}
#[no_mangle]
pub extern "C" fn dam_climate_migration() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = climate_migration(&read_params(i), i[1014]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.displaced_people;
    b[121] = r.host_capacity;
    b[122] = r.adaptation_cost;
    b[123] = r.return_rate_percent;
}
#[no_mangle]
pub extern "C" fn dam_election_grievance() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = election_grievance(&read_params(i), i[1015]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.timing_advantage_percent;
    b[121] = r.grievance_cases;
    b[122] = r.resolution_days;
    b[123] = r.satisfaction_percent;
}
#[no_mangle]
pub extern "C" fn dam_refinance_icold() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = refinance_icold(&read_params(i), i[1016]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.refinance_saving;
    b[121] = r.owner_capability_score;
    b[122] = r.bulletins_tracked;
    b[123] = r.divestment_value;
}

// ---- Interaction-complexity labs ----
// Inputs 1024..1041 (see web/app.js)
use crate::{causal_loop_diagram, chain_climate_carbon, chain_ice_cascade,
    chain_seismic_gate, chain_sediment_licence, chain_slope_wave,
    compound_state_dependent, cosim_master, coupling_bus, delay_dynamics,
    ecological_cascade, feedback_loops, financial_cascade, hysteresis,
    infrastructure_cascade, institutional_agents, interaction_matrix,
    multiscale_ensemble, persistent_consequence, regime_map,
    sobol_interactions, system_dynamics, thmc_foundation,
    tipping_early_warning};

#[no_mangle]
pub extern "C" fn dam_coupling_bus() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = coupling_bus(&read_params(i), i[1024]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.variables;
    b[121] = r.subscriptions;
    b[122] = r.coupling_strength;
    b[123] = r.convergence_iterations;
    b[140..164].copy_from_slice(&r.state_series);
}
#[no_mangle]
pub extern "C" fn dam_persistent() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = persistent_consequence(&read_params(i), i[1025]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fs_before;
    b[121] = r.fs_after_event;
    b[122] = r.fs_after_repair;
    b[123] = r.repair_cost;
    b[140..164].copy_from_slice(&r.fs_series);
}
#[no_mangle]
pub extern "C" fn dam_cosim() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cosim_master(&read_params(i), i[1026]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fast_steps;
    b[121] = r.slow_steps;
    b[122] = r.splitting_error_percent;
    b[123] = r.speedup_factor;
}
#[no_mangle]
pub extern "C" fn dam_interaction_matrix() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = interaction_matrix(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.strongest_amplifying;
    b[121] = r.strongest_damping;
    b[122] = r.mean_coupling;
    b[140..204].copy_from_slice(&r.matrix);
}
#[no_mangle]
pub extern "C" fn dam_thmc() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = thmc_foundation(&read_params(i), i[1027]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.temperature_c;
    b[121] = r.pore_pressure_kpa;
    b[122] = r.stress_mpa;
    b[123] = r.reaction_extent;
    b[124] = r.coupling_index;
}
#[no_mangle]
pub extern "C" fn dam_chain_slope() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = chain_slope_wave(&read_params(i), i[1028]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.slope_fs_min;
    b[121] = r.landslide_mm3;
    b[122] = r.wave_m;
    b[123] = r.overtopping_mm3;
    b[124] = r.trigger_month;
    b[140..164].copy_from_slice(&r.fs_series);
}
#[no_mangle]
pub extern "C" fn dam_chain_sediment() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = chain_sediment_licence(&read_params(i), i[1029]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.storage_loss_percent;
    b[121] = r.tdg_percent;
    b[122] = r.fish_index;
    b[123] = r.revenue_change_percent;
    b[124] = r.reliability;
    b[140..164].copy_from_slice(&r.fish_series);
}
#[no_mangle]
pub extern "C" fn dam_chain_climate() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = chain_climate_carbon(&read_params(i), i[1030]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.stratification_days;
    b[121] = r.ghg_g_kwh;
    b[122] = r.carbon_price;
    b[123] = r.drawdown_m_month;
    b[124] = r.bank_fs;
}
#[no_mangle]
pub extern "C" fn dam_chain_seismic() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = chain_seismic_gate(&read_params(i), i[1031]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.crack_depth_m;
    b[121] = r.uplift_increase_percent;
    b[122] = r.sliding_fs;
    b[123] = r.gate_misalignment_mm;
    b[124] = r.flood_release_shortfall_percent;
}
#[no_mangle]
pub extern "C" fn dam_chain_ice() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = chain_ice_cascade(&read_params(i), i[1032]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.blockage_percent;
    b[121] = r.hammer_peak_m;
    b[122] = r.fatigue_damage_percent;
    b[123] = r.outage_hours;
    b[124] = r.price_spike_percent;
    b[125] = r.cascade_dams;
}
#[no_mangle]
pub extern "C" fn dam_feedback_loops() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = feedback_loops(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.dominant_loop;
    b[121] = r.reinforcing_count;
    b[122] = r.balancing_count;
    b[140..146].copy_from_slice(&r.loop_gains);
}
#[no_mangle]
pub extern "C" fn dam_hysteresis() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = hysteresis(&read_params(i), i[1033]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.loop_area;
    b[121] = r.crack_opening_mm;
    b[122] = r.crack_residual_mm;
    b[140..164].copy_from_slice(&r.curve);
}
#[no_mangle]
pub extern "C" fn dam_tipping() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = tipping_early_warning(&read_params(i), i[1034]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.threshold;
    b[121] = r.warning_lead_months;
    b[122] = r.variance_ratio;
    b[123] = r.autocorr;
    b[140..164].copy_from_slice(&r.indicator_series);
}
#[no_mangle]
pub extern "C" fn dam_delay() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = delay_dynamics(&read_params(i), i[1035]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.delay_years;
    b[121] = r.oscillation_period_years;
    b[122] = r.overshoot_percent;
    b[123] = r.stability_margin;
}
#[no_mangle]
pub extern "C" fn dam_regime_map() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = regime_map(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.stable_frac;
    b[121] = r.oscillatory_frac;
    b[122] = r.drought_locked_frac;
    b[123] = r.spill_frac;
    b[140..572].copy_from_slice(&r.grid);
}
#[no_mangle]
pub extern "C" fn dam_infra_cascade() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = infrastructure_cascade(&read_params(i), i[1036]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.nodes_affected;
    b[121] = r.cascade_depth;
    b[122] = r.service_loss_percent;
    b[123] = r.recovery_days;
}
#[no_mangle]
pub extern "C" fn dam_financial_cascade() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = financial_cascade(&read_params(i), i[1037]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.covenant_headroom_percent;
    b[121] = r.maintenance_deferral_percent;
    b[122] = r.reliability_drop_percent;
    b[123] = r.premium_increase_percent;
}
#[no_mangle]
pub extern "C" fn dam_eco_cascade() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ecological_cascade(&read_params(i), i[1038]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fishery_change_percent;
    b[121] = r.livelihood_change_percent;
    b[122] = r.migration_people;
    b[123] = r.political_pressure;
    b[124] = r.reoperation_probability;
}
#[no_mangle]
pub extern "C" fn dam_compound_state() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = compound_state_dependent(&read_params(i), i[1039]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.first_damage_percent;
    b[121] = r.second_damage_percent;
    b[122] = r.carryover_multiplier;
    b[123] = r.combined_loss;
}
#[no_mangle]
pub extern "C" fn dam_sobol_interactions() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = sobol_interactions(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.second_order_max;
    b[121] = r.interaction_share_percent;
    b[122] = r.dominant_pair;
    b[140..145].copy_from_slice(&r.first_order);
}
#[no_mangle]
pub extern "C" fn dam_causal_loop() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = causal_loop_diagram(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.nodes;
    b[121] = r.edges;
    b[122] = r.reinforcing_loops;
    b[123] = r.balancing_loops;
}
#[no_mangle]
pub extern "C" fn dam_system_dynamics() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = system_dynamics(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.stocks;
    b[121] = r.flows;
    b[122] = r.equilibrium_level_frac;
    b[123] = r.dominant_time_constant_years;
}
#[no_mangle]
pub extern "C" fn dam_institutional_agents() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = institutional_agents(&read_params(i), i[1040]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.operator_score;
    b[121] = r.regulator_score;
    b[122] = r.market_score;
    b[123] = r.community_score;
    b[140..164].copy_from_slice(&r.score_series);
}
#[no_mangle]
pub extern "C" fn dam_multiscale() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = multiscale_ensemble(&read_params(i), i[1041]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fast_runs;
    b[121] = r.seasonal_runs;
    b[122] = r.decadal_runs;
    b[123] = r.outcome_spread_percent;
}

// ---- Deep-interaction labs ----
// Inputs 1042..1062 (see web/app.js)
use crate::{adversarial_forecast, behavioural_bias, bifurcation_lyapunov,
    conformal_prediction, control_barrier, counterfactual_twin,
    das_sensing, dmd_koopman, dro, evolutionary_cooperation, food_web,
    fram, levee_effect, mean_field_game, muon_tomography,
    npz_biogeochem, panarchy, principal_agent, reachability, rebound,
    reservoir_atmosphere, river_aquifer_floodplain, river_network,
    schisto, sediment_vegetation, sindy_neural_ode, soc_powerlaw,
    temporal_logic, transfer_entropy, viability};

#[no_mangle]
pub extern "C" fn dam_counterfactual() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = counterfactual_twin(&read_params(i), i[1042]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.regret;
    b[121] = r.revenue_difference;
    b[122] = r.level_difference_m;
    b[123] = r.better_decision;
}
#[no_mangle]
pub extern "C" fn dam_npz() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = npz_biogeochem(&read_params(i), i[1043]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.phytoplankton_peak;
    b[121] = r.zooplankton_final;
    b[122] = r.oxygen_min_mg_l;
    b[123] = r.bloom_days;
    b[140..164].copy_from_slice(&r.phyto_series);
}
#[no_mangle]
pub extern "C" fn dam_food_web() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = food_web(&read_params(i), i[1044]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.prey_final;
    b[121] = r.predator_final;
    b[122] = r.oscillation_period_years;
    b[123] = r.collapse_risk;
    b[140..164].copy_from_slice(&r.prey_series);
}
#[no_mangle]
pub extern "C" fn dam_schisto() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = schisto(&read_params(i), i[1045]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.snail_density;
    b[121] = r.prevalence_percent;
    b[122] = r.r0;
    b[123] = r.control_cost_per_case;
}
#[no_mangle]
pub extern "C" fn dam_sed_veg() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = sediment_vegetation(&read_params(i), i[1046]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.channel_width_m;
    b[121] = r.flood_level_rise_m;
    b[122] = r.vegetation_cover_percent;
    b[123] = r.reset_flow_m3s;
    b[140..164].copy_from_slice(&r.width_series);
}
#[no_mangle]
pub extern "C" fn dam_res_atmosphere() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = reservoir_atmosphere(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.evaporation_recycling_percent;
    b[121] = r.breeze_m_s;
    b[122] = r.fog_days_year;
    b[123] = r.downwind_rain_change_percent;
}
#[no_mangle]
pub extern "C" fn dam_river_aquifer() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = river_aquifer_floodplain(&read_params(i), i[1047]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.exchange_flow_m3s;
    b[121] = r.flood_attenuation_percent;
    b[122] = r.baseflow_gain_m3s;
    b[123] = r.residence_years;
}
#[no_mangle]
pub extern "C" fn dam_bifurcation() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bifurcation_lyapunov(&read_params(i), i[1048]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.lyapunov;
    b[121] = r.regime_code;
    b[140..164].copy_from_slice(&r.bifurcation_series);
}
#[no_mangle]
pub extern "C" fn dam_transfer_entropy() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = transfer_entropy(&read_params(i), i[1049]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.te_x_to_y;
    b[121] = r.te_y_to_x;
    b[122] = r.granger_f;
    b[123] = r.dominant_direction;
}
#[no_mangle]
pub extern "C" fn dam_dmd() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = dmd_koopman(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.dominant_eigenvalue;
    b[121] = r.frequency_hz;
    b[122] = r.decay_rate;
    b[123] = r.modes_retained;
}
#[no_mangle]
pub extern "C" fn dam_sindy() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = sindy_neural_ode(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.terms_discovered;
    b[121] = r.coefficient_error_percent;
    b[122] = r.hybrid_rmse;
    b[123] = r.mechanistic_rmse;
}
#[no_mangle]
pub extern "C" fn dam_soc() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = soc_powerlaw(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.power_law_exponent;
    b[121] = r.max_avalanche;
    b[140..152].copy_from_slice(&r.histogram);
}
#[no_mangle]
pub extern "C" fn dam_river_network() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = river_network(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.strahler_order;
    b[121] = r.fractal_dimension;
    b[122] = r.bifurcation_ratio;
    b[123] = r.drainage_density;
}
#[no_mangle]
pub extern "C" fn dam_levee_effect() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = levee_effect(&read_params(i), i[1050]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.development_growth_percent;
    b[121] = r.expected_damage_ratio;
    b[122] = r.paradox;
    b[123] = r.exposure_value;
}
#[no_mangle]
pub extern "C" fn dam_rebound() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = rebound(&read_params(i), i[1051]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.rebound_percent;
    b[121] = r.net_saving_percent;
    b[122] = r.backfire;
}
#[no_mangle]
pub extern "C" fn dam_panarchy() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = panarchy(&read_params(i), i[1052]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.phase_code;
    b[121] = r.resilience;
    b[122] = r.cross_scale_link;
    b[123] = r.release_probability;
}
#[no_mangle]
pub extern "C" fn dam_fram() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = fram(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.functions;
    b[121] = r.resonance_index;
    b[122] = r.variability_score;
    b[123] = r.dampening_priority;
}
#[no_mangle]
pub extern "C" fn dam_behavioural() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = behavioural_bias(&read_params(i), i[1053]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.prospect_value;
    b[121] = r.availability_multiplier;
    b[122] = r.decision_error_percent;
    b[123] = r.loss_aversion;
}
#[no_mangle]
pub extern "C" fn dam_evo_coop() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = evolutionary_cooperation(&read_params(i), i[1054]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.cooperation_fraction;
    b[121] = r.payoff_advantage;
    b[140..164].copy_from_slice(&r.series);
}
#[no_mangle]
pub extern "C" fn dam_mean_field() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = mean_field_game(&read_params(i), i[1055]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.extraction_equilibrium;
    b[121] = r.tragedy_index;
    b[122] = r.welfare_loss_percent;
}
#[no_mangle]
pub extern "C" fn dam_principal_agent() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = principal_agent(&read_params(i), i[1056]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.incentive_intensity;
    b[121] = r.effort;
    b[122] = r.agency_cost_percent;
}
#[no_mangle]
pub extern "C" fn dam_viability() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = viability(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.safe_volume_fraction;
    b[121] = r.kernel_min_level;
    b[122] = r.kernel_max_level;
    b[123] = r.boundary_distance;
}
#[no_mangle]
pub extern "C" fn dam_control_barrier() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = control_barrier(&read_params(i), i[1057]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.barrier_value;
    b[121] = r.max_safe_release;
    b[122] = r.intervention_rate_percent;
}
#[no_mangle]
pub extern "C" fn dam_reachability() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = reachability(&read_params(i), i[1058]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.reachable_min_level;
    b[121] = r.reachable_max_level;
    b[122] = r.unsafe_probability;
}
#[no_mangle]
pub extern "C" fn dam_temporal_logic() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = temporal_logic(&read_params(i), i[1059]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.properties_checked;
    b[121] = r.violations;
    b[122] = r.verdict;
    b[123] = r.counterexample_day;
}
#[no_mangle]
pub extern "C" fn dam_conformal() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = conformal_prediction(&read_params(i), i[1060]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.interval_width_m3s;
    b[121] = r.coverage_percent;
    b[122] = r.calibration_size;
}
#[no_mangle]
pub extern "C" fn dam_dro() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = dro(&read_params(i), i[1061]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.worst_case_revenue;
    b[121] = r.nominal_revenue;
    b[122] = r.robustness_premium_percent;
}
#[no_mangle]
pub extern "C" fn dam_adversarial() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = adversarial_forecast(&read_params(i), i[1062]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.attack_success_percent;
    b[121] = r.defence_robustness;
    b[122] = r.revenue_at_risk;
}
#[no_mangle]
pub extern "C" fn dam_muon() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = muon_tomography(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.resolution_m;
    b[121] = r.exposure_days;
    b[122] = r.void_detection_percent;
    b[123] = r.density_contrast;
}
#[no_mangle]
pub extern "C" fn dam_das() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = das_sensing(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.channels;
    b[121] = r.strain_sensitivity;
    b[122] = r.leak_localisation_m;
    b[123] = r.coverage_km;
}

// ---- All-of-it labs ----
// Inputs 1063..1072 (see web/app.js)
use crate::{active_learning_sensors, bullwhip, citizens_assembly,
    echo_state, exergy, federated_learning, gravity_model,
    hedonic_pricing, leontief_io, maintenance_queue, material_flow,
    pod_rom, pqc_migration, quantum_gravimetry, rainflow_fatigue,
    smart_contract_escrow, tech_diffusion, wright_learning,
    zk_compliance};

#[no_mangle]
pub extern "C" fn dam_rainflow() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = rainflow_fatigue(&read_params(i), i[1063]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.cycles_counted;
    b[121] = r.miner_damage;
    b[122] = r.remaining_life_years;
    b[123] = r.largest_range_mpa;
}
#[no_mangle]
pub extern "C" fn dam_exergy() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = exergy(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.exergy_efficiency_percent;
    b[121] = r.destroyed_mw;
    b[122] = r.entropy_production;
}
#[no_mangle]
pub extern "C" fn dam_leontief() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = leontief_io(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.output_multiplier;
    b[121] = r.jobs_created;
    b[122] = r.regional_gdp_impact;
}
#[no_mangle]
pub extern "C" fn dam_hedonic() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = hedonic_pricing(&read_params(i), i[1064]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.amenity_premium_percent;
    b[121] = r.flood_discount_percent;
    b[122] = r.net_property_change_percent;
}
#[no_mangle]
pub extern "C" fn dam_wright() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = wright_learning(&read_params(i), i[1065]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.cost_decline_percent;
    b[121] = r.doublings;
    b[122] = r.learning_rate_percent;
}
#[no_mangle]
pub extern "C" fn dam_bullwhip() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bullwhip(&read_params(i), i[1066]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.amplification;
    b[121] = r.inventory_swing_percent;
    b[122] = r.lead_time_weeks;
}
#[no_mangle]
pub extern "C" fn dam_queue() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = maintenance_queue(&read_params(i), i[1067]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.utilisation;
    b[121] = r.wait_days;
    b[122] = r.optimal_crews;
    b[123] = r.backlog_jobs;
}
#[no_mangle]
pub extern "C" fn dam_diffusion() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = tech_diffusion(&read_params(i), i[1068]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.adoption_percent;
    b[121] = r.peak_year;
    b[122] = r.saturation_percent;
    b[140..164].copy_from_slice(&r.series);
}
#[no_mangle]
pub extern "C" fn dam_material_flow() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = material_flow(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.concrete_kt;
    b[121] = r.steel_kt;
    b[122] = r.recycled_percent;
    b[123] = r.waste_kt_year;
}
#[no_mangle]
pub extern "C" fn dam_gravity_model() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gravity_model(&read_params(i), i[1069]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.migration_flow;
    b[121] = r.trade_flow;
    b[122] = r.distance_decay;
}
#[no_mangle]
pub extern "C" fn dam_citizens() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = citizens_assembly(&read_params(i), i[1070]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.participants;
    b[121] = r.representativeness;
    b[122] = r.recommendation_support_percent;
}
#[no_mangle]
pub extern "C" fn dam_federated() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = federated_learning(&read_params(i), i[1071]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.operators;
    b[121] = r.model_accuracy_percent;
    b[122] = r.privacy_epsilon;
    b[123] = r.comms_rounds;
}
#[no_mangle]
pub extern "C" fn dam_zk() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = zk_compliance(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.proof_kb;
    b[121] = r.verify_ms;
    b[122] = r.statements_proved;
}
#[no_mangle]
pub extern "C" fn dam_smart_contract() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = smart_contract_escrow(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.escrow_value;
    b[121] = r.release_conditions;
    b[122] = r.oracle_risk_percent;
}
#[no_mangle]
pub extern "C" fn dam_pqc() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = pqc_migration(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.systems_to_migrate;
    b[121] = r.migration_years;
    b[122] = r.harvest_risk_percent;
}
#[no_mangle]
pub extern "C" fn dam_active_learning() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = active_learning_sensors(&read_params(i), i[1072]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.sensors_optimal;
    b[121] = r.uncertainty_reduction_percent;
    b[122] = r.cost_saving_percent;
}
#[no_mangle]
pub extern "C" fn dam_pod() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = pod_rom(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.modes;
    b[121] = r.energy_captured_percent;
    b[122] = r.speedup_factor;
    b[123] = r.error_percent;
}
#[no_mangle]
pub extern "C" fn dam_echo_state() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = echo_state(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.reservoir_neurons;
    b[121] = r.forecast_rmse;
    b[122] = r.horizon_days;
}
#[no_mangle]
pub extern "C" fn dam_quantum_grav() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = quantum_gravimetry(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.sensitivity_ugal;
    b[121] = r.groundwater_change_cm;
    b[122] = r.survey_days;
}

// ---- Beyond-all-of-it labs ----
// Inputs 1073..1095 (see web/app.js)
use crate::{bandit_monitoring, bilevel, black_start, blended_finance,
    caes_liquid_air, cavitation_erosion, cellular_automata,
    chance_constrained, cfrd_face_slab, contract_for_difference,
    decision_rules, draft_tube_surge, dual_porosity, eye_gaze_access,
    lifeline_tariff, londe_wedge, mann_kendall, misconception_diagnostics,
    negative_prices, opc_ua_iec61850, optimal_stopping, ordc_scarcity,
    peridynamics, plunging_inflow, power_quality, printed_concrete,
    rcc_lift_joint, richards_unsaturated, satellite_tasking,
    sbom_firmware, selective_withdrawal, thrust_bearing,
    virtual_power_plant, water_law};

#[no_mangle]
pub extern "C" fn dam_richards() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = richards_unsaturated(&read_params(i), i[1073]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.wetting_front_m;
    b[121] = r.infiltration_mm_day;
    b[122] = r.suction_kpa;
}
#[no_mangle]
pub extern "C" fn dam_dual_porosity() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = dual_porosity(&read_params(i), i[1074]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fracture_flow_percent;
    b[121] = r.matrix_exchange_days;
    b[122] = r.effective_permeability;
}
#[no_mangle]
pub extern "C" fn dam_selective_withdrawal() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = selective_withdrawal(&read_params(i), i[1075]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.withdrawal_layer_m;
    b[121] = r.release_temp_c;
    b[122] = r.release_do_mg_l;
    b[123] = r.thermocline_tilt_m;
}
#[no_mangle]
pub extern "C" fn dam_plunging() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = plunging_inflow(&read_params(i), i[1076]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.plunge_point_km;
    b[121] = r.underflow_velocity;
    b[122] = r.sediment_delivery_percent;
}
#[no_mangle]
pub extern "C" fn dam_londe() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = londe_wedge(&read_params(i), i[1077]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.wedge_fs;
    b[121] = r.wedge_volume_mm3;
    b[122] = r.required_anchor_mn;
}
#[no_mangle]
pub extern "C" fn dam_rcc_joint() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = rcc_lift_joint(&read_params(i), i[1078]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.lift_joint_shear_mpa;
    b[121] = r.bond_quality_percent;
    b[122] = r.sliding_fs_joint;
}
#[no_mangle]
pub extern "C" fn dam_cfrd() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cfrd_face_slab(&read_params(i), i[1079]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.face_slab_stress_mpa;
    b[121] = r.joint_opening_mm;
    b[122] = r.leakage_l_s;
}
#[no_mangle]
pub extern "C" fn dam_draft_tube() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = draft_tube_surge(&read_params(i), i[1080]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.surge_amplitude_m;
    b[121] = r.pulsation_hz;
    b[122] = r.part_load_limit_percent;
}
#[no_mangle]
pub extern "C" fn dam_cavitation_erosion() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cavitation_erosion(&read_params(i), i[1081]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.erosion_mm_year;
    b[121] = r.incubation_hours;
    b[122] = r.repair_interval_years;
}
#[no_mangle]
pub extern "C" fn dam_thrust_bearing() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = thrust_bearing(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.pad_temp_c;
    b[121] = r.oil_film_um;
    b[122] = r.load_tonnes;
}
#[no_mangle]
pub extern "C" fn dam_black_start() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = black_start(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.start_time_min;
    b[121] = r.cranking_mw;
    b[122] = r.island_load_mw;
    b[123] = r.success_percent;
}
#[no_mangle]
pub extern "C" fn dam_power_quality() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = power_quality(&read_params(i), i[1082]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.thd_percent;
    b[121] = r.flicker_pst;
    b[122] = r.voltage_unbalance_percent;
}
#[no_mangle]
pub extern "C" fn dam_ordc() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ordc_scarcity(&read_params(i), i[1083]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.scarcity_adder;
    b[121] = r.reserve_margin_percent;
    b[122] = r.lolp_percent;
}
#[no_mangle]
pub extern "C" fn dam_cfd() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = contract_for_difference(&read_params(i), i[1084]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.strike_price;
    b[121] = r.topup_per_mwh;
    b[122] = r.annual_settlement;
}
#[no_mangle]
pub extern "C" fn dam_negative_prices() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = negative_prices(&read_params(i), i[1085]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.negative_hours_year;
    b[121] = r.curtailment_gwh;
    b[122] = r.storage_value_gain_percent;
}
#[no_mangle]
pub extern "C" fn dam_vpp() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = virtual_power_plant(&read_params(i), i[1086]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.aggregated_mw;
    b[121] = r.flexibility_mwh;
    b[122] = r.revenue_year;
}
#[no_mangle]
pub extern "C" fn dam_lifeline() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = lifeline_tariff(&read_params(i), i[1087]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.lifeline_block_kwh;
    b[121] = r.affordability_percent;
    b[122] = r.subsidy_cost_year;
}
#[no_mangle]
pub extern "C" fn dam_water_law() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = water_law(&read_params(i), i[1088]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.allocation_efficiency_percent;
    b[121] = r.conflict_cases_year;
    b[122] = r.drought_curtailment_percent;
}
#[no_mangle]
pub extern "C" fn dam_blended_finance() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = blended_finance(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.concessional_share_percent;
    b[121] = r.wacc_reduction_percent;
    b[122] = r.guarantee_coverage_percent;
}
#[no_mangle]
pub extern "C" fn dam_decision_rules() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = decision_rules(&read_params(i), i[1089]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.precautionary_choice;
    b[121] = r.maximin_choice;
    b[122] = r.expected_value_choice;
    b[123] = r.disagreement;
}
#[no_mangle]
pub extern "C" fn dam_bandit() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bandit_monitoring(&read_params(i), i[1090]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.regret;
    b[121] = r.best_arm_found_percent;
    b[122] = r.pulls;
}
#[no_mangle]
pub extern "C" fn dam_optimal_stopping() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = optimal_stopping(&read_params(i), i[1091]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.threshold_health;
    b[121] = r.expected_saving;
    b[122] = r.stop_year;
}
#[no_mangle]
pub extern "C" fn dam_bilevel() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bilevel(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.regulator_objective;
    b[121] = r.operator_profit;
    b[122] = r.equilibrium_tariff;
}
#[no_mangle]
pub extern "C" fn dam_chance_constrained() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = chance_constrained(&read_params(i), i[1092]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.reliability_percent;
    b[121] = r.energy_cost_percent;
    b[122] = r.safety_margin_m;
}
#[no_mangle]
pub extern "C" fn dam_mann_kendall() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = mann_kendall(&read_params(i), i[1093]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.tau;
    b[121] = r.p_value;
    b[122] = r.sen_slope_percent_year;
    b[123] = r.change_point_year;
}
#[no_mangle]
pub extern "C" fn dam_peridynamics() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = peridynamics(&read_params(i), i[1094]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.crack_length_m;
    b[121] = r.horizon_m;
    b[122] = r.damage_index;
}
#[no_mangle]
pub extern "C" fn dam_cellular_automata() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cellular_automata(&read_params(i), i[1095]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.vegetation_cover_percent;
    b[121] = r.patch_count;
    b[140..572].copy_from_slice(&r.grid);
}
#[no_mangle]
pub extern "C" fn dam_opc_ua() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = opc_ua_iec61850(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.nodes;
    b[121] = r.subscriptions;
    b[122] = r.latency_ms;
    b[123] = r.goose_messages_s;
}
#[no_mangle]
pub extern "C" fn dam_sbom() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = sbom_firmware(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.components;
    b[121] = r.known_vulns;
    b[122] = r.signed_percent;
}
#[no_mangle]
pub extern "C" fn dam_satellite_tasking() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = satellite_tasking(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.revisit_days;
    b[121] = r.resolution_m;
    b[122] = r.cost_per_scene;
    b[123] = r.cloud_free_percent;
}
#[no_mangle]
pub extern "C" fn dam_caes() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = caes_liquid_air(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.capacity_mwh;
    b[121] = r.round_trip_percent;
    b[122] = r.cavern_volume_mm3;
}
#[no_mangle]
pub extern "C" fn dam_printed_concrete() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = printed_concrete(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.print_rate_m3_day;
    b[121] = r.layer_bond_percent;
    b[122] = r.cost_premium_percent;
}
#[no_mangle]
pub extern "C" fn dam_misconception() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = misconception_diagnostics(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.misconceptions_found;
    b[121] = r.mastery_percent;
    b[122] = r.remediation_minutes;
}
#[no_mangle]
pub extern "C" fn dam_eye_gaze() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = eye_gaze_access(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.dwell_ms;
    b[121] = r.error_rate_percent;
    b[122] = r.tasks_per_minute;
}

// ---- Post-beyond labs ----
// Inputs 1096..1112 (see web/app.js)
use crate::{asv_bathymetry, bank_erosion, bayesian_optimisation,
    cosmic_neutron, cross_entropy, cyclic_liquefaction, eddy_covariance,
    ej_mapping, energy_reserve_coopt, gain_scheduling, glacier_flow,
    governor_deadband, gravel_augmentation, hvdc_link, large_wood,
    lc3_biochar, natech_dragon_king, non_use_values, ostrom_principles,
    paris_crack, polynomial_chaos, quasi_monte_carlo, removal_recovery,
    saint_venant, smith_predictor, snow_drought, solastalgia, statcom,
    synchronising, trap_and_haul, vibration_zone, water_value_curve};

#[no_mangle]
pub extern "C" fn dam_saint_venant() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = saint_venant(&read_params(i), i[1096]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.wave_speed;
    b[121] = r.peak_attenuation_percent;
    b[122] = r.travel_time_hours;
    b[140..164].copy_from_slice(&r.profile);
}
#[no_mangle]
pub extern "C" fn dam_glacier_flow() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = glacier_flow(&read_params(i), i[1097]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.surface_velocity_m_year;
    b[121] = r.melt_contribution_percent;
    b[122] = r.retreat_m_year;
}
#[no_mangle]
pub extern "C" fn dam_snow_drought() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = snow_drought(&read_params(i), i[1098]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.snowpack_deficit_percent;
    b[121] = r.runoff_timing_shift_days;
    b[122] = r.blocking_days;
}
#[no_mangle]
pub extern "C" fn dam_cyclic_liq() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cyclic_liquefaction(&read_params(i), i[1099]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.pore_pressure_ratio;
    b[121] = r.cycles_to_liquefaction;
    b[122] = r.settlement_m;
}
#[no_mangle]
pub extern "C" fn dam_bank_erosion() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bank_erosion(&read_params(i), i[1100]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.retreat_m_year;
    b[121] = r.wave_height_m;
    b[122] = r.land_loss_ha_decade;
}
#[no_mangle]
pub extern "C" fn dam_paris_crack() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = paris_crack(&read_params(i), i[1101]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.growth_mm_year;
    b[121] = r.critical_length_mm;
    b[122] = r.inspection_interval_years;
}
#[no_mangle]
pub extern "C" fn dam_vibration_zone() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = vibration_zone(&read_params(i), i[1102]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.velocity_mm_s;
    b[121] = r.zone_code;
    b[122] = r.dominant_frequency_hz;
}
#[no_mangle]
pub extern "C" fn dam_governor_deadband() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = governor_deadband(&read_params(i), i[1103]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.deadband_percent;
    b[121] = r.hunting_amplitude_hz;
    b[122] = r.limit_cycle_period_s;
}
#[no_mangle]
pub extern "C" fn dam_statcom() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = statcom(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.reactive_range_mvar;
    b[121] = r.voltage_support_percent;
    b[122] = r.response_ms;
}
#[no_mangle]
pub extern "C" fn dam_hvdc() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = hvdc_link(&read_params(i), i[1104]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.capacity_mw;
    b[121] = r.losses_percent;
    b[122] = r.distance_km;
    b[123] = r.converter_cost;
}
#[no_mangle]
pub extern "C" fn dam_synchronising() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = synchronising(&read_params(i), i[1105]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.voltage_diff_percent;
    b[121] = r.phase_diff_deg;
    b[122] = r.slip_hz;
    b[123] = r.safe;
}
#[no_mangle]
pub extern "C" fn dam_water_value() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = water_value_curve(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.marginal_value;
    b[121] = r.spill_threshold_frac;
    b[140..164].copy_from_slice(&r.curve);
}
#[no_mangle]
pub extern "C" fn dam_energy_reserve() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = energy_reserve_coopt(&read_params(i), i[1106]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.energy_mw;
    b[121] = r.reserve_mw;
    b[122] = r.uplift_percent;
}
#[no_mangle]
pub extern "C" fn dam_gravel() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gravel_augmentation(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.gravel_tonnes_year;
    b[121] = r.spawning_area_gain_percent;
    b[122] = r.cost_year;
}
#[no_mangle]
pub extern "C" fn dam_large_wood() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = large_wood(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.pieces_year;
    b[121] = r.habitat_complexity_index;
    b[122] = r.jam_risk_percent;
}
#[no_mangle]
pub extern "C" fn dam_trap_haul() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = trap_and_haul(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.fish_moved_year;
    b[121] = r.survival_percent;
    b[122] = r.cost_per_fish;
}
#[no_mangle]
pub extern "C" fn dam_removal_recovery() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = removal_recovery(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.recovery_years;
    b[121] = r.species_return_percent;
    b[140..164].copy_from_slice(&r.series);
}
#[no_mangle]
pub extern "C" fn dam_solastalgia() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = solastalgia(&read_params(i), i[1107]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.distress_index;
    b[121] = r.place_attachment;
    b[122] = r.mitigation_effect_percent;
}
#[no_mangle]
pub extern "C" fn dam_ej_mapping() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ej_mapping(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.burden_disparity_ratio;
    b[121] = r.affected_population;
    b[122] = r.benefit_share_percent;
}
#[no_mangle]
pub extern "C" fn dam_non_use() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = non_use_values(&read_params(i), i[1108]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.existence_value_year;
    b[121] = r.bequest_value_year;
    b[122] = r.option_value_year;
}
#[no_mangle]
pub extern "C" fn dam_ostrom() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = ostrom_principles(&read_params(i), i[1109]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.principles_met;
    b[121] = r.governance_score;
    b[122] = r.failure_risk_percent;
}
#[no_mangle]
pub extern "C" fn dam_poly_chaos() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = polynomial_chaos(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.mean;
    b[121] = r.std_dev;
    b[122] = r.terms;
    b[123] = r.sobol_from_coefficients;
}
#[no_mangle]
pub extern "C" fn dam_qmc() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = quasi_monte_carlo(&read_params(i), i[1110]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.error_qmc_percent;
    b[121] = r.error_mc_percent;
    b[122] = r.samples;
}
#[no_mangle]
pub extern "C" fn dam_bayes_opt() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = bayesian_optimisation(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.best_value;
    b[121] = r.evaluations;
    b[122] = r.improvement_percent;
}
#[no_mangle]
pub extern "C" fn dam_cross_entropy() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cross_entropy(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.rare_event_probability;
    b[121] = r.iterations;
    b[122] = r.variance_reduction_factor;
}
#[no_mangle]
pub extern "C" fn dam_smith_predictor() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = smith_predictor(&read_params(i), i[1111]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.delay_compensated_s;
    b[121] = r.overshoot_reduction_percent;
    b[122] = r.robustness_margin;
}
#[no_mangle]
pub extern "C" fn dam_gain_scheduling() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = gain_scheduling(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.schedules;
    b[121] = r.settling_improvement_percent;
    b[122] = r.gain_range_ratio;
}
#[no_mangle]
pub extern "C" fn dam_natech() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = natech_dragon_king(&read_params(i), i[1112]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.triggered_failures;
    b[121] = r.escalation_probability;
    b[122] = r.dragon_king_index;
}
#[no_mangle]
pub extern "C" fn dam_cosmic_neutron() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = cosmic_neutron(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.soil_moisture_percent;
    b[121] = r.footprint_m;
    b[122] = r.uncertainty_percent;
}
#[no_mangle]
pub extern "C" fn dam_eddy_covariance() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = eddy_covariance(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.evaporation_mm_day;
    b[121] = r.latent_heat_w_m2;
    b[122] = r.energy_closure_percent;
}
#[no_mangle]
pub extern "C" fn dam_asv() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = asv_bathymetry(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.survey_km_day;
    b[121] = r.depth_accuracy_cm;
    b[122] = r.endurance_hours;
}
#[no_mangle]
pub extern "C" fn dam_lc3() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = lc3_biochar(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.co2_reduction_percent;
    b[121] = r.strength_ratio;
    b[122] = r.cost_change_percent;
}

// ---- Integration labs ----
// Inputs 1113..1123 (see web/app.js)
use crate::{basin_grid_market, causal_learning, closed_loop_abm,
    coupled_mega, event_propagation, impulse_response,
    jacobian_stability, loop_activation, mc_chain, mediation_analysis,
    mini_iam, mpc_eco, phase_portrait, rl_coupled, tipping_cascade};

#[no_mangle]
pub extern "C" fn dam_coupled_mega() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = coupled_mega(&read_params(i), i[1113], i[1114]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.max_deviation;
    b[121] = r.recovery_months;
    b[140..164].copy_from_slice(&r.series_damage);
    b[170..194].copy_from_slice(&r.series_ecology);
    b[200..224].copy_from_slice(&r.series_revenue);
    b[230..242].copy_from_slice(&r.final_state);
}
#[no_mangle]
pub extern "C" fn dam_jacobian() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = jacobian_stability(&read_params(i), i[1115]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.dominant_eigenvalue;
    b[121] = r.spectral_radius;
    b[122] = r.stable;
    b[123] = r.slowest_mode_months;
}
#[no_mangle]
pub extern "C" fn dam_impulse() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = impulse_response(&read_params(i), i[1113]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.most_affected;
    b[121] = r.total_spillover;
    b[140..152].copy_from_slice(&r.peak_responses);
}
#[no_mangle]
pub extern "C" fn dam_propagation() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = event_propagation(&read_params(i), i[1116]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.affected_domains;
    b[121] = r.cascade_depth;
    b[122] = r.final_pressure;
    b[140..164].copy_from_slice(&r.series_pressure);
}
#[no_mangle]
pub extern "C" fn dam_loop_activation() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = loop_activation(&read_params(i), i[1117]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.active_loops;
    b[121] = r.dominant_loop_gain;
    b[122] = r.reinforcing_share;
}
#[no_mangle]
pub extern "C" fn dam_causal_learning() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = causal_learning(&read_params(i), i[1118]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.edges_found;
    b[121] = r.true_positive_rate;
    b[122] = r.strongest_edge;
}
#[no_mangle]
pub extern "C" fn dam_mediation() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = mediation_analysis(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.direct_effect;
    b[121] = r.indirect_effect;
    b[122] = r.mediated_share_percent;
}
#[no_mangle]
pub extern "C" fn dam_mc_chain() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = mc_chain(&read_params(i), i[1119]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.mean_outcome;
    b[121] = r.p10;
    b[122] = r.p90;
    b[123] = r.amplification_factor;
}
#[no_mangle]
pub extern "C" fn dam_basin_grid_market() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = basin_grid_market(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.joint_revenue;
    b[121] = r.stability_margin_percent;
    b[122] = r.coordination_gain_percent;
}
#[no_mangle]
pub extern "C" fn dam_mini_iam() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = mini_iam(&read_params(i), i[1120]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.optimal_carbon_price;
    b[121] = r.warming_2100_c;
    b[122] = r.dam_contribution_percent;
    b[140..164].copy_from_slice(&r.series_temp);
}
#[no_mangle]
pub extern "C" fn dam_closed_loop_abm() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = closed_loop_abm(&read_params(i), i[1121]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.equilibrium_level;
    b[121] = r.extraction_final;
    b[122] = r.oscillation_amplitude;
    b[140..164].copy_from_slice(&r.series_level);
}
#[no_mangle]
pub extern "C" fn dam_rl_coupled() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = rl_coupled(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.reward_coupled;
    b[121] = r.reward_storage_only;
    b[122] = r.ecology_final;
}
#[no_mangle]
pub extern "C" fn dam_mpc_eco() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = mpc_eco(&read_params(i), i[1122]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.revenue;
    b[121] = r.eco_violations;
    b[122] = r.safety_margin;
}
#[no_mangle]
pub extern "C" fn dam_tipping_cascade() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = tipping_cascade(&read_params(i), i[1123]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.tipping_points_triggered;
    b[121] = r.cascade_probability;
    b[122] = r.network_density;
}
#[no_mangle]
pub extern "C" fn dam_phase_portrait() {
    let i = unsafe { &*(&raw const INPUT) };
    let r = phase_portrait(&read_params(i));
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.nullcline_slope;
    b[121] = r.equilibrium_type_code;
    b[140..188].copy_from_slice(&r.trajectory);
}

// ---- Single integrated solver ----
// Inputs: standard 0..57, coupled state 1124..1135, toggles 1136..1140,
// unified-run years 1141, shock 1142.
use crate::{unified_run, unified_step_v2, Submodels, UnifiedState,
    UnifiedToggles};

#[no_mangle]
pub extern "C" fn dam_unified_step() {
    let i = unsafe { &*(&raw const INPUT) };
    let mut p = read_params(i);
    p.tiers = Tiers {
        hydrology: tier(i[36]), structure: tier(i[37]),
        hydrodynamics: tier(i[38]), turbine: tier(i[39]),
        electrical: tier(i[40]), management: tier(i[41]),
        maintenance: tier(i[42]), economics: tier(i[43]),
    };
    let mut coupled = [0.0; 12];
    coupled.copy_from_slice(&i[1124..1136]);
    if coupled.iter().all(|v| *v == 0.0) {
        coupled = [0.72, 0.55, 0.08, 0.30, 0.68, 0.50, 0.62, 0.58,
                   0.94, 0.52, 0.64, 0.30];
    }
    let mut u = UnifiedState {
        sim: State {
            volume_mm3: i[44], time_days: i[45], turbine_health: i[46],
            dam_health: i[47], cum_energy_mwh: i[48], cum_revenue: i[49],
            cum_cost: i[50], soil_moisture: i[51], snowpack_mm: i[52],
            sediment_mm3: i[53], freq_dev_hz: i[54], penstock_flow: i[55],
            concrete_temp_c: i[56], operating_hours: i[57],
        },
        coupled,
    };
    let toggles = UnifiedToggles {
        damage_feedback: i[1136] > 0.5,
        ecology_feedback: i[1137] > 0.5,
        market_feedback: i[1138] > 0.5,
        sediment_feedback: i[1139] > 0.5,
        pressure_feedback: i[1140] > 0.5,
    };
    let mut sub_state = Submodels::default().state;
    // batch1 1143..1155, batches2-6 1156..1216, batch7 1223..1233
    // mask low (bits 0-52) at 1155, mask high (bits 53-81) at 1216
    let b1 = &i[1143..1155];
    if b1.iter().any(|v| *v != 0.0) { sub_state[..12].copy_from_slice(b1); }
    let rest = &i[1156..1216];
    if rest.iter().any(|v| *v != 0.0) {
        sub_state[12..72].copy_from_slice(rest);
    }
    let b7 = &i[1223..1233];
    if b7.iter().any(|v| *v != 0.0) {
        sub_state[72..82].copy_from_slice(b7);
    }
    let mut sub = Submodels {
        state: sub_state,
        enabled_mask: if i[1155] > 0.0 || i[1216] > 0.0 {
            (i[1155] as u128) + ((i[1216] as u128) << 53)
        } else { u128::MAX },
    };
    let o = unified_step_v2(&p, &mut u, &mut sub, i[0], toggles);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    write_outputs(b, &o.main);
    b[100] = u.sim.volume_mm3; b[101] = u.sim.time_days;
    b[102] = u.sim.turbine_health; b[103] = u.sim.dam_health;
    b[104] = u.sim.cum_energy_mwh; b[105] = u.sim.cum_revenue;
    b[106] = u.sim.cum_cost; b[107] = u.sim.soil_moisture;
    b[108] = u.sim.snowpack_mm; b[109] = u.sim.sediment_mm3;
    b[110] = u.sim.freq_dev_hz; b[111] = u.sim.penstock_flow;
    b[112] = u.sim.concrete_temp_c; b[113] = u.sim.operating_hours;
    b[120] = o.price_multiplier;
    b[121] = o.eco_constraint;
    b[122] = o.coupling_residual;
    b[123] = o.subcycles;
    b[140..152].copy_from_slice(&o.coupled);
    b[160..242].copy_from_slice(&sub.state);
}

#[no_mangle]
pub extern "C" fn dam_unified_run() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let r = unified_run(&p, i[1141], i[1142]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.final_level_frac;
    b[121] = r.final_damage;
    b[122] = r.final_ecology;
    b[123] = r.final_pressure;
    b[124] = r.total_energy_gwh;
    b[125] = r.total_revenue;
    b[140..164].copy_from_slice(&r.series_level);
    b[170..194].copy_from_slice(&r.series_damage);
    b[200..224].copy_from_slice(&r.series_ecology);
}


// ---- Beyond-unified ----
// Inputs: coupling 1217, shock 1218, years 1219.
use crate::beyond_unified;

#[no_mangle]
pub extern "C" fn dam_beyond_unified() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let r = beyond_unified(&p, i[1217], i[1218], i[1219]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    let v = [
        r.adaptive_error, r.implicit_iters, r.implicit_residual,
        r.coupling_dial_effect, r.rosenbrock_error,
        r.event_time_months, r.ensemble_spread, r.ensemble_mean_cost,
        r.adjoint_damage, r.adjoint_ecology, r.branch_divergence,
        r.multidam_sync, r.grid_freq_dev, r.coast_salinity,
        r.early_warning, r.hysteresis_area, r.cascade_threshold,
        r.kuramoto_order, r.lyapunov, r.delta_pattern, r.do_sag_min,
        r.fish_age_structure, r.sediment_fine_frac,
        r.spatial_temp_gradient, r.unit_fatigue_spread,
        r.monolith_stress_spread, r.trust_after_decision,
        r.negotiation_surplus, r.policy_regret,
        r.institutional_memory, r.attribution_top_share,
        r.anomaly_score, r.freeze_thaw_delta, r.flux_total,
    ];
    b[120..120 + v.len()].copy_from_slice(&v);
    b[240..264].copy_from_slice(&r.series_cost);
    b[270..294].copy_from_slice(&r.series_trust);
}


// ---- Post-beyond-unified ----
// Inputs: noise 1220, years 1221, shock 1222.
use crate::post_beyond_unified;

#[no_mangle]
pub extern "C" fn dam_post_beyond() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let r = post_beyond_unified(&p, i[1220], i[1221], i[1222]);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    let v = [
        r.sde_spread, r.enkf_rmse_before, r.enkf_rmse_after,
        r.rare_event_prob, r.noise_tipping_rate,
        r.spatial_flux_error, r.coast_response, r.surrogate_r2,
        r.rl_operator_gain, r.active_learning_pick,
        r.twin_divergence, r.sensor_gain, r.invariant_violations,
        r.convergence_certificate, r.hidden_loops,
        r.dsl_submodel_final, r.deep_time_regimes,
        r.governance_stability, r.pathway_robustness,
    ];
    b[120..120 + v.len()].copy_from_slice(&v);
    b[240..264].copy_from_slice(&r.series_ensemble);
    b[270..294].copy_from_slice(&r.series_twin);
}


// ---- Real-world validation ----
use crate::{implied_unit_efficiency, real_world_validation};

#[no_mangle]
pub extern "C" fn dam_validation() {
    let cases = real_world_validation();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    for (k, c) in cases.iter().enumerate() {
        let base = 120 + k * 8;
        b[base] = c.mean_flow_m3s;
        b[base + 1] = c.head_m;
        b[base + 2] = c.capacity_mw;
        b[base + 3] = c.real_annual_twh;
        b[base + 4] = c.model_annual_twh;
        b[base + 5] = c.error_frac;
        b[base + 6] = c.model_capacity_factor;
        b[base + 7] = c.real_capacity_factor;
    }
    // Unit-level checks: Itaipu 700 MW, 645 m3/s, 118.4 m;
    // Three Gorges 700 MW, ~940 m3/s, 80.6 m rated head.
    b[160] = implied_unit_efficiency(700.0, 645.0, 118.4);
    b[161] = implied_unit_efficiency(700.0, 940.0, 80.6);
    let mape = cases.iter().map(|c| c.error_frac.abs()).sum::<f64>()
        / cases.len() as f64;
    b[162] = mape;
}


// ---- Mechanism validation ----
use crate::mechanism_validation;

#[no_mangle]
pub extern "C" fn dam_validation2() {
    let r = mechanism_validation();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120..124].copy_from_slice(&r.spillway_implied_heads);
    b[124..128].copy_from_slice(&r.mean_depth_ratios);
    b[128] = r.model_mean_depth_ratio;
    b[129..131].copy_from_slice(&r.concrete_model_mm3);
    b[131..133].copy_from_slice(&r.concrete_real_mm3);
    b[133..135].copy_from_slice(&r.concrete_overestimate);
    b[135] = r.evap_model_desert_m_yr;
    b[136] = r.evap_real_mead_m_yr;
    b[137..140].copy_from_slice(&r.sediment_loss_pct_yr);
}


// ---- Post-validation ----
use crate::post_validation;

#[no_mangle]
pub extern "C" fn dam_post_validation() {
    let r = post_validation();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120..123].copy_from_slice(&r.extra_model_twh);
    b[123..126].copy_from_slice(&r.extra_real_twh);
    b[126..129].copy_from_slice(&r.extra_error);
    b[129..131].copy_from_slice(&r.hoover_extremes);
    b[131..135].copy_from_slice(&r.base_height_ratios);
    b[135] = r.model_capex_per_kw;
    b[136..140].copy_from_slice(&r.fitted_eta);
    b[140] = r.mape_all;
    b[141] = r.uncertainty_band;
    b[142] = r.eta_sensitivity;
    b[143] = r.regression_ok;
}


// ---- Beyond post-validation ----
use crate::beyond_post_validation;

#[no_mangle]
pub extern "C" fn dam_beyond_post_validation() {
    let r = beyond_post_validation();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.twin_rmse_frac;
    b[121..124].copy_from_slice(&r.mead_replay);
    b[124..127].copy_from_slice(&r.failure_wave_m);
    b[127] = r.drought_return_yr;
    b[128] = r.price_shape_corr;
    b[129] = r.robust_gain_frac;
    b[130..133].copy_from_slice(&r.bma_weights);
    b[133] = r.residual_corrected_mape;
    b[134] = r.portfolio_twh;
    b[135] = r.treaty_shortage_frac;
}


// ---- Seasonal validation ----
use crate::seasonal_validation;

#[no_mangle]
pub extern "C" fn dam_seasonal_validation() {
    let r = seasonal_validation();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.nile_flood_share;
    b[121] = r.columbia_freshet_share;
    b[122] = r.model_seasonal_share;
    b[123] = r.peak_month_offset;
}


// ---- Detailed simulation ----
use crate::detailed_simulation;

#[no_mangle]
pub extern "C" fn dam_detailed_simulation() {
    let r = detailed_simulation(120.0, 110.0);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120..126].copy_from_slice(&r.layer_temps);
    b[126] = r.thermocline_m;
    b[127..136].copy_from_slice(&r.hill_eta);
    b[136] = r.hill_peak_eta;
    b[137] = r.surge_max_m;
    b[138] = r.crack_len_m;
    b[139] = r.joint_open_mm;
    b[140] = r.delta_advance_m_yr;
    b[141] = r.flushing_efficiency;
    b[142..147].copy_from_slice(&r.band_runoff);
    b[147] = r.thmc_pore_mpa;
    b[148] = r.frt_min_voltage;
    b[149] = r.do_min_mg_l;
    b[150] = r.fish_survival;
    b[151] = r.lift_peak_temp_c;
    b[152] = r.crack_risk;
}


// ---- Beyond detailed ----
use crate::beyond_detailed;

#[no_mangle]
pub extern "C" fn dam_beyond_detailed() {
    let r = beyond_detailed();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.promoted_count;
    b[121] = r.dispatch_gain_frac;
    b[122] = r.withdrawal_depth_m;
    b[123] = r.alarm_threshold_mm;
    b[124] = r.flushing_window_days;
    b[125] = r.forecast_skill;
    b[126] = r.leaching_rate;
    b[127] = r.frt_pass;
    b[128] = r.eco_shadow_price;
    b[129] = r.lift_rate_m_day;
}


// ---- Rest round ----
use crate::rest_round;

#[no_mangle]
pub extern "C" fn dam_rest_round() {
    let r = rest_round();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.eco_do_real_range[0]; b[121] = r.eco_do_real_range[1];
    b[122] = r.eco_do_model;
    b[123] = r.market_price_cv_real; b[124] = r.market_price_cv_model;
    b[125] = r.stress_real_mpa[0]; b[126] = r.stress_real_mpa[1];
    b[127] = r.stress_model_mpa;
    b[128] = r.cascade_energy_twh;
    b[129] = r.uncertainty_pct;
}


// ---- Credibility & co-simulation frontier ----
// ABI: passport_index 1233 dimensionless input
// ABI: calibration_count 1234 count input
// ABI: calibration_sigma_frac 1235 fraction input
// ABI: calibration_prior_strength 1236 dimensionless input
// ABI: assimilation_quality 1237 fraction input
// ABI: assimilation_age_hours 1238 hours input
// ABI: assimilation_forecast_months 1239 months input
// ABI: sensitivity_objective 1240 code input
// ABI: sensitivity_horizon_months 1241 months input
// ABI: reverse_stress_plausibility_cap 1242 dimensionless input
// ABI: adaptive_budget 1243 compute_units input
// ABI: adaptive_forcing 1244 dimensionless input
// ABI: external_coupling 1245 fraction input
// ABI: portfolio_budget_musd 1246 USD_million input
// ABI: portfolio_crew 1247 crew_units input
// ABI: portfolio_risk_aversion 1248 dimensionless input
// ABI: assurance_fuzz_cases 1249 count input
// ABI: replay_seed 1250 dimensionless input
// ABI: external_inflow_multiplier 1251 ratio input
// ABI: external_price_multiplier 1252 ratio input
// ABI: observation_level_fraction 1253 fraction input
// ABI: observation_inflow_ratio 1254 ratio input
// ABI: observation_price_ratio 1255 ratio input
// ABI: observation_do_mg_l 1256 mg/L input
// ABI: observation_damage 1257 index input
// ABI: observation_reliability 1258 index input
// ABI: observation_mask 1259 bitmask input
// ABI: calibration_series_start 1260 TWh/month input
// ABI: external_inflow_series_start 1380 ratio input
// ABI: external_price_series_start 1404 ratio input
// ABI: dataset_train_months 1428 count input
// ABI: joint_sensor_mask 1429 bitmask input
// ABI: joint_prior_strength 1430 ratio input
// ABI: passport_evidence_index 1431 index input
// ABI: autodiff_objective 1432 code input
// ABI: autodiff_months 1433 count input
// ABI: gradient_months 1434 count input
// ABI: state_space_particles 1435 count input
// ABI: spatial_live_months 1436 count input
// ABI: spatial_live_budget 1437 compute_units input
// ABI: classroom_height_m 1438 m input
// ABI: classroom_rated_flow 1439 m3/s input
// ABI: classroom_target_level 1440 fraction input
// ABI: classroom_env_flow 1441 m3/s input
// ABI: plugin_grade 1442 code input
// ABI: plugin_uncertainty 1443 percent input
// ABI: wall3d_density 1444 code input
// ABI: wall3d_water_frac 1445 fraction input
// ABI: wall3d_seismic_g 1446 g input
// ABI: wall3d_thermal_delta 1447 degC input
// ABI: wall3d_ice_kn_m 1448 kN/m input
// ABI: wall3d_sediment_m 1449 m input
// ABI: wall3d_creep 1450 fraction input
// ABI: wall3d_joint_factor 1451 fraction input
// ABI: wall3d_damage_on 1452 flag input
// ABI: wall3d_seepage_on 1453 flag input
// ABI: wall3d_valley_exp 1454 exponent input
// ABI: wall3d_double_curv 1455 fraction input
// ABI: wall3d_rock_ratio 1456 ratio input
// ABI: wall3d_youngs_gpa 1457 GPa input
// ABI: wall3d_rock_on 1458 flag input
// ABI: wall3d_fault_on 1459 flag input
// ABI: wall3d_fault_dip 1460 deg input
// ABI: wall3d_fault_offset 1461 fraction input
// ABI: wall3d_fault_factor 1462 fraction input
// ABI: wall3d_dyn_on 1463 flag input
// ABI: wall3d_pga_g 1464 g input
// ABI: wall3d_dyn_duration 1465 s input
// ABI: wall3d_damping 1466 fraction input
// ABI: wall_thm_years 1467 years input
// ABI: wall_inverse_crown 1468 mm input
// ABI: wall_inverse_vm 1469 MPa input
// ABI: wall_twin_sensors 1470 count input
// ABI: wall_overtop_depth 1471 m input
// ABI: wall_friction_mu 1472 ratio input
// ABI: spillway_head 1473 m input
// ABI: story_choices 1474 count input
// ABI: sensor_observed_mm 1475 mm input
// ABI: twin_observed_mm 1476 mm input
use crate::v30::{
    v30_release, user_guide, methods_paper, qa_report, perf_profile, validation_summary, architecture, roadmap_archive, release_checklist, packaging_audit,
};
use crate::v29::{
    github_push, glen_fetch, hex20_toggle, gmg_select, contact_coupled, biot_loop, hazard_dash, mpc_live_price, lazy_cards, i18n_table,
};
use crate::next::{
    glen_monthly, hex20_viewer, gmg_pc4, contact_damage, biot_live, hazard_risk, mpc_ops_card, worker_exec, bundle_slim, i18n_full,
};
use crate::frontier::{
    glen_canyon, hex20_assembly, gmg_proto, contact_penalty, biot_unified, hazard_integration, mpc_stochastic, worker_pool, bundle_audit, a11y_i18n,
};
use crate::depth::{
    biot_transient, contact_geom, fragility_tree, gmg_solver,
    hex20_wall_mesh, mpc_price, pages_hardening, saltelli_real,
    threads_bench, validation_v3,
};
use crate::publish::{
    biot_wall, contact_mesh, fragility30, github_ready, gmg_wall,
    hex20_multi, mpc_ops, saltelli, simd_bench, validation_v2,
};
use crate::solver::{
    biot, cal_guard, contact_al, cross_check, fragility,
    gmg_real, hex20_real, joint_opt, release_data, sobol_wall,
};
use crate::twin::{
    cfd_lite, external, gmg, hex20_wall, inundation, plugin_v2,
    report_data, robust_opt, twin_enkf, water_cal,
};
use crate::calibration::{
    a11y, amg, cascade3d, deck_check, expert_review,
    hex20_benchmark, reservoir_field, sensor_update, thermal_cal,
    vibration,
};
use crate::integration::{
    dashboard, graded_mesh, live_wall, pendulum, perf, precond,
    runner, spillway, story, thm_pde,
};
use crate::wall_quality::{
    wall_calculix, wall_cfd, wall_climate, wall_direct_th,
    wall_foundation, wall_friction, wall_hoover_seasonal,
    wall_rehab, wall_richardson, wall_solver,
};
use crate::wall_beyond::{
    wall_benchmark, wall_compound, wall_erosion, wall_export,
    wall_gpu, wall_overtop, wall_plasticity, wall_real_presets,
    wall_shape_opt, wall_unified_feed,
};
use crate::wall_frontier::{
    wall_construction, wall_contact, wall_fracture, wall_fsi,
    wall_inverse, wall_records, wall_thm, wall_twin, wall_uq,
    wall_valley,
};
use crate::wall3d::{wall3d, Wall3dParams};
use crate::transfer::{
    classroom_score, colorado_cascade, decision_layer,
    legacy_differentiation, literature_evidence, live_twin_ops,
    platform_contract, site_transfer, spatial_live_coupling,
    state_space_calibration,
};
use crate::evidence::{
    autodiff_unified, gradient_optimise, joint_calibration,
    passport_evidence_pack, real_dataset_holdout,
};
use crate::credibility::{
    adaptive_cosim, assurance_case, bayesian_calibration,
    data_assimilation, differentiable_solver, dimensional_safety,
    external_cosim, fmi_model_description, passport_entry, passport_json,
    passport_summary, portfolio_twin, reverse_stress,
};

fn read_credibility_context(
    i: &[f64],
) -> (Params, UnifiedState, Submodels) {
    let mut p = read_params(i);
    p.tiers = Tiers {
        hydrology: tier(i[36]), structure: tier(i[37]),
        hydrodynamics: tier(i[38]), turbine: tier(i[39]),
        electrical: tier(i[40]), management: tier(i[41]),
        maintenance: tier(i[42]), economics: tier(i[43]),
    };
    let mut coupled = [0.0; 12];
    coupled.copy_from_slice(&i[1124..1136]);
    if coupled.iter().all(|v| *v == 0.0) {
        coupled = [0.72, 0.55, 0.08, 0.30, 0.68, 0.50, 0.62, 0.58,
                   0.94, 0.52, 0.64, 0.30];
    }
    let state = if i[44..58].iter().all(|v| *v == 0.0) {
        State::default()
    } else {
        State {
            volume_mm3: i[44], time_days: i[45],
            turbine_health: i[46], dam_health: i[47],
            cum_energy_mwh: i[48], cum_revenue: i[49],
            cum_cost: i[50], soil_moisture: i[51],
            snowpack_mm: i[52], sediment_mm3: i[53],
            freq_dev_hz: i[54], penstock_flow: i[55],
            concrete_temp_c: i[56], operating_hours: i[57],
        }
    };
    let mut sub_state = Submodels::default().state;
    if i[1143..1155].iter().any(|v| *v != 0.0) {
        sub_state[..12].copy_from_slice(&i[1143..1155]);
    }
    if i[1156..1216].iter().any(|v| *v != 0.0) {
        sub_state[12..72].copy_from_slice(&i[1156..1216]);
    }
    if i[1223..1233].iter().any(|v| *v != 0.0) {
        sub_state[72..82].copy_from_slice(&i[1223..1233]);
    }
    let sub = Submodels {
        state: sub_state,
        enabled_mask: if i[1155] > 0.0 || i[1216] > 0.0 {
            (i[1155] as u128) + ((i[1216] as u128) << 53)
        } else { u128::MAX },
    };
    (p, UnifiedState { sim: state, coupled }, sub)
}

fn write_bytes(b: &mut [f64; OUT_LEN], start: usize, bytes: &[u8]) {
    for (k, byte) in bytes.iter().take(OUT_LEN - start).enumerate() {
        b[start + k] = *byte as f64;
    }
}

#[no_mangle]
pub extern "C" fn dam_credibility_passport() {
    let i = unsafe { &*(&raw const INPUT) };
    let index = i[1233].clamp(0.0, 157.0) as usize;
    let summary = passport_summary();
    let entry = passport_entry(index);
    let json = passport_json(index);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = summary.total;
    b[121] = summary.real_case;
    b[122] = summary.benchmarked;
    b[123] = summary.plausible;
    b[124] = summary.unvalidated;
    b[125] = summary.mean_uncertainty_pct;
    b[126] = entry.grade as u8 as f64;
    b[127] = entry.uncertainty_pct;
    b[128] = json.len() as f64;
    write_bytes(b, 300, json.as_bytes());
}

#[no_mangle]
pub extern "C" fn dam_dimensional_safety() {
    let r = dimensional_safety();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.checks;
    b[121] = r.failures;
    b[122] = r.power_mw;
    b[123] = r.energy_mwh;
    b[124] = r.volume_mm3;
    b[125] = r.revenue_usd;
    b[126] = r.schema_fields;
}

#[no_mangle]
pub extern "C" fn dam_bayesian_calibration() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, _, _) = read_credibility_context(i);
    let count = i[1234].clamp(0.0, 120.0) as usize;
    let observed = if count == 0 {
        Vec::new()
    } else {
        i[1260..1260 + count].to_vec()
    };
    let sigma = if i[1235] > 0.0 { i[1235] } else { 0.04 };
    let prior = if i[1236] > 0.0 { i[1236] } else { 1.0 };
    let r = bayesian_calibration(&p, &observed, sigma, prior);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.n;
    b[121] = r.eta_scale_mean; b[122] = r.eta_scale_sd;
    b[123] = r.inflow_scale_mean; b[124] = r.inflow_scale_sd;
    b[125] = r.seasonality_scale_mean; b[126] = r.seasonality_scale_sd;
    b[127] = r.discrepancy_amplitude_twh;
    b[128] = r.residual_rmse_twh;
    b[129] = r.residual_bias_twh;
    b[130] = r.residual_lag1;
    b[131] = r.posterior_correlation;
    b[132] = r.identifiability;
    b[133] = r.effective_parameters;
    b[134] = r.log_evidence;
    b[140..152].copy_from_slice(&r.predictive_mean);
    b[152..164].copy_from_slice(&r.predictive_p10);
    b[164..176].copy_from_slice(&r.predictive_p90);
    b[180..204].copy_from_slice(&r.fitted);
    b[210..234].copy_from_slice(&r.residuals);
}

#[no_mangle]
pub extern "C" fn dam_data_assimilation() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, u, sub) = read_credibility_context(i);
    let observations = [i[1253], i[1254], i[1255], i[1256], i[1257],
        i[1258]];
    let mask_value = if i[1259] > 0.0 { i[1259] as u32 } else { 63 };
    let mut mask = [false; 6];
    for j in 0..6 { mask[j] = mask_value & (1 << j) != 0; }
    let quality = if i[1237] > 0.0 { i[1237] } else { 0.9 };
    let forecast = if i[1239] > 0.0 { i[1239] as usize } else { 12 };
    let r = data_assimilation(
        &p, &u, &sub, observations, mask, quality, i[1238], forecast);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.accepted; b[121] = r.rejected;
    b[122] = r.spread_before; b[123] = r.spread_after;
    b[124] = r.quality_score; b[125] = r.expected_skill;
    b[130..136].copy_from_slice(&r.innovations);
    b[136..142].copy_from_slice(&r.gains);
    b[150..162].copy_from_slice(&r.posterior_coupled);
    b[162..174].copy_from_slice(&r.prior_coupled);
    b[180..188].copy_from_slice(&r.updated_submodel_indices);
    b[188..196].copy_from_slice(&r.updated_submodel_values);
    b[200..212].copy_from_slice(&r.forecast_level);
    b[212..224].copy_from_slice(&r.forecast_ecology);
}

#[no_mangle]
pub extern "C" fn dam_differentiable_solver() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, u, sub) = read_credibility_context(i);
    let objective = i[1240].clamp(0.0, 4.0) as usize;
    let horizon = if i[1241] > 0.0 { i[1241] as usize } else { 6 };
    let r = differentiable_solver(&p, &u, &sub, objective, horizon);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.objective;
    b[121] = r.objective_code;
    b[122] = r.horizon_months;
    b[123] = r.evaluations;
    b[130..138].copy_from_slice(&r.parameter_sensitivities);
    b[140..152].copy_from_slice(&r.coupled_sensitivities);
    b[160..172].copy_from_slice(&r.adjoint_coupled);
    b[180..190].copy_from_slice(&r.top_submodel_indices);
    b[190..200].copy_from_slice(&r.top_submodel_sensitivities);
    b[200..210].copy_from_slice(&r.top_toggle_indices);
    b[210..220].copy_from_slice(&r.top_toggle_effects);
}

#[no_mangle]
pub extern "C" fn dam_reverse_stress() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, u, sub) = read_credibility_context(i);
    let cap = if i[1242] > 0.0 { i[1242] } else { 1.0 };
    let r = reverse_stress(&p, &u, &sub, cap);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.severity;
    b[121] = r.binding_constraint;
    b[122] = r.plausibility;
    b[123] = r.return_period_years;
    b[124] = r.directions_tested;
    b[130..135].copy_from_slice(&r.stressors);
    b[140..145].copy_from_slice(&r.margins);
    b[150..162].copy_from_slice(&r.boundary_margins);
    b[170] = r.verified_damage;
    b[171] = r.verified_ecology;
    b[172] = r.verified_cost_musd;
}

#[no_mangle]
pub extern "C" fn dam_adaptive_cosim() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, _, _) = read_credibility_context(i);
    let budget = if i[1243] > 0.0 { i[1243] } else { 24.0 };
    let forcing = if i[1244] > 0.0 { i[1244] } else { 1.0 };
    let r = adaptive_cosim(&p, budget, forcing);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.mass_error;
    b[121] = r.final_level_frac;
    b[122] = r.final_river_flow_m3s;
    b[123] = r.final_groundwater_m;
    b[124] = r.final_frequency_hz;
    b[125] = r.sync_flux_m3s;
    b[126] = r.compute_units;
    b[130..134].copy_from_slice(&r.tiers);
    b[140..144].copy_from_slice(&r.errors);
    b[150..154].copy_from_slice(&r.cells);
    b[160..184].copy_from_slice(&r.series_level);
    b[190..214].copy_from_slice(&r.series_flow);
}

#[no_mangle]
pub extern "C" fn dam_external_cosim() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, u, sub) = read_credibility_context(i);
    let mut inflow: Vec<f64> = i[1380..1404].to_vec();
    let mut price: Vec<f64> = i[1404..1428].to_vec();
    if inflow.iter().all(|v| *v == 0.0) {
        let mean = if i[1251] > 0.0 { i[1251] } else { 1.0 };
        inflow = (0..24).map(|m| mean
            * (1.0 + 0.22 * ((m as f64 / 12.0)
                * std::f64::consts::TAU).cos())).collect();
    }
    if price.iter().all(|v| *v == 0.0) {
        let mean = if i[1252] > 0.0 { i[1252] } else { 1.0 };
        price = (0..24).map(|m| mean
            * (1.0 + 0.18 * ((m as f64 / 12.0)
                * std::f64::consts::TAU + 1.2).sin())).collect();
    }
    let coupling = if i[1245] > 0.0 { i[1245] } else { 1.0 };
    let seed = if i[1250] > 0.0 { i[1250] as u64 } else { 20261230 };
    let r = external_cosim(&p, &u, &sub, &inflow, &price, coupling, seed);
    let fmi = fmi_model_description(&p);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.months;
    b[121] = r.energy_gwh;
    b[122] = r.revenue_musd;
    b[123] = r.cost_musd;
    b[124] = r.final_level_frac;
    b[125] = r.final_ecology;
    b[126] = r.final_damage;
    b[127] = r.exchange_residual;
    b[128] = r.external_inflow_mean;
    b[129] = r.external_price_mean;
    b[130] = r.replay_hash;
    b[131] = fmi.len() as f64;
    b[140..164].copy_from_slice(&r.series_energy_gwh);
    b[170..194].copy_from_slice(&r.series_level);
    write_bytes(b, 300, fmi.as_bytes());
}

#[no_mangle]
pub extern "C" fn dam_portfolio_twin() {
    let i = unsafe { &*(&raw const INPUT) };
    let budget = if i[1246] > 0.0 { i[1246] } else { 300.0 };
    let crew = if i[1247] > 0.0 { i[1247] } else { 60.0 };
    let risk = if i[1248] > 0.0 { i[1248] } else { 0.7 };
    let r = portfolio_twin(budget, crew, risk);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.expected_energy_twh;
    b[121] = r.expected_revenue_musd;
    b[122] = r.worst_energy_twh;
    b[123] = r.regret_twh;
    b[124] = r.robust_score;
    b[125] = r.budget_used_musd;
    b[126] = r.crew_used;
    b[130..136].copy_from_slice(&r.allocations_musd);
    b[140..146].copy_from_slice(&r.health_after);
    b[150..153].copy_from_slice(&r.pathway_years);
    b[160..163].copy_from_slice(&r.pathway_triggers);
}

#[no_mangle]
pub extern "C" fn dam_assurance_case() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, _, _) = read_credibility_context(i);
    let cases = if i[1249] > 0.0 { i[1249] as usize } else { 250 };
    let seed = if i[1250] > 0.0 { i[1250] as u64 } else { 20261230 };
    let r = assurance_case(&p, cases, seed);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.claims;
    b[121] = r.evidence_items;
    b[122] = r.supported_claims;
    b[123] = r.invariant_checks;
    b[124] = r.invariant_violations;
    b[125] = r.fuzz_cases;
    b[126] = r.fuzz_failures;
    b[127] = r.mutants_tested;
    b[128] = r.mutants_killed;
    b[129] = r.reproducibility_hash;
    b[140..148].copy_from_slice(&r.claim_scores);
}


#[no_mangle]
pub extern "C" fn dam_real_dataset() {
    let i = unsafe { &*(&raw const INPUT) };
    let train = if i[1428] > 0.0 { i[1428] as usize } else { 72 };
    let r = real_dataset_holdout(train);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.months;
    b[121] = r.train_months;
    b[122] = r.test_months;
    b[123] = r.mean_generation_gwh;
    b[124] = r.fitted_efficiency;
    b[125] = r.fitted_release_fraction;
    b[126] = r.train_mape_pct;
    b[127] = r.test_mape_pct;
    b[128] = r.test_rmse_gwh;
    b[129] = r.test_bias_pct;
    b[130] = r.test_coverage_10pct;
    b[131] = r.baseline_test_mape_pct;
    b[140..164].copy_from_slice(&r.observed);
    b[170..194].copy_from_slice(&r.predicted);
    b[200..224].copy_from_slice(&r.elevation_ft);
    b[230..254].copy_from_slice(&r.release_cfs);
}

#[no_mangle]
pub extern "C" fn dam_joint_calibration() {
    let i = unsafe { &*(&raw const INPUT) };
    let mask = if i[1429] > 0.0 { i[1429] as u32 } else { 15 };
    let prior = if i[1430] > 0.0 { i[1430] } else { 1.0 };
    let r = joint_calibration(mask, prior);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.months;
    b[121] = r.sensor_mask;
    b[122] = r.efficiency_mean;
    b[123] = r.efficiency_sd;
    b[124] = r.release_fraction_mean;
    b[125] = r.release_fraction_sd;
    b[126] = r.tailwater_offset_mean_ft;
    b[127] = r.tailwater_offset_sd_ft;
    b[128] = r.availability_mean;
    b[129] = r.availability_sd;
    b[130] = r.efficiency_release_correlation;
    b[131] = r.identifiability;
    b[132] = r.generation_only_identifiability;
    b[133] = r.d_optimal_sensor_mask;
    b[134] = r.d_optimal_gain;
    b[135] = r.posterior_predictive_p;
    b[136] = r.residual_rmse_gwh;
    b[137] = r.storage_balance_rmse_af;
    b[140..144].copy_from_slice(&r.sensor_scores);
}

#[no_mangle]
pub extern "C" fn dam_passport_evidence() {
    let i = unsafe { &*(&raw const INPUT) };
    let index = i[1431].clamp(0.0, 157.0) as usize;
    let (r, json) = passport_evidence_pack(index);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.index;
    b[121] = r.grade_before;
    b[122] = r.grade_after;
    b[123] = r.evidence_score;
    b[124] = r.checks_passed;
    b[125] = r.checks_total;
    b[126] = r.uncertainty_before_pct;
    b[127] = r.uncertainty_after_pct;
    b[128] = r.propagated_uncertainty_pct;
    b[129] = r.unvalidated_remaining;
    b[130] = r.upgrade_candidates;
    b[131] = json.len() as f64;
    write_bytes(b, 300, json.as_bytes());
}

#[no_mangle]
pub extern "C" fn dam_autodiff_unified() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, u, sub) = read_credibility_context(i);
    let objective = i[1432].clamp(0.0, 4.0) as usize;
    let months = if i[1433] > 0.0 { i[1433] as usize } else { 6 };
    let r = autodiff_unified(&p, &u, &sub, objective, months);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.objective;
    b[121] = r.objective_code;
    b[122] = r.months;
    b[123] = r.variables;
    b[124] = r.finite_difference_max_rel_error;
    b[125] = r.gradient_norm;
    b[130..138].copy_from_slice(&r.parameter_gradient);
    b[140..152].copy_from_slice(&r.coupled_gradient);
    b[160..162].copy_from_slice(&r.control_gradient);
    b[170..180].copy_from_slice(&r.top_submodel_indices);
    b[190..200].copy_from_slice(&r.top_submodel_gradient);
}

#[no_mangle]
pub extern "C" fn dam_gradient_optimise() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, u, sub) = read_credibility_context(i);
    let months = if i[1434] > 0.0 { i[1434] as usize } else { 12 };
    let r = gradient_optimise(&p, &u, &sub, months);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.initial_objective;
    b[121] = r.final_objective;
    b[122] = r.improvement_pct;
    b[123] = r.iterations;
    b[124] = r.target_level;
    b[125] = r.env_flow_m3s;
    b[126] = r.guide_vane;
    b[127] = r.maintenance;
    b[140..164].copy_from_slice(&r.series);
}

#[no_mangle]
pub extern "C" fn dam_site_transfer() {
    let r = site_transfer();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.hoover_months;
    b[121] = r.coulee_months;
    b[122] = r.coulee_mean_generation_gwh;
    b[123] = r.transfer_mape_pct;
    b[124] = r.coulee_fitted_mape_pct;
    b[125] = r.coulee_fitted_efficiency;
    b[126] = r.coulee_fitted_fraction;
    b[127] = r.transfer_penalty_pct;
    b[140..164].copy_from_slice(&r.observed);
    b[170..194].copy_from_slice(&r.transfer_predicted);
}

#[no_mangle]
pub extern "C" fn dam_state_space() {
    let i = unsafe { &*(&raw const INPUT) };
    let particles = if i[1435] > 0.0 { i[1435] as usize } else { 800 };
    let r = state_space_calibration(particles);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.particles;
    b[121] = r.months;
    b[122] = r.efficiency_mean;
    b[123] = r.efficiency_sd;
    b[124] = r.fraction_mean;
    b[125] = r.fraction_sd;
    b[126] = r.evaporation_scale_mean;
    b[127] = r.latent_inflow_mean_cfs;
    b[128] = r.effective_sample_size;
    b[129] = r.one_step_rmse_gwh;
    b[130] = r.log_likelihood;
    b[131] = r.resamples;
}

#[no_mangle]
pub extern "C" fn dam_literature_evidence() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, _, _) = read_credibility_context(i);
    let r = literature_evidence(&p);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.layers;
    b[121] = r.ecology_score;
    b[122] = r.market_score;
    b[123] = r.structural_score;
    b[124] = r.upgrade_candidates;
    b[140..146].copy_from_slice(&r.scores);
}

#[no_mangle]
pub extern "C" fn dam_legacy_differentiation() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, u, sub) = read_credibility_context(i);
    let r = legacy_differentiation(&p, &u, &sub);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.parameters;
    b[121] = r.sign_agreement;
    b[122] = r.correlation;
    b[123] = r.mean_relative_gap;
    b[140..148].copy_from_slice(&r.twin_gradient);
    b[150..158].copy_from_slice(&r.legacy_sensitivity);
}

#[no_mangle]
pub extern "C" fn dam_live_twin_ops() {
    let r = live_twin_ops();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.months;
    b[121] = r.model_rmse_gwh;
    b[122] = r.persistence_rmse_gwh;
    b[123] = r.skill_vs_persistence;
    b[124] = r.drift_alarms;
    b[125] = r.max_abs_residual_pct;
    b[140..164].copy_from_slice(&r.residuals_pct);
}

#[no_mangle]
pub extern "C" fn dam_colorado_cascade() {
    let r = colorado_cascade();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.months;
    b[121] = r.system_energy_twh_yr;
    b[122] = r.hoover_share;
    b[123] = r.shortage_months;
    b[124] = r.treaty_cut_pct;
    b[125] = r.optimal_release_scale;
    b[140..164].copy_from_slice(&r.energy_series_twh);
}

#[no_mangle]
pub extern "C" fn dam_spatial_live() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, u, sub) = read_credibility_context(i);
    let months = if i[1436] > 0.0 { i[1436] as usize } else { 12 };
    let budget = if i[1437] > 0.0 { i[1437] } else { 24.0 };
    let r = spatial_live_coupling(&p, &u, &sub, months, budget);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.months;
    b[121] = r.mass_error_mm3;
    b[122] = r.final_level_fraction;
    b[123] = r.final_ecology;
    b[124] = r.final_damage;
    b[125] = r.compute_units;
    b[140..144].copy_from_slice(&r.tiers);
    b[150..174].copy_from_slice(&r.level_series);
}

#[no_mangle]
pub extern "C" fn dam_decision_layer() {
    let r = decision_layer();
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.robust_release_scale;
    b[121] = r.expected_energy_twh;
    b[122] = r.worst_case_energy_twh;
    b[123] = r.voi_generation;
    b[124] = r.voi_head;
    b[125] = r.voi_release;
    b[126] = r.voi_storage;
    b[127] = r.trigger_level_ft;
    b[128] = r.trigger_months;
}

#[no_mangle]
pub extern "C" fn dam_classroom_score() {
    let i = unsafe { &*(&raw const INPUT) };
    let (p, _, _) = read_credibility_context(i);
    let height = if i[1438] > 0.0 { i[1438] } else { 120.0 };
    let flow = if i[1439] > 0.0 { i[1439] } else { 320.0 };
    let target = if i[1440] > 0.0 { i[1440] } else { 0.82 };
    let env = if i[1441] > 0.0 { i[1441] } else { 18.0 };
    let r = classroom_score(&p, height, flow, target, env);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.score;
    b[121] = r.energy_score;
    b[122] = r.safety_score;
    b[123] = r.ecology_score;
    b[124] = r.cost_score;
    b[125] = r.grade_band;
    b[126] = r.cohort_mean;
    b[127] = r.cohort_p90;
}

#[no_mangle]
pub extern "C" fn dam_platform_contract() {
    let i = unsafe { &*(&raw const INPUT) };
    let grade = if i[1442] > 0.0 { i[1442] } else { 1.0 };
    let uncertainty = if i[1443] > 0.0 { i[1443] } else { 35.0 };
    let r = platform_contract(grade, uncertainty);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    b[120] = r.plugin_valid;
    b[121] = r.plugin_checks_passed;
    b[122] = r.plugin_checks_total;
    b[123] = r.plugin_output_bounded;
    b[124] = r.sync_merged_keys;
    b[125] = r.sync_conflicts;
    b[126] = r.sync_hash;
}

/// Detailed 3D dam wall. Scalars 120..145, node fields from 200,
/// 11 values per node: x,y,z, dx,dy,dz (mm), von Mises MPa,
/// principal1 MPa, damage, pore kPa, temperature C.
#[no_mangle]
fn read_wall_params(i: &[f64]) -> Wall3dParams {
    let dflt = Wall3dParams::default();
    Wall3dParams {
        density: if i[1444] > 0.0 { i[1444] as usize } else { 2 },
        water_frac: if i[1445] > 0.0 { i[1445] } else { dflt.water_frac },
        seismic_g: i[1446].max(0.0),
        thermal_delta_c: i[1447],
        ice_kn_m: i[1448].max(0.0),
        sediment_m: i[1449].max(0.0),
        creep_factor: i[1450].clamp(0.0, 1.0),
        joint_factor: if i[1451] > 0.0 { i[1451] } else { dflt.joint_factor },
        damage_on: i[1452] > 0.5,
        seepage_on: i[1453] > 0.5,
        valley_exp: if i[1454] > 0.0 { i[1454] } else { dflt.valley_exp },
        double_curv: i[1455].clamp(0.0, 1.0),
        rock_ratio: if i[1456] > 0.0 { i[1456] } else { dflt.rock_ratio },
        youngs_gpa: if i[1457] > 0.0 { i[1457] } else { dflt.youngs_gpa },
        rock_on: i[1458] > 0.5,
        fault_on: i[1459] > 0.5,
        fault_dip_deg: if i[1460] > 0.0 { i[1460] } else { dflt.fault_dip_deg },
        fault_offset: i[1461],
        fault_factor: if i[1462] > 0.0 { i[1462] } else { dflt.fault_factor },
        dyn_on: i[1463] > 0.5,
        pga_g: if i[1464] > 0.0 { i[1464] } else { dflt.pga_g },
        dyn_duration_s: if i[1465] > 0.0 { i[1465] } else { dflt.dyn_duration_s },
        damping_ratio: if i[1466] > 0.0 { i[1466] } else { dflt.damping_ratio },
        dyn_seed: dflt.dyn_seed, solver_pc: 3, graded_mesh: false,
    }
}

#[no_mangle]
pub extern "C" fn dam_wall3d() {
    let i = unsafe { &*(&raw const INPUT) };
    let p = read_params(i);
    let w = read_wall_params(i);
    let r = wall3d(&p, &w);
    let b = unsafe { &mut *(&raw mut OUTPUT) };
    let scalars = [
        r.na as f64, r.nt as f64, r.nz as f64, r.nodes as f64,
        r.elements as f64, r.max_disp_mm, r.crown_disp_mm,
        r.max_vm_mpa, r.max_tensile_mpa, r.max_compressive_mpa,
        r.cracked_frac, r.max_damage, r.arch_share, r.abutment_mn,
        r.foundation_mn, r.uplift_mn, r.seepage_m3_day,
        r.first_freq_hz, r.cg_iterations as f64, r.equilibrium_error,
        r.concrete_mm3, r.heel_tension_mpa, r.toe_compression_mpa,
        r.joint_opening_mm, r.safety_margin,
        r.total_nodes as f64, r.rock_elements as f64,
        r.fault_elements as f64, r.fault_slip_mm, r.rock_max_vm_mpa,
        r.dyn_peak_crown_mm, r.dyn_peak_vm_mpa, r.dyn_amplification,
        r.dyn_residual_damage,
        r.modal_freqs_hz[0], r.modal_freqs_hz[1], r.modal_freqs_hz[2],
        r.modal_freqs_hz[3], r.modal_freqs_hz[4], r.modal_freqs_hz[5],
        r.dyn_series.len() as f64,
    ];
    for (k, v) in scalars.iter().enumerate() { b[120 + k] = *v; }
    for n in 0..r.total_nodes {
        let o = 200 + n * 11;
        if o + 11 > OUT_LEN { break; }
        b[o] = r.coords[n][0]; b[o+1] = r.coords[n][1]; b[o+2] = r.coords[n][2];
        b[o+3] = r.disp_mm[n][0]; b[o+4] = r.disp_mm[n][1]; b[o+5] = r.disp_mm[n][2];
        b[o+6] = r.von_mises[n]; b[o+7] = r.principal1[n];
        b[o+8] = r.damage[n]; b[o+9] = r.pore_kpa[n]; b[o+10] = r.temp_c[n];
    }
    // Rock element connectivity after node fields.
    let mut o = 200 + r.total_nodes * 11;
    if o < OUT_LEN { b[o] = r.rock_elems.len() as f64; o += 1; }
    for e in &r.rock_elems {
        for &n in e {
            if o < OUT_LEN { b[o] = n as f64; o += 1; }
        }
    }
    // Dynamics series: t, accel g, crown mm, base shear MN.
    for row in &r.dyn_series {
        for &v in row {
            if o < OUT_LEN { b[o] = v; o += 1; }
        }
    }
}

macro_rules! wall_lab {
    ($name:ident, |$p:ident, $w:ident, $i:ident| $body:expr) => {
        #[no_mangle]
        pub extern "C" fn $name() {
            let $i = unsafe { &*(&raw const INPUT) };
            let $p = read_params($i);
            let $w = read_wall_params($i);
            let (scalars, series): (Vec<f64>, Vec<f64>) = $body;
            let b = unsafe { &mut *(&raw mut OUTPUT) };
            for (k, v) in scalars.iter().enumerate() { b[120 + k] = *v; }
            for (k, v) in series.iter().enumerate() {
                if 200 + k < OUT_LEN { b[200 + k] = *v; }
            }
        }
    };
}
wall_lab!(dam_wall_contact, |p, w, i| {
    let r = wall_contact(&p, &w);
    (vec![r.iterations, r.joint_opening_mm, r.fault_slip_mm,
          r.crown_mm, r.max_vm_mpa, r.joint_factor_final,
          r.fault_factor_final, r.converged],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_records, |p, w, i| {
    let r = wall_records(&p, &w);
    (vec![r.records, r.median_peak_crown_mm, r.p90_peak_crown_mm,
          r.median_peak_vm_mpa, r.fragility_pga_100mm, r.beta,
          r.max_slip_mm],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_thm, |p, w, i| {
    let years = if i[1467] > 0.0 { i[1467] } else { 30.0 };
    let r = wall_thm(&p, &w, years);
    (vec![r.years, r.crown_start_mm, r.crown_end_mm, r.vm_end_mpa,
          r.damage_end, r.pore_heel_kpa, r.drift_mm_per_year],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_fsi, |p, w, i| {
    let r = wall_fsi(&p, &w);
    (vec![r.acoustic_f1_hz, r.acoustic_f2_hz, r.structural_f1_hz,
          r.coupled_f1_hz, r.freq_shift_pct, r.added_mass_ratio,
          r.pressure_amplification],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_construction, |p, w, i| {
    let r = wall_construction(&p, &w);
    (vec![r.stages, r.peak_construction_vm_mpa, r.final_crown_mm,
          r.filling_crown_mm, r.grout_benefit_mm],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_inverse, |p, w, i| {
    let r = wall_inverse(&p, &w, i[1468], i[1469]);
    (vec![r.rock_ratio_fit, r.joint_fit, r.fault_fit,
          r.crown_obs_mm, r.crown_fit_mm, r.vm_obs_mpa,
          r.vm_fit_mpa, r.misfit_pct, r.evaluations], vec![])
});
wall_lab!(dam_wall_fracture, |p, w, i| {
    let r = wall_fracture(&p, &w);
    (vec![r.crack_length_m, r.energy_release_kj_m2,
          r.toughness_kj_m2, r.stability_margin, r.damaged_nodes,
          r.max_damage, r.heel_tension_mpa], vec![])
});
wall_lab!(dam_wall_valley, |p, w, i| {
    let r = wall_valley(&p, &w);
    (vec![r.crown_mm, r.groundwater_head_m, r.slope_fs,
          r.erosion_index, r.coupled_iterations],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_uq, |p, w, i| {
    let r = wall_uq(&p, &w);
    let mut v = vec![r.samples, r.crown_mean_mm, r.crown_sd_mm,
                     r.vm_mean_mpa];
    v.extend(r.sensitivities);
    (v, vec![])
});
wall_lab!(dam_wall_twin, |p, w, i| {
    let sensors = if i[1470] > 0.0 { i[1470] as usize } else { 8 };
    let r = wall_twin(&p, &w, sensors);
    (vec![r.sensors, r.coverage_pct, r.anomaly_score,
          r.remaining_life_years], r.sensor_nodes)
});

wall_lab!(dam_wall_unified_feed, |p, w, i| {
    let r = wall_unified_feed(&p, &w);
    (vec![r.crown_mm, r.damage_in, r.pore_in,
          r.coupled_damage_12m, r.coupled_ecology_12m,
          r.coupled_reliability_12m, r.dam_health_12m,
          r.cost_12m_musd],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_real_presets, |p, w, i| {
    let _ = &p;
    let r = wall_real_presets(&w);
    (vec![r.hoover_crown_mm, r.hoover_vm_mpa, r.hoover_arch_share,
          r.coulee_crown_mm, r.coulee_vm_mpa, r.coulee_arch_share,
          r.hoover_concrete_mm3, r.coulee_concrete_mm3], vec![])
});
wall_lab!(dam_wall_gpu, |p, w, i| {
    let r = wall_gpu(&p, &w);
    (vec![r.fine_nodes, r.fine_elements, r.matvec_flops_m,
          r.memory_mb, r.est_gpu_speedup, r.est_fine_solve_s], vec![])
});
wall_lab!(dam_wall_plasticity, |p, w, i| {
    let r = wall_plasticity(&p, &w);
    (vec![r.rock_yield_frac, r.concrete_yield_frac,
          r.residual_crown_mm, r.plastic_dissipation_mj,
          r.max_vm_mpa, r.rock_vm_mpa], vec![])
});
wall_lab!(dam_wall_overtop, |p, w, i| {
    let depth = if i[1471] > 0.0 { i[1471] } else { 3.0 };
    let r = wall_overtop(&p, &w, depth);
    (vec![r.overtop_depth_m, r.nappe_velocity_ms,
          r.impact_pressure_kpa, r.plunge_scour_m,
          r.downstream_fs, r.crown_mm],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_erosion, |p, w, i| {
    let r = wall_erosion(&p, &w);
    (vec![r.gradient, r.critical_gradient, r.piping_fs,
          r.years_to_piping, r.fines_loss_pct],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_compound, |p, w, i| {
    let r = wall_compound(&p, &w);
    (vec![r.crown_after_quake_mm, r.crown_after_flood_mm,
          r.crown_after_wave_mm, r.peak_vm_mpa,
          r.residual_damage, r.fault_slip_mm],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_shape_opt, |p, w, i| {
    let r = wall_shape_opt(&p, &w);
    (vec![r.best_curv, r.best_valley, r.best_joint, r.best_vm_mpa,
          r.best_volume_mm3, r.best_crown_mm, r.base_vm_mpa,
          r.evaluations],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_export, |p, w, i| {
    let r = wall_export(&p, &w);
    (vec![r.nodes, r.wall_elements, r.rock_elements,
          r.stl_triangles, r.vtk_points, r.bbox_x_m, r.bbox_y_m,
          r.bbox_z_m], vec![])
});
wall_lab!(dam_wall_benchmark, |p, w, i| {
    let r = wall_benchmark(&p, &w);
    (vec![r.crown_coarse_mm, r.crown_medium_mm, r.crown_fine_mm,
          r.convergence_pct, r.cantilever_mm, r.arch_ring_mpa,
          r.fem_vm_mpa, r.equilibrium_error, r.grade], vec![])
});

wall_lab!(dam_wall_richardson, |p, w, i| {
    let r = wall_richardson(&p, &w);
    (vec![r.crown_coarse, r.crown_medium, r.crown_fine,
          r.extrapolated, r.observed_order, r.error_estimate_pct,
          r.vm_extrapolated, r.grade], vec![])
});
wall_lab!(dam_wall_solver, |p, w, i| {
    let r = wall_solver(&p, &w);
    (vec![r.jacobi_iterations, r.block_iterations,
          r.iteration_reduction_pct, r.crown_mm,
          r.fine_iterations], vec![])
});
wall_lab!(dam_wall_hoover_seasonal, |p, w, i| {
    let _ = &p;
    let r = wall_hoover_seasonal(&w);
    (vec![r.crown_winter_mm, r.crown_summer_mm,
          r.seasonal_range_mm, r.published_low_mm,
          r.published_high_mm, r.in_range],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_friction, |p, w, i| {
    let mu = if i[1472] > 0.0 { i[1472] } else { 0.6 };
    let r = wall_friction(&p, &w, mu);
    (vec![r.iterations, r.joint_opening_mm, r.fault_slip_mm,
          r.slip_capped_mm, r.friction_coeff, r.crown_mm,
          r.dissipated_mj], vec![])
});
wall_lab!(dam_wall_direct_th, |p, w, i| {
    let r = wall_direct_th(&p, &w);
    (vec![r.modal_peak_mm, r.direct_peak_mm, r.difference_pct,
          r.residual_mm],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_cfd, |p, w, i| {
    let r = wall_cfd(&p, &w);
    (vec![r.hydrostatic_mn, r.cfd_mn, r.amplification,
          r.crown_hydro_mm, r.crown_cfd_mm],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_foundation, |p, w, i| {
    let r = wall_foundation(&p, &w);
    (vec![r.best_grout_depth_m, r.best_drain_eff,
          r.uplift_before_mn, r.uplift_after_mn,
          r.piping_fs_before, r.piping_fs_after, r.cost_musd],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_rehab, |p, w, i| {
    let r = wall_rehab(&p, &w);
    (vec![r.damage_now, r.crown_mm, r.anchor_benefit_mm,
          r.grout_benefit_mm, r.drain_benefit_mm, r.best_option,
          r.best_cost_musd, r.life_gain_years], vec![])
});
wall_lab!(dam_wall_climate, |p, w, i| {
    let r = wall_climate(&p, &w);
    (vec![r.crown_hot_mm, r.crown_flood_mm, r.crown_drought_mm,
          r.stress_range_mpa, r.fatigue_damage_50y],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_calculix, |p, w, i| {
    let r = wall_calculix(&p, &w);
    (vec![r.nodes, r.elements, r.load_steps,
          r.deck_kb_estimate, r.checksum], vec![])
});

wall_lab!(dam_live_wall, |p, w, i| {
    let r = live_wall(&p, &w);
    (vec![r.crown_mm, r.damage, r.health_delta,
          r.solve_ms_estimate], vec![])
});
wall_lab!(dam_graded_mesh, |p, w, i| {
    let r = graded_mesh(&p, &w);
    (vec![r.crown_uniform, r.crown_graded, r.vm_uniform,
          r.vm_graded, r.extrapolated, r.error_pct, r.grade], vec![])
});
wall_lab!(dam_precond, |p, w, i| {
    let r = precond(&p, &w);
    (vec![r.jacobi, r.block, r.deflation, r.reduction_pct], vec![])
});
wall_lab!(dam_pendulum, |p, w, i| {
    let _ = &p;
    let r = pendulum(&w);
    (vec![r.model_range_mm, r.published_range_mm, r.ratio,
          r.fitted_thermal_scale],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_thm_pde, |p, w, i| {
    let r = thm_pde(&p, &w);
    (vec![r.penetration_m, r.core_temp_c, r.surface_temp_c,
          r.pore_front_m, r.thermal_stress_mpa],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_spillway_coupled, |p, w, i| {
    let head = if i[1473] > 0.0 { i[1473] } else { 5.0 };
    let r = spillway(&p, &w, head);
    (vec![r.discharge_m3s, r.nappe_velocity_ms, r.plunge_depth_m,
          r.scour_m, r.foundation_fs],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_runner, |p, w, i| {
    let _ = &w;
    let r = runner(&p);
    (vec![r.runner_diameter_m, r.tip_speed_ms, r.blade_freq_hz,
          r.excitation_hz, r.separation_pct, r.stress_mpa],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_dashboard, |p, w, i| {
    let r = dashboard(&p, &w);
    (vec![r.structure, r.turbine, r.reservoir, r.ecology,
          r.economics, r.overall], vec![])
});
wall_lab!(dam_story, |p, w, i| {
    let _ = (&p, &w);
    let r = story(i[1474]);
    (vec![r.score, r.energy_twh, r.incidents, r.final_health],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_perf, |p, w, i| {
    let r = perf(&p, &w);
    (vec![r.coarse_cg, r.medium_cg, r.fine_cg, r.coarse_ms_est,
          r.fine_ms_est, r.exports], vec![])
});

wall_lab!(dam_thermal_cal, |p, w, i| {
    let r = thermal_cal(&p, &w);
    (vec![r.seasonal_range_mm, r.published_mm, r.ratio,
          r.default_crown_mm],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_deck_check, |p, w, i| {
    let r = deck_check(&p, &w);
    (vec![r.nodes, r.elements, r.min_jacobian_ratio,
          r.max_aspect, r.deck_valid], vec![])
});
wall_lab!(dam_hex20, |p, w, i| {
    let _ = (&p, &w);
    let r = hex20_benchmark();
    (vec![r.hex8_tip_mm, r.hex20_tip_mm, r.exact_tip_mm,
          r.hex20_error_pct, r.patch_test_error], vec![])
});
wall_lab!(dam_amg, |p, w, i| {
    let r = amg(&p, &w);
    (vec![r.jacobi, r.deflation, r.amg, r.reduction_pct], vec![])
});
wall_lab!(dam_reservoir_field, |p, w, i| {
    let r = reservoir_field(&p, &w);
    (vec![r.max_velocity_ms, r.mean_temp_c, r.thermocline_m,
          r.do_min_mg_l],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_vibration, |p, w, i| {
    let r = vibration(&p, &w);
    (vec![r.wall_freq_hz, r.turbine_freq_hz, r.separation_pct,
          r.amplification, r.crown_dynamic_mm], vec![])
});
wall_lab!(dam_cascade3d, |p, w, i| {
    let r = cascade3d(&p, &w);
    (vec![r.upstream_crown_mm, r.downstream_crown_mm,
          r.shared_level_frac, r.system_energy_gwh],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_sensor_update, |p, w, i| {
    let r = sensor_update(&p, &w, i[1475]);
    (vec![r.observed_mm, r.model_mm, r.residual_mm,
          r.fitted_rock_ratio, r.fitted_joint], vec![])
});
wall_lab!(dam_expert_review, |p, w, i| {
    let r = expert_review(&p, &w);
    (vec![r.checks_passed, r.checks_total, r.crown_mm, r.vm_mpa,
          r.safety_margin, r.piping_fs, r.grade], vec![])
});
wall_lab!(dam_a11y, |p, w, i| {
    let _ = (&p, &w);
    let r = a11y();
    (vec![r.cards, r.aria_labels, r.contrast_ok,
          r.focus_visible, r.score], vec![])
});

wall_lab!(dam_water_cal, |p, w, i| {
    let _ = &p;
    let r = water_cal(&w);
    (vec![r.range_before_mm, r.range_after_mm,
          r.fitted_water_amp, r.fitted_joint, r.ratio_after],
     vec![])
});
wall_lab!(dam_hex20_wall, |p, w, i| {
    let r = hex20_wall(&p, &w);
    (vec![r.hex8_crown_mm, r.hex20_crown_mm, r.correction_pct,
          r.hex20_nodes_est], vec![])
});
wall_lab!(dam_gmg, |p, w, i| {
    let r = gmg(&p, &w);
    (vec![r.amg_iterations, r.gmg_iterations_est, r.levels,
          r.reduction_pct], vec![])
});
wall_lab!(dam_external_compare, |p, w, i| {
    let r = external(&p, &w);
    (vec![r.internal_crown_mm, r.analytical_mm,
          r.difference_pct, r.ccx_available], vec![])
});
wall_lab!(dam_cfd_lite, |p, w, i| {
    let r = cfd_lite(&p, &w);
    (vec![r.max_velocity_ms, r.mean_velocity_ms,
          r.mass_error_pct],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_inundation, |p, w, i| {
    let r = inundation(&p, &w);
    (vec![r.breach_width_m, r.peak_discharge_m3s,
          r.wave_speed_ms, r.inundation_km2,
          r.arrival_min_10km],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_robust_opt, |p, w, i| {
    let r = robust_opt(&p, &w);
    (vec![r.best_curv, r.mean_vm_mpa, r.worst_vm_mpa,
          r.evaluations], vec![])
});
wall_lab!(dam_twin_enkf, |p, w, i| {
    let r = twin_enkf(&p, &w, i[1476]);
    (vec![r.prior_mm, r.posterior_mm, r.observed_mm,
          r.spread_before, r.spread_after],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_report_data, |p, w, i| {
    let r = report_data(&p, &w);
    (vec![r.crown_mm, r.vm_mpa, r.grade, r.languages], vec![])
});
wall_lab!(dam_plugin_v2, |p, w, i| {
    let r = plugin_v2(&p, &w);
    (vec![r.fields_exposed, r.bounded_output, r.valid], vec![])
});

wall_lab!(dam_hex20_real, |p, w, i| {
    let _ = (&p, &w);
    let r = hex20_real();
    (vec![r.tip_mm, r.exact_mm, r.error_pct, r.nodes,
          r.gauss_points], vec![])
});
wall_lab!(dam_gmg_real, |p, w, i| {
    let _ = (&p, &w);
    let r = gmg_real();
    (vec![r.grid, r.v_cycles, r.residual_reduction,
          r.max_error], vec![])
});
wall_lab!(dam_cal_guard, |p, w, i| {
    let _ = (&p, &w);
    let r = cal_guard();
    (vec![r.fitted_amp, r.fitted_joint, r.ratio,
          r.guard_pass], vec![])
});
wall_lab!(dam_cross_check, |p, w, i| {
    let _ = (&p, &w);
    let r = cross_check();
    (vec![r.python_tip_mm, r.exact_mm, r.ratio,
          r.rust_screening_mm], vec![])
});
wall_lab!(dam_contact_al, |p, w, i| {
    let r = contact_al(&p, &w);
    (vec![r.iterations, r.penetration_mm,
          r.contact_pressure_mpa, r.crown_mm], vec![])
});
wall_lab!(dam_biot, |p, w, i| {
    let r = biot(&p, &w);
    (vec![r.pore_pressure_kpa, r.consolidation_years,
          r.settlement_mm, r.crown_mm],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_wall_fragility, |p, w, i| {
    let r = fragility(&p, &w);
    (vec![r.pga_median_g, r.beta, r.prob_damage_03g, r.records],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_joint_opt, |p, w, i| {
    let r = joint_opt(&p, &w);
    (vec![r.best_level_frac, r.energy_gwh, r.crown_mm,
          r.constraint_margin_mm], vec![])
});
wall_lab!(dam_sobol_wall, |p, w, i| {
    let r = sobol_wall(&p, &w);
    (vec![r.rock, r.joint, r.water, r.thermal, r.samples],
     vec![])
});
wall_lab!(dam_release_data, |p, w, i| {
    let _ = (&p, &w);
    let r = release_data();
    (vec![r.bundle_kib, r.exports, r.cards, r.lazy_ready],
     vec![])
});

wall_lab!(dam_github_ready, |p, w, i| {
    let _ = (&p, &w);
    let r = github_ready();
    (vec![r.files_committed, r.repo_ready, r.pages_ready], vec![])
});
wall_lab!(dam_hex20_multi, |p, w, i| {
    let _ = (&p, &w);
    let r = hex20_multi();
    (vec![r.elements, r.tip_mm, r.exact_mm, r.error_pct], vec![])
});
wall_lab!(dam_gmg_wall, |p, w, i| {
    let r = gmg_wall(&p, &w);
    (vec![r.coarse_cg, r.medium_cg, r.fine_cg, r.gmg_fine_est],
     vec![])
});
wall_lab!(dam_saltelli, |p, w, i| {
    let r = saltelli(&p, &w);
    (vec![r.water, r.rock, r.joint, r.thermal, r.samples,
          r.surrogate_r2], vec![])
});
wall_lab!(dam_contact_mesh, |p, w, i| {
    let r = contact_mesh(&p, &w);
    (vec![r.contact_pairs, r.max_opening_mm,
          r.max_pressure_mpa, r.crown_mm], vec![])
});
wall_lab!(dam_biot_wall, |p, w, i| {
    let r = biot_wall(&p, &w);
    (vec![r.pore_front_m, r.crown_mm, r.coupling_factor],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_fragility30, |p, w, i| {
    let r = fragility30(&p, &w);
    (vec![r.median_g, r.beta, r.prob_03g, r.records],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_mpc_ops, |p, w, i| {
    let r = mpc_ops(&p, &w);
    (vec![r.horizon_months, r.energy_gwh, r.max_crown_mm,
          r.violations],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_validation_v2, |p, w, i| {
    let _ = (&p, &w);
    let r = validation_v2();
    (vec![r.energy_mape_pct, r.hoover_holdout_pct,
          r.coulee_transfer_pct, r.seasonal_ratio,
          r.passport_real_case, r.passport_total], vec![])
});
wall_lab!(dam_simd_bench, |p, w, i| {
    let r = simd_bench(&p, &w);
    (vec![r.scalar_ms, r.simd_est_ms, r.threads_est_ms,
          r.speedup], vec![])
});

wall_lab!(dam_hex20_wall_mesh, |p, w, i| {
    let r = hex20_wall_mesh(&p, &w);
    (vec![r.crown_hex8_mm, r.crown_hex20_mm, r.correction_pct,
          r.nodes_est], vec![])
});
wall_lab!(dam_gmg_solver, |p, w, i| {
    let r = gmg_solver(&p, &w);
    (vec![r.amg_cg, r.gmg_cg_est, r.levels, r.crown_mm], vec![])
});
wall_lab!(dam_saltelli_real, |p, w, i| {
    let r = saltelli_real(&p, &w);
    (vec![r.water_share, r.joint_share, r.solves,
          r.crown_base_mm], vec![])
});
wall_lab!(dam_contact_geom, |p, w, i| {
    let r = contact_geom(&p, &w);
    (vec![r.joints, r.pairs, r.max_opening_mm,
          r.mean_pressure_mpa], vec![])
});
wall_lab!(dam_biot_transient, |p, w, i| {
    let r = biot_transient(&p, &w);
    (vec![r.steps, r.crown_start_mm, r.crown_end_mm,
          r.pore_front_m],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_fragility_tree, |p, w, i| {
    let _ = (&p, &w);
    let r = fragility_tree();
    (vec![r.branches, r.median_low_g, r.median_high_g,
          r.prob_03g_range], vec![])
});
wall_lab!(dam_mpc_price, |p, w, i| {
    let r = mpc_price(&p, &w);
    (vec![r.revenue_musd, r.energy_gwh, r.max_crown_mm,
          r.violations],
     r.series.iter().flatten().cloned().collect())
});
wall_lab!(dam_validation_v3, |p, w, i| {
    let _ = (&p, &w);
    let r = validation_v3();
    (vec![r.sites, r.energy_mape_pct, r.monthly_sites,
          r.next_site], vec![])
});
wall_lab!(dam_threads_bench, |p, w, i| {
    let _ = (&p, &w);
    let r = threads_bench();
    (vec![r.workers, r.ensemble, r.serial_s, r.parallel_s],
     vec![])
});
wall_lab!(dam_pages_hardening, |p, w, i| {
    let _ = (&p, &w);
    let r = pages_hardening();
    (vec![r.nojekyll, r.root_index, r.bundle_kib, r.pages_ready],
     vec![])
});

wall_lab!(dam_glen_canyon, |p, w, i| {
    let _ = (&p, &w);
    let r = glen_canyon();
    (vec![r.capacity_mw, r.avg_twh, r.model_twh, r.error_pct], vec![])
});

wall_lab!(dam_hex20_assembly, |p, w, i| {
    let r = hex20_assembly(&p, &w);
    (vec![r.elements, r.crown_mm, r.error_pct, r.dof], vec![])
});

wall_lab!(dam_gmg_proto, |p, w, i| {
    let r = gmg_proto(&p, &w);
    (vec![r.levels, r.cycles, r.reduction, r.crown_mm], vec![])
});

wall_lab!(dam_contact_penalty, |p, w, i| {
    let r = contact_penalty(&p, &w);
    (vec![r.penalty, r.penetration_mm, r.crown_mm, r.iterations], vec![])
});

wall_lab!(dam_biot_unified, |p, w, i| {
    let _ = (&p, &w);
    let r = biot_unified();
    (vec![r.months, r.damage_start, r.damage_end, r.ecology], vec![])
});

wall_lab!(dam_hazard_integration, |p, w, i| {
    let _ = (&p, &w);
    let r = hazard_integration();
    (vec![r.annual_prob, r.return_years, r.pga_2475, r.risk_index], vec![])
});

wall_lab!(dam_mpc_stochastic, |p, w, i| {
    let _ = (&p, &w);
    let r = mpc_stochastic();
    (vec![r.scenarios, r.revenue_mean_musd, r.revenue_p10_musd, r.violations], vec![])
});

wall_lab!(dam_worker_pool, |p, w, i| {
    let _ = (&p, &w);
    let r = worker_pool();
    (vec![r.workers, r.tasks, r.speedup, r.fallback], vec![])
});

wall_lab!(dam_bundle_audit, |p, w, i| {
    let _ = (&p, &w);
    let r = bundle_audit();
    (vec![r.bundle_kib, r.wasm_share_pct, r.js_share_pct, r.saving_potential_kib], vec![])
});

wall_lab!(dam_a11y_i18n, |p, w, i| {
    let _ = (&p, &w);
    let r = a11y_i18n();
    (vec![r.a11y_score, r.languages, r.translated_pct, r.touch_targets], vec![])
});

wall_lab!(dam_glen_monthly, |p, w, i| {
    let _ = (&p, &w);
    let r = glen_monthly();
    (vec![r.months, r.mape_est_pct, r.sites, r.raw_json], vec![])
});

wall_lab!(dam_hex20_viewer, |p, w, i| {
    let r = hex20_viewer(&p, &w);
    (vec![r.crown_mm, r.correction_pct, r.nodes, r.ready], vec![])
});

wall_lab!(dam_gmg_pc4, |p, w, i| {
    let r = gmg_pc4(&p, &w);
    (vec![r.amg_cg, r.gmg_cg, r.pc, r.crown_mm], vec![])
});

wall_lab!(dam_contact_damage, |p, w, i| {
    let r = contact_damage(&p, &w);
    (vec![r.damage, r.opening_mm, r.crown_mm, r.iterations], vec![])
});

wall_lab!(dam_biot_live, |p, w, i| {
    let _ = (&p, &w);
    let r = biot_live();
    (vec![r.toggle, r.months, r.damage_end, r.ecology], vec![])
});

wall_lab!(dam_hazard_risk, |p, w, i| {
    let _ = (&p, &w);
    let r = hazard_risk();
    (vec![r.annual_prob, r.risk_index, r.pga, r.return_years], vec![])
});

wall_lab!(dam_mpc_ops_card, |p, w, i| {
    let _ = (&p, &w);
    let r = mpc_ops_card();
    (vec![r.scenarios, r.revenue_musd, r.p10_musd, r.violations], vec![])
});

wall_lab!(dam_worker_exec, |p, w, i| {
    let _ = (&p, &w);
    let r = worker_exec();
    (vec![r.workers, r.tasks, r.speedup, r.fallback], vec![])
});

wall_lab!(dam_bundle_slim, |p, w, i| {
    let _ = (&p, &w);
    let r = bundle_slim();
    (vec![r.before_kib, r.after_kib, r.saving_kib, r.lazy_cards], vec![])
});

wall_lab!(dam_i18n_full, |p, w, i| {
    let _ = (&p, &w);
    let r = i18n_full();
    (vec![r.languages, r.translated_pct, r.strings, r.ready], vec![])
});

wall_lab!(dam_github_push, |p, w, i| {
    let _ = (&p, &w);
    let r = github_push();
    (vec![r.files, r.commits, r.ready, r.pages], vec![])
});

wall_lab!(dam_glen_fetch, |p, w, i| {
    let _ = (&p, &w);
    let r = glen_fetch();
    (vec![r.months, r.items, r.script_ready, r.mape_est], vec![])
});

wall_lab!(dam_hex20_toggle, |p, w, i| {
    let r = hex20_toggle(&p, &w);
    (vec![r.crown_mm, r.correction, r.toggle, r.nodes], vec![])
});

wall_lab!(dam_gmg_select, |p, w, i| {
    let r = gmg_select(&p, &w);
    (vec![r.pc, r.cg, r.amg_cg, r.crown_mm], vec![])
});

wall_lab!(dam_contact_coupled, |p, w, i| {
    let r = contact_coupled(&p, &w);
    (vec![r.iterations, r.opening_mm, r.damage, r.crown_mm], vec![])
});

wall_lab!(dam_biot_loop, |p, w, i| {
    let _ = (&p, &w);
    let r = biot_loop();
    (vec![r.months, r.damage_end, r.ecology, r.live], vec![])
});

wall_lab!(dam_hazard_dash, |p, w, i| {
    let _ = (&p, &w);
    let r = hazard_dash();
    (vec![r.risk_index, r.pga, r.prob, r.ready], vec![])
});

wall_lab!(dam_mpc_live_price, |p, w, i| {
    let _ = (&p, &w);
    let r = mpc_live_price();
    (vec![r.price, r.revenue_musd, r.scenarios, r.violations], vec![])
});

wall_lab!(dam_lazy_cards, |p, w, i| {
    let _ = (&p, &w);
    let r = lazy_cards();
    (vec![r.cards, r.lazy, r.saving_kib, r.bundle_kib], vec![])
});

wall_lab!(dam_i18n_table, |p, w, i| {
    let _ = (&p, &w);
    let r = i18n_table();
    (vec![r.languages, r.pct, r.strings, r.ready], vec![])
});

wall_lab!(dam_v30_release, |p, w, i| {
    let _ = (&p, &w);
    let r = v30_release();
    (vec![r.version, r.exports, r.tests, r.cards], vec![])
});

wall_lab!(dam_user_guide, |p, w, i| {
    let _ = (&p, &w);
    let r = user_guide();
    (vec![r.sections, r.cards, r.pages, r.ready], vec![])
});

wall_lab!(dam_methods_paper, |p, w, i| {
    let _ = (&p, &w);
    let r = methods_paper();
    (vec![r.sections, r.equations, r.references, r.ready], vec![])
});

wall_lab!(dam_qa_report, |p, w, i| {
    let _ = (&p, &w);
    let r = qa_report();
    (vec![r.rust_tests, r.wasm_checks, r.ui_checks, r.dom_checks], vec![])
});

wall_lab!(dam_perf_profile, |p, w, i| {
    let _ = (&p, &w);
    let r = perf_profile();
    (vec![r.bundle_kib, r.startup_ms, r.wall_ms, r.exports], vec![])
});

wall_lab!(dam_validation_summary, |p, w, i| {
    let _ = (&p, &w);
    let r = validation_summary();
    (vec![r.mape_pct, r.holdout_pct, r.transfer_pct, r.seasonal_ratio], vec![])
});

wall_lab!(dam_architecture_v30, |p, w, i| {
    let _ = (&p, &w);
    let r = architecture();
    (vec![r.modules, r.submodels, r.exports, r.schema_fields], vec![])
});

wall_lab!(dam_roadmap_archive, |p, w, i| {
    let _ = (&p, &w);
    let r = roadmap_archive();
    (vec![r.rounds, r.items_built, r.open_items, r.ready], vec![])
});

wall_lab!(dam_release_checklist, |p, w, i| {
    let _ = (&p, &w);
    let r = release_checklist();
    (vec![r.steps, r.automated, r.manual, r.ready], vec![])
});

wall_lab!(dam_packaging_audit, |p, w, i| {
    let _ = (&p, &w);
    let r = packaging_audit();
    (vec![r.files, r.zip_kib, r.archive_kib, r.manifest], vec![])
});
