use etheris_core::{format_balance_report, run_full_balance_simulation};

fn main() {
    let report = run_full_balance_simulation();
    println!("{}", format_balance_report(&report));
}
