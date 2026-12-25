pub mod formatters;

use nih_plug::{
    prelude::{PluginState, ProcessStatus},
    wrapper::state::ParamValue,
};

/// A running scheduler has no fixed end time. A pure delay has a finite drain.
pub fn output_status(scheduled: bool, delay: u32) -> ProcessStatus {
    match (scheduled, delay) {
        (true, _) => ProcessStatus::KeepAlive,
        (_, 0) => ProcessStatus::Normal,
        (_, samples) => ProcessStatus::Tail(samples),
    }
}

/// Insert default values for missing parameter IDs when loading older plugin state.
pub fn backfill_state(state: &mut PluginState, defaults: &[(&str, ParamValue)]) {
    for (id, default) in defaults {
        state
            .params
            .entry((*id).to_owned())
            .or_insert_with(|| default.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn backfill_state_inserts_only_missing_keys() {
        let mut state = PluginState {
            version: "0.1.0".to_owned(),
            params: BTreeMap::from([("keep".to_owned(), ParamValue::F32(0.75))]),
            fields: BTreeMap::new(),
        };
        backfill_state(
            &mut state,
            &[
                ("keep", ParamValue::F32(0.1)),
                ("added", ParamValue::Bool(true)),
            ],
        );
        match state.params.get("keep") {
            Some(ParamValue::F32(v)) => assert_eq!(*v, 0.75),
            other => panic!("unexpected keep value: {other:?}"),
        }
        match state.params.get("added") {
            Some(ParamValue::Bool(v)) => assert!(*v),
            other => panic!("unexpected added value: {other:?}"),
        }
    }

    #[test]
    fn formatter_round_trips_and_edge_cases() {
        let fmt_ms = formatters::v2s_time_ms();
        let parse_ms = formatters::s2v_time_ms(1.0, 5000.0);
        assert_eq!(fmt_ms(5.5), "5.5 ms");
        assert_eq!(fmt_ms(250.0), "250 ms");
        assert_eq!(fmt_ms(1500.0), "1.50 s");
        assert_eq!(parse_ms("1.5 s"), Some(1500.0));
        assert_eq!(parse_ms("250 ms"), Some(250.0));
        assert_eq!(parse_ms("99999 ms"), Some(5000.0));
        assert_eq!(parse_ms("NaN"), None);
        assert_eq!(parse_ms(""), None);

        let fmt_db = formatters::v2s_db(1);
        let parse_db = formatters::s2v_db(-60.0, 12.0);
        assert_eq!(fmt_db(-6.5), "-6.5 dB");
        assert_eq!(parse_db("-6.5 dB"), Some(-6.5));
        assert_eq!(parse_db("inf"), None);

        let fmt_hz = formatters::v2s_hz();
        let parse_hz = formatters::s2v_hz(20.0, 20_000.0);
        assert_eq!(fmt_hz(80.0), "80.0 Hz");
        assert_eq!(fmt_hz(440.0), "440 Hz");
        assert_eq!(fmt_hz(2500.0), "2.50 kHz");
        assert_eq!(parse_hz("2.5 kHz"), Some(2500.0));
        assert_eq!(parse_hz("4k"), Some(4000.0));
        assert_eq!(parse_hz("10 Hz"), Some(20.0));
    }
}
