# R example via reticulate + Python wasmtime.
# install.packages("reticulate"); reticulate::py_install("wasmtime")
library(reticulate)
py_run_file("sdk/examples/python_wasmtime.py")
