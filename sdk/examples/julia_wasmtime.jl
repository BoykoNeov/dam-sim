# Julia sketch via Wasmtime.jl. API details vary by package version;
# the stable contract is the f64 buffer ABI in sdk/abi-schema.json.
# using Pkg; Pkg.add("Wasmtime")
using Wasmtime

engine = Engine()
mod = Module(engine, read("web/pkg/dam_core.wasm"))
store = Store(engine)
instance = Instance(store, mod)
# Resolve dam_input_ptr/dam_output_ptr, write f64 inputs at
# index*8 bytes, call dam_credibility_passport, then read the
# JSON byte length at output[128] and bytes from output[300].
println("DamSim WASM module loaded; see sdk/abi-schema.json")
