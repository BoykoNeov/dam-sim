//! Native FMI 3.0 co-simulation master.
//!
//! Scope: imports an FMU zip (stored entries; deflated entries are
//! reported clearly), parses modelDescription.xml variables, loads the
//! platform shared library, and drives the FMI 3 Co-Simulation subset
//! with state rollback and step-doubling communication-step control.

use std::collections::BTreeMap;
use std::ffi::{c_char, c_void, CString};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq)]
pub struct FmiVariable {
    pub name: String,
    pub value_reference: u32,
    pub causality: String,
}

#[derive(Clone, Debug)]
pub struct ModelDescription {
    pub fmi_version: String,
    pub model_name: String,
    pub instantiation_token: String,
    pub variables: Vec<FmiVariable>,
}

fn attribute(xml: &str, name: &str) -> Option<String> {
    let pattern = format!("{}=\"", name);
    let start = xml.find(&pattern)? + pattern.len();
    let end = xml[start..].find('"')? + start;
    Some(xml[start..end].to_string())
}

pub fn parse_model_description(xml: &str) -> Result<ModelDescription, String> {
    let fmi_version = attribute(xml, "fmiVersion")
        .ok_or("modelDescription.xml has no fmiVersion")?;
    if !fmi_version.starts_with("3.") {
        return Err(format!("unsupported FMI version {fmi_version}; master implements FMI 3 Co-Simulation"));
    }
    let model_name = attribute(xml, "modelName")
        .unwrap_or_else(|| "DamReservoir".to_string());
    let instantiation_token = attribute(xml, "instantiationToken")
        .unwrap_or_default();
    let mut variables = Vec::new();
    for chunk in xml.split("<Float64").skip(1) {
        let tag = chunk.split('>').next().unwrap_or("");
        if let (Some(name), Some(reference)) = (
            attribute(tag, "name"),
            attribute(tag, "valueReference"),
        ) {
            variables.push(FmiVariable {
                name,
                value_reference: reference.parse().unwrap_or(0),
                causality: attribute(tag, "causality")
                    .unwrap_or_else(|| "local".to_string()),
            });
        }
    }
    if variables.is_empty() {
        return Err("modelDescription.xml declares no Float64 variables".into());
    }
    Ok(ModelDescription {
        fmi_version, model_name, instantiation_token, variables,
    })
}

/// Read stored (uncompressed) entries from an FMU zip.  Generated FMUs
/// from scripts/package-fmu.py use stored entries so the master needs
/// no compression dependency.  Deflated third-party FMUs fail with a
/// precise message rather than being silently misread.
pub fn read_fmu_zip(path: &Path)
    -> Result<BTreeMap<String, Vec<u8>>, String>
{
    let bytes = std::fs::read(path)
        .map_err(|e| format!("cannot read FMU {}: {e}", path.display()))?;
    let mut entries = BTreeMap::new();
    let mut offset = 0usize;
    while offset + 30 <= bytes.len() {
        if &bytes[offset..offset + 4] != b"PK\x03\x04" { break; }
        let method = u16::from_le_bytes([
            bytes[offset + 8], bytes[offset + 9]]);
        let compressed_size = u32::from_le_bytes([
            bytes[offset + 18], bytes[offset + 19],
            bytes[offset + 20], bytes[offset + 21]]) as usize;
        let name_len = u16::from_le_bytes([
            bytes[offset + 26], bytes[offset + 27]]) as usize;
        let extra_len = u16::from_le_bytes([
            bytes[offset + 28], bytes[offset + 29]]) as usize;
        let name_start = offset + 30;
        let data_start = name_start + name_len + extra_len;
        let data_end = data_start + compressed_size;
        if data_end > bytes.len() {
            return Err("truncated FMU zip entry".into());
        }
        let name = String::from_utf8_lossy(
            &bytes[name_start..name_start + name_len]).into_owned();
        if method != 0 {
            return Err(format!(
                "FMU entry {name} uses compression method {method}; this master currently imports stored-entry FMUs (repackage with scripts/package-fmu.py or unzip and use --library)"));
        }
        entries.insert(name, bytes[data_start..data_end].to_vec());
        offset = data_end;
    }
    if entries.is_empty() {
        return Err("no stored entries found in FMU zip".into());
    }
    Ok(entries)
}

#[cfg(unix)]
mod loader {
    use std::ffi::{c_char, c_void, CString};
    use std::path::Path;
    extern "C" {
        fn dlopen(filename: *const c_char, flag: i32) -> *mut c_void;
        fn dlsym(handle: *mut c_void, symbol: *const c_char) -> *mut c_void;
        fn dlclose(handle: *mut c_void) -> i32;
        fn dlerror() -> *mut c_char;
    }
    pub struct Library(pub *mut c_void);
    impl Library {
        pub fn open(path: &Path) -> Result<Self, String> {
            let c_path = CString::new(path.to_string_lossy().as_bytes())
                .map_err(|_| "library path contains NUL".to_string())?;
            let handle = unsafe { dlopen(c_path.as_ptr(), 2) }; // RTLD_NOW
            if handle.is_null() {
                let message = unsafe {
                    let ptr = dlerror();
                    if ptr.is_null() { "unknown dlopen error".to_string() }
                    else {
                        std::ffi::CStr::from_ptr(ptr)
                            .to_string_lossy().into_owned()
                    }
                };
                return Err(format!("dlopen {} failed: {message}", path.display()));
            }
            Ok(Self(handle))
        }
        pub unsafe fn symbol<T>(&self, name: &str) -> Result<T, String> {
            let c_name = CString::new(name).unwrap();
            let ptr = dlsym(self.0, c_name.as_ptr());
            if ptr.is_null() {
                return Err(format!("FMU library has no symbol {name}"));
            }
            Ok(std::mem::transmute_copy(&ptr))
        }
    }
    impl Drop for Library {
        fn drop(&mut self) {
            if !self.0.is_null() { unsafe { dlclose(self.0); } }
        }
    }
}

#[cfg(windows)]
mod loader {
    use std::ffi::{c_char, c_void, CString};
    use std::path::Path;
    extern "system" {
        fn LoadLibraryA(filename: *const c_char) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const c_char)
            -> *mut c_void;
        fn FreeLibrary(module: *mut c_void) -> i32;
    }
    pub struct Library(pub *mut c_void);
    impl Library {
        pub fn open(path: &Path) -> Result<Self, String> {
            let c_path = CString::new(path.to_string_lossy().as_bytes())
                .map_err(|_| "library path contains NUL".to_string())?;
            let handle = unsafe { LoadLibraryA(c_path.as_ptr()) };
            if handle.is_null() {
                return Err(format!("LoadLibrary {} failed", path.display()));
            }
            Ok(Self(handle))
        }
        pub unsafe fn symbol<T>(&self, name: &str) -> Result<T, String> {
            let c_name = CString::new(name).unwrap();
            let ptr = GetProcAddress(self.0, c_name.as_ptr());
            if ptr.is_null() {
                return Err(format!("FMU library has no symbol {name}"));
            }
            Ok(std::mem::transmute_copy(&ptr))
        }
    }
    impl Drop for Library {
        fn drop(&mut self) {
            if !self.0.is_null() { unsafe { FreeLibrary(self.0); } }
        }
    }
}

type Instantiate = unsafe extern "C" fn(
    *const c_char, *const c_char, *const c_char, bool, bool, bool, bool,
    *const u32, usize, *mut c_void, *mut c_void, *mut c_void,
) -> *mut c_void;
type EnterInit = unsafe extern "C" fn(
    *mut c_void, bool, f64, f64, bool, f64) -> i32;
type SimpleStatus = unsafe extern "C" fn(*mut c_void) -> i32;
type SetFloat64 = unsafe extern "C" fn(
    *mut c_void, *const u32, usize, *const f64, usize) -> i32;
type GetFloat64 = unsafe extern "C" fn(
    *mut c_void, *const u32, usize, *mut f64, usize) -> i32;
type DoStep = unsafe extern "C" fn(
    *mut c_void, f64, f64, bool,
    *mut bool, *mut bool, *mut bool, *mut f64) -> i32;
type GetState = unsafe extern "C" fn(*mut c_void, *mut *mut c_void) -> i32;
type SetState = unsafe extern "C" fn(*mut c_void, *mut c_void) -> i32;
type FreeState = unsafe extern "C" fn(
    *mut c_void, *mut *mut c_void) -> i32;
type FreeInstance = unsafe extern "C" fn(*mut c_void);

pub struct FmuMaster {
    pub description: ModelDescription,
    _library: loader::Library,
    _temp_dir: Option<PathBuf>,
    instance: *mut c_void,
    set_float64: SetFloat64,
    get_float64: GetFloat64,
    do_step: DoStep,
    get_state: GetState,
    set_state: SetState,
    free_state: FreeState,
    terminate: SimpleStatus,
    free_instance: FreeInstance,
    pub time_days: f64,
}

fn platform_library_name(model_name: &str) -> Vec<String> {
    #[cfg(target_os = "windows")]
    { vec![format!("binaries/x86_64-windows/{model_name}.dll"),
           format!("binaries/win64/{model_name}.dll")] }
    #[cfg(target_os = "macos")]
    { vec![format!("binaries/aarch64-darwin/lib{model_name}.dylib"),
           format!("binaries/x86_64-darwin/lib{model_name}.dylib"),
           format!("binaries/darwin64/lib{model_name}.dylib")] }
    #[cfg(all(unix, not(target_os = "macos")))]
    { vec![format!("binaries/x86_64-linux/lib{model_name}.so"),
           format!("binaries/linux64/lib{model_name}.so")] }
}

impl FmuMaster {
    pub fn load_fmu(path: &Path) -> Result<Self, String> {
        let entries = read_fmu_zip(path)?;
        let xml_bytes = entries.get("modelDescription.xml")
            .ok_or("FMU has no modelDescription.xml")?;
        let xml = String::from_utf8_lossy(xml_bytes);
        let description = parse_model_description(&xml)?;
        let library_entry = platform_library_name(&description.model_name)
            .into_iter().find(|name| entries.contains_key(name))
            .ok_or_else(|| format!(
                "FMU has no shared library for this platform; entries: {}",
                entries.keys().cloned().collect::<Vec<_>>().join(", ")))?;
        let temp_dir = std::env::temp_dir().join(format!(
            "dam-fmi-{}-{}", std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos()).unwrap_or(0)));
        std::fs::create_dir_all(&temp_dir)
            .map_err(|e| format!("cannot create temp dir: {e}"))?;
        let library_path = temp_dir.join(
            Path::new(&library_entry).file_name()
                .unwrap_or_default());
        std::fs::write(&library_path, &entries[&library_entry])
            .map_err(|e| format!("cannot extract FMU library: {e}"))?;
        Self::load_library(&library_path, description, Some(temp_dir))
    }

    pub fn load_library(
        path: &Path, description: ModelDescription,
        temp_dir: Option<PathBuf>,
    ) -> Result<Self, String> {
        let library = loader::Library::open(path)?;
        unsafe {
            let instantiate: Instantiate =
                library.symbol("fmi3InstantiateCoSimulation")?;
            let enter_init: EnterInit =
                library.symbol("fmi3EnterInitializationMode")?;
            let exit_init: SimpleStatus =
                library.symbol("fmi3ExitInitializationMode")?;
            let set_float64: SetFloat64 =
                library.symbol("fmi3SetFloat64")?;
            let get_float64: GetFloat64 =
                library.symbol("fmi3GetFloat64")?;
            let do_step: DoStep = library.symbol("fmi3DoStep")?;
            let get_state: GetState =
                library.symbol("fmi3GetFMUState")?;
            let set_state: SetState =
                library.symbol("fmi3SetFMUState")?;
            let free_state: FreeState =
                library.symbol("fmi3FreeFMUState")?;
            let terminate: SimpleStatus =
                library.symbol("fmi3Terminate")?;
            let free_instance: FreeInstance =
                library.symbol("fmi3FreeInstance")?;
            let name = CString::new(description.model_name.clone()).unwrap();
            let token = CString::new(
                description.instantiation_token.clone()).unwrap();
            let instance = instantiate(
                name.as_ptr(), token.as_ptr(), std::ptr::null(),
                false, false, false, false,
                std::ptr::null(), 0,
                std::ptr::null_mut(), std::ptr::null_mut(),
                std::ptr::null_mut());
            if instance.is_null() {
                return Err("fmi3InstantiateCoSimulation returned null".into());
            }
            if enter_init(instance, false, 0.0, 0.0, false, 0.0) > 1
                || exit_init(instance) > 1 {
                free_instance(instance);
                return Err("FMU initialization failed".into());
            }
            Ok(Self {
                description, _library: library, _temp_dir: temp_dir,
                instance, set_float64, get_float64, do_step,
                get_state, set_state, free_state, terminate,
                free_instance, time_days: 0.0,
            })
        }
    }

    pub fn set(&mut self, values: &[(u32, f64)]) -> Result<(), String> {
        let refs: Vec<u32> = values.iter().map(|v| v.0).collect();
        let vals: Vec<f64> = values.iter().map(|v| v.1).collect();
        let status = unsafe { (self.set_float64)(
            self.instance, refs.as_ptr(), refs.len(),
            vals.as_ptr(), vals.len()) };
        if status > 1 { Err(format!("fmi3SetFloat64 status {status}")) }
        else { Ok(()) }
    }

    pub fn get(&mut self, references: &[u32]) -> Result<Vec<f64>, String> {
        let mut values = vec![0.0; references.len()];
        let status = unsafe { (self.get_float64)(
            self.instance, references.as_ptr(), references.len(),
            values.as_mut_ptr(), values.len()) };
        if status > 1 { Err(format!("fmi3GetFloat64 status {status}")) }
        else { Ok(values) }
    }

    fn save_state(&mut self) -> Result<*mut c_void, String> {
        let mut state = std::ptr::null_mut();
        let status = unsafe { (self.get_state)(self.instance, &mut state) };
        if status > 1 || state.is_null() {
            Err(format!("fmi3GetFMUState status {status}"))
        } else { Ok(state) }
    }

    fn restore_state(&mut self, state: *mut c_void) -> Result<(), String> {
        let status = unsafe { (self.set_state)(self.instance, state) };
        if status > 1 { Err(format!("fmi3SetFMUState status {status}")) }
        else { Ok(()) }
    }

    fn free_saved_state(&mut self, mut state: *mut c_void) {
        unsafe { (self.free_state)(self.instance, &mut state); }
    }

    pub fn step(&mut self, dt_days: f64) -> Result<(), String> {
        let mut event = false;
        let mut terminate = false;
        let mut early = false;
        let mut last = self.time_days;
        let status = unsafe { (self.do_step)(
            self.instance, self.time_days, dt_days, false,
            &mut event, &mut terminate, &mut early, &mut last) };
        if status > 1 {
            return Err(format!("fmi3DoStep status {status}"));
        }
        self.time_days = last;
        Ok(())
    }

    /// Step-doubling error control with rollback: one full step is
    /// compared with two half steps from the same saved state.  The
    /// half-step result is accepted; the returned error is the max
    /// relative output difference.
    pub fn adaptive_step(
        &mut self, dt_days: f64, output_references: &[u32],
    ) -> Result<f64, String> {
        let saved = self.save_state()?;
        let start_time = self.time_days;
        let result = (|| {
            self.step(dt_days)?;
            let full = self.get(output_references)?;
            self.restore_state(saved)?;
            self.time_days = start_time;
            self.step(dt_days / 2.0)?;
            self.step(dt_days / 2.0)?;
            let half = self.get(output_references)?;
            Ok(full.iter().zip(&half).map(|(a, b)|
                (a - b).abs() / a.abs().max(b.abs()).max(1e-9))
                .fold(0.0f64, f64::max))
        })();
        self.free_saved_state(saved);
        result
    }
}

impl Drop for FmuMaster {
    fn drop(&mut self) {
        if !self.instance.is_null() {
            unsafe {
                (self.terminate)(self.instance);
                (self.free_instance)(self.instance);
            }
            self.instance = std::ptr::null_mut();
        }
        if let Some(dir) = &self._temp_dir {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_fmi3_description() {
        let xml = r#"<fmiModelDescription fmiVersion="3.0" modelName="DamReservoir" instantiationToken="abc">
        <ModelVariables>
        <Float64 name="height_m" valueReference="1" causality="parameter"/>
        <Float64 name="power_mw" valueReference="4" causality="output"/>
        </ModelVariables></fmiModelDescription>"#;
        let description = parse_model_description(xml).unwrap();
        assert_eq!(description.variables.len(), 2);
        assert_eq!(description.variables[1].value_reference, 4);
    }

    #[test]
    fn rejects_fmi2_description() {
        let xml = r#"<fmiModelDescription fmiVersion="2.0" modelName="X">
        <Float64 name="x" valueReference="1"/></fmiModelDescription>"#;
        assert!(parse_model_description(xml).is_err());
    }
}
