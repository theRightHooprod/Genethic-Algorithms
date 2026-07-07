use rand::{Rng, RngExt};
use std::fs::OpenOptions;
use std::io::{BufWriter, Write};
use std::thread;
use std::time::Duration;

fn cal_y_anfis(x: &f64, variables: &Vec<u8>) -> f64 {
    if variables.len() < 7 {
        return 0.0;
    }

    let mean1 = variables[0] as f64;
    let mut sigma1 = variables[1] as f64;
    let z1 = variables[2] as f64;

    let mean2 = variables[3] as f64;
    let mut sigma2 = variables[4] as f64;
    let z2 = variables[5] as f64;

    let scale = variables[6] as f64;

    if sigma1 == 0.0 {
        sigma1 = 1.0;
    }
    if sigma2 == 0.0 {
        sigma2 = 1.0;
    }

    let w1 = (-(x - mean1).powi(2) / (2.0 * sigma1.powi(2))).exp();
    let w2 = (-(x - mean2).powi(2) / (2.0 * sigma2.powi(2))).exp();

    let sum_w = w1 + w2;
    if sum_w == 0.0 {
        return 0.0;
    }
    let nw1 = w1 / sum_w;
    let nw2 = w2 / sum_w;

    let y = (nw1 * z1) + (nw2 * z2);
    y * scale
}

fn cal_target_y(x: &f64) -> f64 {
    cal_y(x, &vec![8, 25, 4, 45, 10, 17, 35])
}

fn cal_y(x: &f64, variables: &Vec<u8>) -> f64 {
    if variables.len() < 7 {
        return 0.0;
    }

    let a = variables[0] as f64;
    let b = variables[1] as f64;
    let c = variables[2] as f64;
    let d = variables[3] as f64;
    let e = variables[4] as f64;
    let f = variables[5] as f64;
    let g = variables[6] as f64;

    let c = if c == 0.0 { 1.0 } else { c };
    let e = if e == 0.0 { 1.0 } else { e };

    a * (b * (x / c).sin() + d * (x / e).cos()) + f * (*x) - g
}

#[derive(Clone, Debug)]
struct Individual {
    genes: Vec<u8>,
    fitness: f64,
}

impl Individual {
    fn new_random() -> Self {
        let mut rng = rand::rng();
        let genes = vec![
            rng.random_range(1..=255),
            rng.random_range(1..=255),
            rng.random_range(1..=255),
            rng.random_range(1..=255),
            rng.random_range(1..=255),
            rng.random_range(1..=255),
            rng.random_range(1..=255),
        ];

        let mut ind = Individual {
            genes,
            fitness: 0.0,
        };
        ind.calc_fitness();
        ind
    }

    fn calc_fitness(&mut self) {
        let max_gen = *self.genes.iter().max().unwrap_or(&1) as f64;
        let safe_max = if max_gen == 0.0 { 1.0 } else { max_gen };

        let after_weight_gens: Vec<u8> = self
            .genes
            .iter()
            .map(|&g| {
                let ratio = (g as f64) / safe_max;
                let value = (ratio * 255.0).round() as u8;
                if value == 0 { 1 } else { value }
            })
            .collect();

        let mut error: f64 = 0.0;
        for i in 1..1000 {
            let x = (i as f64) / 10.0;
            let y_target = cal_target_y(&x);
            let y = cal_y_anfis(&x, &after_weight_gens);
            error += (y_target - y).abs();
        }
        self.fitness = error;
    }

    fn mutate(&mut self, rate: f64) {
        let mut rng = rand::rng();
        for byte in self.genes.iter_mut() {
            for bit_pos in 0..8 {
                if rng.random_bool(rate) {
                    *byte ^= 1 << bit_pos;
                }
            }
        }
        self.calc_fitness();
    }

    fn crossover(&self, other: &Self) -> (Self, Self) {
        let mut rng = rand::rng();
        let cut_point = rng.random_range(0..=55);

        let mut p1_buf = [0u8; 8];
        let mut p2_buf = [0u8; 8];

        p1_buf[..7].copy_from_slice(&self.genes[..7]);
        p2_buf[..7].copy_from_slice(&other.genes[..7]);

        let p1 = u64::from_le_bytes(p1_buf);
        let p2 = u64::from_le_bytes(p2_buf);

        let mask = (1u64 << cut_point) - 1;
        let c1 = (p1 & mask) | (p2 & !mask);
        let c2 = (p2 & mask) | (p1 & !mask);

        let c1_genes = c1.to_le_bytes()[..7].to_vec();
        let c2_genes = c2.to_le_bytes()[..7].to_vec();

        let mut child = Individual {
            genes: c1_genes,
            fitness: 0.0,
        };
        let mut child2 = Individual {
            genes: c2_genes,
            fitness: 0.0,
        };

        child.calc_fitness();
        child2.calc_fitness();
        (child, child2)
    }
}

fn main() {
    let elitism = true;
    let pop_size = 100;
    let mutation_rate = 0.05;
    let max_generations = 50;
    let mut rng = rand::rng();

    let mut population: Vec<Individual> = (0..pop_size).map(|_| Individual::new_random()).collect();
    output_target_curve();

    // EVOLUTION LOOP START
    for i in 0..max_generations {
        let mut next_generation = Vec::with_capacity(pop_size);

        population.sort_by(|a, b| a.fitness.partial_cmp(&b.fitness).unwrap());

        if elitism {
            next_generation.push(population[0].clone());
        }

        let mut fathers = Vec::with_capacity(pop_size / 2);
        let mut mothers = Vec::with_capacity(pop_size / 2);
        for _ in 0..pop_size / 2 {
            fathers.push(tournament_select(&population, &mut rng));
            mothers.push(tournament_select(&population, &mut rng));
        }

        while next_generation.len() < pop_size {
            let parent1 = tournament_select(&fathers, &mut rng);
            let parent2 = tournament_select(&mothers, &mut rng);
            let (child1, child2) = parent1.crossover(&parent2);

            next_generation.push(child1);
            if next_generation.len() < pop_size {
                next_generation.push(child2);
            }
        }

        for ind in next_generation.iter_mut() {
            if rng.random_bool(0.2) {
                ind.mutate(mutation_rate);
            }
        }

        next_generation.sort_by(|a, b| a.fitness.partial_cmp(&b.fitness).unwrap());

        // Output best individual of this generation to plot
        let best_of_gen = &next_generation[0];
        output_curve_anfis("result_curve", &best_of_gen.genes);
        output_generation(i as f64, best_of_gen.fitness);

        population = next_generation;
        thread::sleep(Duration::from_millis(30));
    }
    // EVOLUTION LOOP END

    population.sort_by(|a, b| a.fitness.partial_cmp(&b.fitness).unwrap());
    let best_child = &population[0];

    println!("Target configuration complete.");
    println!("Final best child genes: {:?}", best_child.genes);
    println!("Final lowest error: {}", best_child.fitness);
}

fn tournament_select(pop: &[Individual], rng: &mut impl Rng) -> Individual {
    let mut best = &pop[rng.random_range(0..pop.len())];
    for _ in 0..3 {
        let contender = &pop[rng.random_range(0..pop.len())];
        if contender.fitness < best.fitness {
            best = contender;
        }
    }
    best.clone()
}

fn output_target_curve() {
    let file_path = "target_curve.csv";
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(file_path)
        .unwrap();
    let mut writer = BufWriter::new(file);

    for i in 1..1000 {
        let x = (i as f64) / 10.0;
        let y = cal_target_y(&x);
        writeln!(writer, "{},{}", x, y).unwrap();
    }
}

fn output_curve_anfis(file_name: &str, variables: &Vec<u8>) {
    let file_path = format!("{}.csv", file_name);
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(file_path)
        .unwrap();
    let mut writer = BufWriter::new(file);

    let max_gen = *variables.iter().max().unwrap_or(&1) as f64;
    let safe_max = if max_gen == 0.0 { 1.0 } else { max_gen };
    let normalized_genes: Vec<u8> = variables
        .iter()
        .map(|&g| {
            let ratio = (g as f64) / safe_max;
            let value = (ratio * 255.0).round() as u8;
            if value == 0 { 1 } else { value }
        })
        .collect();

    for i in 1..1000 {
        let x = (i as f64) / 10.0;
        let y = cal_y_anfis(&x, &normalized_genes);
        writeln!(writer, "{},{}", x, y).unwrap();
    }
}

fn output_generation(gen_i: f64, gen_val: f64) {
    let file_path = "generation_iteration.csv";
    let file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(file_path)
        .unwrap();
    let mut writer = BufWriter::new(file);
    writeln!(writer, "{},{}", gen_i, gen_val).unwrap();
}
