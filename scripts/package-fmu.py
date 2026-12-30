#!/usr/bin/env python3
"""Package the generated DamReservoir FMU (stored zip entries)."""
import pathlib
import platform
import sys
import zipfile

root = pathlib.Path(__file__).resolve().parent.parent
system = platform.system()
machine = platform.machine().lower()
if system == "Windows":
    library = root / "target/release/dam_fmu.dll"
    entry = "binaries/x86_64-windows/DamReservoir.dll"
elif system == "Darwin":
    library = root / "target/release/libdam_fmu.dylib"
    arch = "aarch64" if machine in ("arm64", "aarch64") else "x86_64"
    entry = f"binaries/{arch}-darwin/libDamReservoir.dylib"
else:
    library = root / "target/release/libdam_fmu.so"
    entry = "binaries/x86_64-linux/libDamReservoir.so"

if not library.exists():
    raise SystemExit(f"missing {library}; run cargo build --release -p dam-fmu first")

xml = """<?xml version="1.0" encoding="UTF-8"?>
<fmiModelDescription fmiVersion="3.0" modelName="DamReservoir"
  instantiationToken="dam-reservoir-v1.4.0" author="Dam Simulator"
  description="Generated reservoir co-simulation FMU; time unit is days">
  <CoSimulation modelIdentifier="DamReservoir"
    canHandleVariableCommunicationStepSize="true"
    canInterpolateInputs="false" maxOutputDerivativeOrder="0"
    canGetAndSetFMUState="true" canSerializeFMUState="false"/>
  <UnitDefinitions>
    <Unit name="day"><BaseUnit s="86400"/></Unit>
    <Unit name="MW"><BaseUnit kg="1" m="2" s="-3" factor="1000000"/></Unit>
  </UnitDefinitions>
  <ModelVariables>
    <Float64 name="height_m" valueReference="1" causality="parameter" variability="fixed" start="120"/>
    <Float64 name="mean_inflow_m3s" valueReference="2" causality="input" start="185"/>
    <Float64 name="price_usd_mwh" valueReference="3" causality="input" start="75"/>
    <Float64 name="power_mw" valueReference="4" causality="output"/>
    <Float64 name="level_fraction" valueReference="5" causality="output"/>
    <Float64 name="ecology_index" valueReference="6" causality="output"/>
    <Float64 name="damage_index" valueReference="7" causality="output"/>
  </ModelVariables>
  <ModelStructure>
    <Output valueReference="4"><Dependency valueReference="1"/><Dependency valueReference="2"/></Output>
    <Output valueReference="5"><Dependency valueReference="2"/></Output>
    <Output valueReference="6"/>
    <Output valueReference="7"/>
  </ModelStructure>
</fmiModelDescription>
"""
output = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else root / "dist/DamReservoir.fmu"
output.parent.mkdir(parents=True, exist_ok=True)
with zipfile.ZipFile(output, "w", compression=zipfile.ZIP_STORED) as archive:
    archive.writestr("modelDescription.xml", xml)
    archive.write(library, entry)
print(f"packaged {output} ({output.stat().st_size} bytes, {entry})")
