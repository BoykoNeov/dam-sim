/* Dam core C ABI (native + WASM share these exports) */
#pragma once
#ifdef __cplusplus
extern "C" {
#endif
double* dam_input_ptr(void);
double* dam_output_ptr(void);
void dam_validation(void);
void dam_validation2(void);
void dam_post_validation(void);
void dam_beyond_post_validation(void);
#ifdef __cplusplus
}
#endif
