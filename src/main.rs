use jeu_du_verger_proba_rs::{Orchard, OrchardSolver};

use num_traits::cast::ToPrimitive;

fn main() {
    println!("Jeu du Verger");
    let orchard = Orchard { fruits: vec![10, 10, 10, 10], raven: 9};
    let proba = OrchardSolver::new(2).solve(&orchard);
    println!("{}", proba);
    println!("{}", proba.to_f64().unwrap());

    println!("Premier Verger");
    let orchard = Orchard { fruits: vec![4, 4, 4, 4], raven: 6};
    let proba = OrchardSolver::new(1).solve(&orchard);
    println!("{}", proba);
    println!("{}", proba.to_f64().unwrap());
}
