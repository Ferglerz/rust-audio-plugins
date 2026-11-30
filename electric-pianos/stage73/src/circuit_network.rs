//! Linear trapezoidal circuit solver. Eliminate the internal nodes when a pot
//! moves. The audio loop then advances only reactive-element histories.
#[derive(Clone, Copy, Default)]
struct Branch {
    a: usize,
    b: usize,
    conductance: f64,
}

pub(super) struct Network<const N: usize, const S: usize> {
    // Index zero is ground. Other numbers match the construction below.
    g: [[f64; N]; N],
    capacitors: [Branch; S],
    count: usize,
    coil_node: usize,
    coil_admittance: f64,
    coil_z: f64,
    rate: f64,
}

#[derive(Clone, Copy)]
pub(super) struct Readout<const S: usize, const I: usize> {
    weights: [f64; S],
    pub direct: [f64; I],
}

#[derive(Clone)]
pub(super) struct Filter<const S: usize, const I: usize = 1, const O: usize = 1> {
    history: [f64; S],
    response: [[f64; S]; S],
    drive: [[f64; I]; S],
    pub readouts: [Readout<S, I>; O],
}

fn dot<const N: usize>(a: &[f64; N], b: &[f64; N]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

// Independent sums let the compiler vectorize the larger live J1 state.
fn parallel_dot<const N: usize>(a: &[f64; N], b: &[f64; N]) -> f64 {
    let (a4, tail_a) = a.as_chunks::<4>();
    let (b4, tail_b) = b.as_chunks::<4>();
    let mut sums = [0.; 4];
    for (a, b) in a4.iter().zip(b4) {
        for k in 0..4 {
            sums[k] += a[k] * b[k];
        }
    }
    sums.iter().sum::<f64>() + tail_a.iter().zip(tail_b).map(|(a, b)| a * b).sum::<f64>()
}

fn row_times_matrix<const N: usize, const M: usize>(
    row: &[f64; N],
    matrix: &[[f64; M]; N],
) -> [f64; M] {
    let mut result = [0.; M];
    for (&weight, source) in row.iter().zip(matrix) {
        for (sum, value) in result.iter_mut().zip(source) {
            *sum += weight * value;
        }
    }
    result
}

impl<const S: usize, const I: usize, const O: usize> Filter<S, I, O> {
    pub fn empty() -> Self {
        Self {
            history: [0.; S],
            response: [[0.; S]; S],
            drive: [[0.; I]; S],
            readouts: [Readout {
                weights: [0.; S],
                direct: [0.; I],
            }; O],
        }
    }

    pub fn clear(&mut self) {
        self.history.fill(0.0);
    }

    pub fn open_voltage(&self, port: usize, emf: f64) -> f64 {
        let read = &self.readouts[port];
        read.direct[0] * emf + dot(&read.weights, &self.history)
    }

    pub fn voltage(&self, port: usize, inputs: &[f64; I]) -> f64 {
        let read = &self.readouts[port];
        parallel_dot(&read.direct, inputs) + parallel_dot(&read.weights, &self.history)
    }

    pub fn advance(&mut self, inputs: &[f64; I]) {
        self.history = std::array::from_fn(|i| {
            parallel_dot(&self.drive[i], inputs) + parallel_dot(&self.response[i], &self.history)
        });
    }

    /// Hold all inputs for three fine steps and read the middle step.
    pub fn fold_three_steps(&mut self) {
        let a = &self.response;
        let a2 = a.map(|row| row_times_matrix(&row, a));
        let a3 = a2.map(|row| row_times_matrix(&row, a));
        for read in &mut self.readouts {
            let c = read.weights;
            for (weight, drive) in c.iter().zip(&self.drive) {
                for (out, b) in read.direct.iter_mut().zip(drive) {
                    *out += weight * b;
                }
            }
            read.weights = row_times_matrix(&c, a);
        }
        let b = self.drive;
        for i in 0..S {
            for (k, drive) in self.drive[i].iter_mut().enumerate() {
                *drive += (0..S).map(|j| (a[i][j] + a2[i][j]) * b[j][k]).sum::<f64>();
            }
        }
        self.response = a3;
    }
}

impl<const S: usize> Filter<S, 4, 5> {
    /// Compose three fine steps while exposing each step's three termination
    /// currents independently. With x' = A x + B u, the last history is
    /// A³x + A²B u0 + AB u1 + B u2. The EMF is held over the three steps.
    /// Read all three resistor drops at each step and both J1 pins at the middle.
    /// Updating the coefficients leaves the live capacitor histories in place.
    pub fn fold_j1_steps(&self, folded: &mut Filter<S, 10, 11>) {
        let a = &self.response;
        let a2 = a.map(|row| row_times_matrix(&row, a));
        folded.response = a2.map(|row| row_times_matrix(&row, a));
        let ab = a.map(|row| row_times_matrix(&row, &self.drive));
        let a2b = a2.map(|row| row_times_matrix(&row, &self.drive));
        for (i, drive) in folded.drive.iter_mut().enumerate() {
            drive[0] = a2b[i][0] + ab[i][0] + self.drive[i][0];
            drive[1..4].copy_from_slice(&a2b[i][1..]);
            drive[4..7].copy_from_slice(&ab[i][1..]);
            drive[7..10].copy_from_slice(&self.drive[i][1..]);
        }

        for (i, read) in folded.readouts.iter_mut().enumerate() {
            let (step, port) = if i < 9 { (i / 3, i % 3) } else { (1, i - 6) };
            let source = &self.readouts[port];
            let mut weights = source.weights;
            read.direct = [0.; 10];
            read.direct[0] = source.direct[0];
            read.direct[1 + 3 * step..4 + 3 * step].copy_from_slice(&source.direct[1..]);
            for earlier in (0..step).rev() {
                let previous = row_times_matrix(&weights, &self.drive);
                read.direct[0] += previous[0];
                read.direct[1 + 3 * earlier..4 + 3 * earlier].copy_from_slice(&previous[1..]);
                weights = row_times_matrix(&weights, a);
            }
            read.weights = weights;
        }
    }
}

impl<const S: usize> Filter<S> {
    pub fn tick(&mut self, input: f64) -> f64 {
        let out = self.open_voltage(0, input);
        self.history = std::array::from_fn(|i| {
            self.drive[i][0] * input + dot(&self.response[i], &self.history)
        });
        out
    }
}

impl<const N: usize, const S: usize> Network<N, S> {
    pub fn new(rate: f64, node: usize, coil_factor: f64, extra_ohms: f64) -> Self {
        let coil_z = 2.0 * rate * 0.075 * coil_factor;
        let series = coil_z + 180.0 * coil_factor + extra_ohms;
        let mut circuit = Self {
            g: [[0.; N]; N],
            capacitors: [Branch::default(); S],
            count: 0,
            rate,
            coil_node: node,
            coil_admittance: 1. / series,
            coil_z,
        };
        circuit.resistor(node, 0, series);
        circuit
    }
    pub fn resistor(&mut self, a: usize, b: usize, r: f64) {
        self.stamp_resistance(a, b, r.max(0.01));
    }
    fn stamp_resistance(&mut self, a: usize, b: usize, r: f64) {
        let g = 1. / r;
        self.g[a][a] += g;
        self.g[b][b] += g;
        self.g[a][b] -= g;
        self.g[b][a] -= g;
    }
    pub fn capacitor(&mut self, a: usize, b: usize, c: f64) {
        let conductance = 2. * self.rate * c;
        // A capacitor's companion impedance can be below the pot end stop.
        self.stamp_resistance(a, b, 1. / conductance);
        self.capacitors[self.count] = Branch { a, b, conductance };
        self.count += 1;
    }
    // Small-signal collector current = gm * (Vbase - Vemitter).
    pub fn transconductance(&mut self, drain: usize, source: usize, gate: usize, gm: f64) {
        self.g[drain][gate] += gm;
        self.g[drain][source] -= gm;
        self.g[source][gate] -= gm;
        self.g[source][source] += gm;
    }
    pub fn compile(self, out: usize, filter: &mut Filter<S>) {
        self.compile_ports(&[], [(out, 0)], filter);
    }

    /// Input 0 is the harp EMF. Remaining inputs inject current at a and
    /// withdraw it at b. Each readout is the voltage difference of its pair.
    pub fn compile_ports<const I: usize, const O: usize>(
        mut self,
        ports: &[(usize, usize)],
        outputs: [(usize, usize); O],
        filter: &mut Filter<S, I, O>,
    ) {
        assert_eq!(ports.len() + 1, I);
        assert_eq!(self.count + 1, S);
        // One RHS per history. The final RHS also represents the input EMF,
        // which is in series with the inductor's stored voltage.
        let mut rhs = [[0.; S]; N];
        for (i, c) in self.capacitors[..self.count].iter().enumerate() {
            rhs[c.a][i] += c.conductance;
            rhs[c.b][i] -= c.conductance;
        }
        let coil = S - 1;
        rhs[self.coil_node][coil] = self.coil_admittance;
        // Ground voltage is identically zero.
        rhs[0] = [0.; S];
        let mut currents = [[0.; I]; N];
        for (i, &(a, b)) in ports.iter().enumerate() {
            currents[a][i + 1] += 1.;
            currents[b][i + 1] -= 1.;
        }
        currents[0] = [0.; I];
        for i in 1..N {
            let pivot = (i..N)
                .max_by(|&a, &b| self.g[a][i].abs().total_cmp(&self.g[b][i].abs()))
                .unwrap();
            self.g.swap(i, pivot);
            rhs.swap(i, pivot);
            currents.swap(i, pivot);
            let inv = self.g[i][i].recip();
            for a in &mut self.g[i][i..] {
                *a *= inv;
            }
            for a in rhs[i].iter_mut().chain(&mut currents[i]) {
                *a *= inv;
            }
            for row in 1..N {
                if row == i {
                    continue;
                }
                let k = self.g[row][i];
                if k == 0.0 {
                    continue;
                }
                for col in i..N {
                    self.g[row][col] -= k * self.g[i][col];
                }
                let injections = currents[i];
                for (entry, injection) in currents[row].iter_mut().zip(injections) {
                    *entry -= k * injection;
                }
                let pivot_rhs = rhs[i];
                for (entry, pivot) in rhs[row].iter_mut().zip(pivot_rhs) {
                    *entry -= k * pivot;
                }
            }
        }
        for (i, c) in self.capacitors[..self.count].iter().enumerate() {
            filter.response[i] = std::array::from_fn(|j| 2. * (rhs[c.a][j] - rhs[c.b][j]));
        }
        filter.response[coil] = std::array::from_fn(|j| {
            2. * self.coil_z
                * self.coil_admittance
                * (f64::from(j == coil) - rhs[self.coil_node][j])
        });
        for (i, row) in filter.response.iter_mut().enumerate() {
            filter.drive[i][0] = row[coil];
            row[i] -= 1.;
        }
        for (i, c) in self.capacitors[..self.count].iter().enumerate() {
            for (k, drive) in filter.drive[i].iter_mut().enumerate().skip(1) {
                *drive = 2. * (currents[c.a][k] - currents[c.b][k]);
            }
        }
        for (drive, current) in filter.drive[coil][1..]
            .iter_mut()
            .zip(&currents[self.coil_node][1..])
        {
            *drive = -2. * self.coil_z * self.coil_admittance * current;
        }
        for (read, (a, b)) in filter.readouts.iter_mut().zip(outputs) {
            read.weights = std::array::from_fn(|j| rhs[a][j] - rhs[b][j]);
            read.direct = std::array::from_fn(|j| currents[a][j] - currents[b][j]);
            read.direct[0] = read.weights[coil];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peterson_fold_preserves_midpoint_and_history_across_control_changes() {
        let mut fine = Filter::<2>::empty();
        let mut folded = Filter::<2>::empty();
        for resistance in [6_800., 106_800., 6_800.] {
            for filter in [&mut fine, &mut folded] {
                let mut circuit = Network::<2, 2>::new(12. * 48_000., 1, 1., 0.);
                circuit.resistor(1, 0, resistance);
                circuit.capacitor(1, 0, 0.1e-6);
                circuit.compile(1, filter);
            }
            folded.fold_three_steps();
            for i in 0..128 {
                let input = (i as f64 * 0.21).sin();
                fine.tick(input);
                let midpoint = fine.tick(input);
                fine.tick(input);
                assert!((midpoint - folded.tick(input)).abs() < 1e-10);
            }
        }
    }
}
