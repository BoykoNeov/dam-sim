use dam_core::*;
fn main() {
    let g = glen_canyon();
    println!("glen model {:.2} TWh vs avg {:.1} error {:.1}%",
        g.model_twh, g.avg_twh, g.error_pct);
}
