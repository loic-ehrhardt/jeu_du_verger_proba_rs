//! Reimplementation of `jeu_du_verger_proba` in `Rust` rather
//! than in `Python`.

use std::collections::HashMap;

use num_bigint::BigInt;
use num_rational::BigRational;

/// Represents the state of the game.
#[derive(PartialEq, Eq, Hash, Clone)]
pub struct Orchard {
    /// Number of fruits in each tree.
    pub fruits: Vec<u32>,
    /// Remaining steps for the raven to reach the orchard.
    pub raven: u32,
}

impl Orchard {
    fn pick_from_most_common_fruit(&mut self) {
        if let Some(n) = self.fruits.iter_mut().max() {
            if *n > 0 {
                *n -= 1;
            }
        }
    }
}

/// Computes the exact gain probability recursively, using cache
/// for avoiding recomputing the same states multiple times.
pub struct OrchardSolver {
    /// Number of times a fruit can be picked (from the tree
    /// with maximum number of fruits) when the dice outcome
    /// is "basket".
    pub basket_num_fruits: u32,
    cache: HashMap<Orchard, BigRational>,
}

impl OrchardSolver {
    /// Creates new `OrchardSolver`.
    ///
    /// Initialises an empty cache.
    pub fn new(basket_num_fruits: u32) -> OrchardSolver {
        OrchardSolver {
            basket_num_fruits,
            cache: HashMap::new(),
        }
    }

    /// Computes probability to win the game.
    ///
    /// Updates the internal cache.
    ///
    /// # Arguments
    ///
    /// - `orchard`: Game status for which the probability
    ///   is computed.
    ///
    /// # Example
    ///
    /// ```
    /// use jeu_du_verger_proba_rs::{Orchard, OrchardSolver};
    /// let basket_num_fruits = 1;
    /// let fruits = vec![1, 2, 3, 2];
    /// let raven = 3;
    /// let orchard = Orchard { fruits, raven };
    /// let mut solver = OrchardSolver::new(basket_num_fruits);
    /// let proba = solver.solve(&orchard);
    /// assert_eq!(proba.to_string(), "136849/225000");
    /// ```
    pub fn solve(&mut self, orchard: &Orchard) -> BigRational {
        // Terminal conditions.
        if orchard.raven == 0 {
            // Raven reaches orchard. Lose game.
            return BigRational::from_integer(BigInt::from(0));
        } else if orchard.fruits.iter().all(|n| *n == 0) {
            // No fruits left. Win game.
            return BigRational::from_integer(BigInt::from(1));
        }

        let mut orchard2 = orchard.clone();
        orchard2.fruits.sort_unstable();

        // Early return from cache.
        if let Some(proba) = self.cache.get(&orchard2) {
            return proba.clone();
        }

        // Linear combination of the possible dice outcomes.
        // - Either raven:
        orchard2.raven -= 1;
        let mut proba = self.solve(&orchard2);
        let mut n = BigInt::from(1);
        orchard2.raven += 1;
        // - Either basket:
        if self.basket_num_fruits > 0 {
            let fruits_orig = orchard2.fruits.clone();
            for _ in 0..self.basket_num_fruits {
                orchard2.pick_from_most_common_fruit();
            }
            proba += self.solve(&orchard2);
            orchard2.fruits = fruits_orig;
            n += 1;
        }
        // - Either any leftover fruits:
        for i in 0..orchard2.fruits.len() {
            if orchard2.fruits[i] > 0 {
                orchard2.fruits[i] -= 1;
                proba += self.solve(&orchard2);
                orchard2.fruits[i] += 1;
                n += 1;
            }
        }
        proba /= n;

        // Update cache and return value.
        self.cache.insert(orchard2, proba.clone());
        proba
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check_prob(fruits: Vec<u32>, raven: u32, basket_num_fruits: u32, expect: &str) {
        let mut solver = OrchardSolver::new(basket_num_fruits);
        let orchard = Orchard { fruits, raven };
        let computed = solver.solve(&orchard);
        assert_eq!(computed.to_string(), expect);
    }

    #[test]
    fn lose_game() {
        check_prob(vec![2, 1, 3, 1], 0, 2, "0");
    }

    #[test]
    fn win_game() {
        check_prob(vec![0, 0, 0, 0], 3, 2, "1");
    }

    #[test]
    fn simple_orchards() {
        check_prob(vec![1, 0, 0, 0], 1, 0, "1/2");
        check_prob(vec![1, 0, 0, 0], 1, 1, "2/3");
        check_prob(vec![1, 1, 0, 0], 1, 0, "1/3");
    }

    #[test]
    fn premier_verger() {
        check_prob(
            vec![4, 4, 4, 4],
            6,
            1,
            "158790110629553964611971/206624260800000000000000",
        );
    }

    #[test]
    fn jeu_du_verger() {
        check_prob(
            vec![10, 10, 10, 10],
            9,
            2,
            "10595284893584715037488264068514156177970969647014229623087623/15489107002921234981941411840000000000000000000000000000000000",
        );
    }

    fn check_pick_most_common(before: Vec<u32>, after: Vec<u32>) {
        let mut orchard = Orchard {
            fruits: before,
            raven: 1,
        };
        orchard.pick_from_most_common_fruit();
        assert_eq!(orchard.fruits, after);
    }

    #[test]
    fn pick_from_most_common_fruit() {
        check_pick_most_common(vec![0, 0, 0, 0], vec![0, 0, 0, 0]);
        check_pick_most_common(vec![0, 0, 1, 0], vec![0, 0, 0, 0]);
        check_pick_most_common(vec![3, 3, 1, 1], vec![3, 2, 1, 1]);
        check_pick_most_common(vec![4, 4, 4, 4], vec![4, 4, 4, 3]);
        check_pick_most_common(vec![2, 1, 3, 2], vec![2, 1, 2, 2]);
    }
}
