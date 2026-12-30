use dam_fmi::FmuMaster;
use std::path::PathBuf;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: dam-fmi <model.fmu> [months] [inflow_m3s] [price_usd_mwh]");
        std::process::exit(2);
    }
    let months: usize = args.get(2).and_then(|v| v.parse().ok()).unwrap_or(12);
    let inflow: f64 = args.get(3).and_then(|v| v.parse().ok()).unwrap_or(185.0);
    let price: f64 = args.get(4).and_then(|v| v.parse().ok()).unwrap_or(75.0);
    let mut master = FmuMaster::load_fmu(&PathBuf::from(&args[1]))
        .unwrap_or_else(|e| { eprintln!("error: {e}"); std::process::exit(1); });
    master.set(&[(2, inflow), (3, price)]).unwrap();
    println!("month,power_mw,level_fraction,ecology,damage,step_error");
    for month in 0..months {
        let error = master.adaptive_step(30.0, &[4, 5, 6, 7]).unwrap();
        let out = master.get(&[4, 5, 6, 7]).unwrap();
        println!("{},{:.3},{:.5},{:.4},{:.4},{:.3e}",
                 month + 1, out[0], out[1], out[2], out[3], error);
    }
}
