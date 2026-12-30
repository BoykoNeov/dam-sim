"""Call the credibility exports from Python via wasmtime.

Install: pip install wasmtime
Build first: ./scripts/build-web.sh
"""
import json
import struct
from pathlib import Path

from wasmtime import Engine, Module, Store, Instance

root = Path(__file__).resolve().parents[2]
engine = Engine()
module = Module.from_file(engine, root / "web/pkg/dam_core.wasm")
store = Store(engine)
instance = Instance(store, module, [])
exports = instance.exports(store)
memory = exports["memory"]
input_ptr = exports["dam_input_ptr"](store)
output_ptr = exports["dam_output_ptr"](store)

def write_input(index, value):
    memory.write(store, struct.pack("<d", value),
                 input_ptr + index * 8)

def read_output(index):
    raw = memory.read(store, output_ptr + index * 8,
                      output_ptr + index * 8 + 8)
    return struct.unpack("<d", raw)[0]

def read_bytes(start, length):
    chars = []
    for i in range(length):
        chars.append(int(read_output(start + i)))
    return bytes(chars).decode("utf-8")

write_input(1233, 20)  # power-output passport
exports["dam_credibility_passport"](store)
length = int(read_output(128))
print(json.loads(read_bytes(300, length)))

exports["dam_dimensional_safety"](store)
print("power MW", read_output(122), "schema fields", read_output(126))
