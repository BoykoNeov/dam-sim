//! Minimal generated FMI 3.0 Co-Simulation FMU.
//!
//! Value references:
//! 1 height_m (parameter), 2 mean_inflow_m3s (input),
//! 3 price_usd_mwh (input), 4 power_mw (output),
//! 5 level_fraction (output), 6 ecology_index (output),
//! 7 damage_index (output).

use std::ffi::{c_char, c_void, CStr};

#[derive(Clone, Debug)]
struct Reservoir {
    time_days: f64,
    level_fraction: f64,
    energy_gwh: f64,
    height_m: f64,
    inflow_m3s: f64,
    price_usd_mwh: f64,
    power_mw: f64,
    ecology: f64,
    damage: f64,
}

impl Default for Reservoir {
    fn default() -> Self {
        Self {
            time_days: 0.0, level_fraction: 0.77, energy_gwh: 0.0,
            height_m: 120.0, inflow_m3s: 185.0, price_usd_mwh: 75.0,
            power_mw: 0.0, ecology: 0.68, damage: 0.08,
        }
    }
}

impl Reservoir {
    fn refresh_power(&mut self) {
        let head = (self.height_m * self.level_fraction - 8.0).max(1.0);
        let flow = self.inflow_m3s.clamp(0.0, 320.0);
        self.power_mw = 0.90 * 9.81 * flow * head / 1000.0;
    }
    fn step_days(&mut self, dt_days: f64) {
        let dt = dt_days.clamp(0.0, 366.0);
        self.refresh_power();
        self.energy_gwh += self.power_mw * dt * 24.0 / 1000.0;
        let release = self.inflow_m3s.clamp(0.0, 320.0) + 12.0;
        let delta_mm3 = (self.inflow_m3s - release) * dt * 86_400.0 / 1.0e6;
        self.level_fraction = (self.level_fraction
            + delta_mm3 / 2600.0).clamp(0.02, 1.0);
        self.ecology = (self.ecology
            + dt / 30.0 * 0.02 * (0.68 - self.ecology)).clamp(0.0, 1.5);
        self.damage = (self.damage
            + dt / 365.0 * 0.002).clamp(0.0, 1.0);
        self.time_days += dt;
        self.refresh_power();
    }
}

unsafe fn instance<'a>(ptr: *mut c_void) -> Option<&'a mut Reservoir> {
    if ptr.is_null() { None } else { Some(&mut *(ptr as *mut Reservoir)) }
}

#[no_mangle]
pub extern "C" fn fmi3GetVersion() -> *const c_char {
    b"3.0\0".as_ptr() as *const c_char
}

#[no_mangle]
pub unsafe extern "C" fn fmi3InstantiateCoSimulation(
    _instance_name: *const c_char,
    _instantiation_token: *const c_char,
    _resource_path: *const c_char,
    _visible: bool,
    _logging_on: bool,
    _event_mode_used: bool,
    _early_return_allowed: bool,
    _required_intermediate_variables: *const u32,
    _n_required_intermediate_variables: usize,
    _instance_environment: *mut c_void,
    _log_message: *mut c_void,
    _intermediate_update: *mut c_void,
) -> *mut c_void {
    let mut model = Reservoir::default();
    model.refresh_power();
    Box::into_raw(Box::new(model)) as *mut c_void
}

#[no_mangle]
pub unsafe extern "C" fn fmi3EnterInitializationMode(
    instance_ptr: *mut c_void,
    _tolerance_defined: bool,
    _tolerance: f64,
    start_time: f64,
    _stop_time_defined: bool,
    _stop_time: f64,
) -> i32 {
    match instance(instance_ptr) {
        Some(model) => { model.time_days = start_time; 0 }
        None => 3,
    }
}

#[no_mangle]
pub unsafe extern "C" fn fmi3ExitInitializationMode(
    instance_ptr: *mut c_void,
) -> i32 {
    if instance(instance_ptr).is_some() { 0 } else { 3 }
}

#[no_mangle]
pub unsafe extern "C" fn fmi3SetFloat64(
    instance_ptr: *mut c_void,
    value_references: *const u32,
    n_value_references: usize,
    values: *const f64,
    n_values: usize,
) -> i32 {
    let Some(model) = instance(instance_ptr) else { return 3; };
    if value_references.is_null() || values.is_null() { return 3; }
    let n = n_value_references.min(n_values);
    let refs = std::slice::from_raw_parts(value_references, n);
    let vals = std::slice::from_raw_parts(values, n);
    for (reference, value) in refs.iter().zip(vals) {
        match reference {
            1 => model.height_m = value.clamp(1.0, 400.0),
            2 => model.inflow_m3s = value.clamp(0.0, 5000.0),
            3 => model.price_usd_mwh = value.clamp(-500.0, 5000.0),
            _ => {}
        }
    }
    model.refresh_power();
    0
}

#[no_mangle]
pub unsafe extern "C" fn fmi3GetFloat64(
    instance_ptr: *mut c_void,
    value_references: *const u32,
    n_value_references: usize,
    values: *mut f64,
    n_values: usize,
) -> i32 {
    let Some(model) = instance(instance_ptr) else { return 3; };
    if value_references.is_null() || values.is_null() { return 3; }
    model.refresh_power();
    let n = n_value_references.min(n_values);
    let refs = std::slice::from_raw_parts(value_references, n);
    let vals = std::slice::from_raw_parts_mut(values, n);
    for (reference, value) in refs.iter().zip(vals.iter_mut()) {
        *value = match reference {
            1 => model.height_m,
            2 => model.inflow_m3s,
            3 => model.price_usd_mwh,
            4 => model.power_mw,
            5 => model.level_fraction,
            6 => model.ecology,
            7 => model.damage,
            _ => 0.0,
        };
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn fmi3DoStep(
    instance_ptr: *mut c_void,
    _current_communication_point: f64,
    communication_step_size: f64,
    _no_set_fmu_state_prior_to_current_point: bool,
    event_handling_needed: *mut bool,
    terminate_simulation: *mut bool,
    early_return: *mut bool,
    last_successful_time: *mut f64,
) -> i32 {
    let Some(model) = instance(instance_ptr) else { return 3; };
    // FMI time unit for this generated FMU is days, declared in
    // modelDescription.xml.
    model.step_days(communication_step_size);
    if !event_handling_needed.is_null() { *event_handling_needed = false; }
    if !terminate_simulation.is_null() { *terminate_simulation = false; }
    if !early_return.is_null() { *early_return = false; }
    if !last_successful_time.is_null() {
        *last_successful_time = model.time_days;
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn fmi3GetFMUState(
    instance_ptr: *mut c_void,
    state: *mut *mut c_void,
) -> i32 {
    let Some(model) = instance(instance_ptr) else { return 3; };
    if state.is_null() { return 3; }
    *state = Box::into_raw(Box::new(model.clone())) as *mut c_void;
    0
}

#[no_mangle]
pub unsafe extern "C" fn fmi3SetFMUState(
    instance_ptr: *mut c_void,
    state: *mut c_void,
) -> i32 {
    let Some(model) = instance(instance_ptr) else { return 3; };
    if state.is_null() { return 3; }
    *model = (*(state as *const Reservoir)).clone();
    0
}

#[no_mangle]
pub unsafe extern "C" fn fmi3FreeFMUState(
    _instance_ptr: *mut c_void,
    state: *mut *mut c_void,
) -> i32 {
    if !state.is_null() && !(*state).is_null() {
        drop(Box::from_raw(*state as *mut Reservoir));
        *state = std::ptr::null_mut();
    }
    0
}

#[no_mangle]
pub unsafe extern "C" fn fmi3Terminate(instance_ptr: *mut c_void) -> i32 {
    if instance(instance_ptr).is_some() { 0 } else { 3 }
}

#[no_mangle]
pub unsafe extern "C" fn fmi3FreeInstance(instance_ptr: *mut c_void) {
    if !instance_ptr.is_null() {
        drop(Box::from_raw(instance_ptr as *mut Reservoir));
    }
}

// Keep CStr linked in documentation builds where FFI helpers are
// otherwise unused on some targets.
#[allow(dead_code)]
unsafe fn _token_text(ptr: *const c_char) -> String {
    if ptr.is_null() { String::new() }
    else { CStr::from_ptr(ptr).to_string_lossy().into_owned() }
}
