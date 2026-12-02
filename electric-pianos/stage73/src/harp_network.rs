//! Pickup winding and voltage source shared by the period panel schematics.
pub(super) use pleasant_dsp::circuit::Filter;
use pleasant_dsp::circuit::SizedCircuit;
pub(super) struct Network<const N: usize, const S: usize>(SizedCircuit<S, N, 42>);
impl<const N: usize, const S: usize> Network<N, S> {
    pub fn new(rate: f64, node: usize, coil_factor: f64, extra_ohms: f64) -> Self {
        let junction = N - 1;
        let mut circuit = SizedCircuit::new(junction, rate);
        let r = 180. * coil_factor + extra_ohms;
        circuit.r(node, junction, r);
        circuit.l(junction, 0, 0.075 * coil_factor);
        circuit.input(node, 1. / r);
        circuit.input(junction, -1. / r);
        Self(circuit)
    }
    pub fn resistor(&mut self, a: usize, b: usize, r: f64) {
        self.0.r(a, b, r.max(0.01));
    }
    pub fn capacitor(&mut self, a: usize, b: usize, c: f64) {
        self.0.c(a, b, c);
    }
    pub fn transconductance(&mut self, d: usize, s: usize, g: usize, gm: f64) {
        self.0.gm(d, s, g, gm);
    }
    pub fn compile(self, node: usize, filter: &mut Filter<S>) {
        self.0.compile(node, filter);
    }
    pub fn compile_ports<const I: usize, const O: usize>(
        mut self,
        ports: &[(usize, usize)],
        outputs: [(usize, usize); O],
        filter: &mut Filter<S, I, O>,
    ) {
        for (i, &(a, b)) in ports.iter().enumerate() {
            self.0.input_port(i + 1, a, 1.);
            self.0.input_port(i + 1, b, -1.);
        }
        self.0.compile_differential(outputs, filter);
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peterson_fold_preserves_midpoint_and_history_across_control_changes() {
        let mut fine = Filter::<2>::default();
        let mut folded = Filter::<2>::default();
        for resistance in [6_800., 106_800., 6_800.] {
            for filter in [&mut fine, &mut folded] {
                let mut circuit = Network::<3, 2>::new(12. * 48_000., 1, 1., 0.);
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
