use crate::brain_state::BrainState;
use crate::substance::{Mechanism, Substance};

pub fn substance_activity(substance: &Substance, time_hours: f32) -> f32 {
    if time_hours < substance.onset_hours {
        return 0.0;
    }

    if time_hours <= substance.peak_hours {
        let progress = (time_hours - substance.onset_hours)
            / (substance.peak_hours - substance.onset_hours);

        return progress.clamp(0.0, 1.0);
    }

    let hours_after_peak = time_hours - substance.peak_hours;

    (0.5_f32).powf(hours_after_peak / substance.half_life_hours)
}

pub fn apply_substance(state: &BrainState, substance: &Substance, time_hours: f32) -> BrainState {
    let activity = substance_activity(substance, time_hours);
    let mut next = state.clone();

    for mechanism in &substance.mechanisms {
        match mechanism {
            Mechanism::ReduceAdenosineSignal { strength } => {
                next.adenosine_signal -= strength * activity;
            }
            Mechanism::IncreaseArousalDrive { strength } => {
                next.arousal_drive += strength * activity;
            }
            Mechanism::IncreaseNeuralExcitation { strength } => {
                next.neural_excitation += strength * activity;
            }
            Mechanism::IncreaseNeuralInhibition { strength } => {
                next.neural_inhibition += strength * activity;
            }
        }
    }

    clamp_state(next)
}

pub fn apply_stack(state: &BrainState, substances: &[Substance], time_hours: f32) -> BrainState {
    let mut next = state.clone();

    for substance in substances {
        next = apply_substance(&next, substance, time_hours);
    }

    next
}

fn clamp_state(mut state: BrainState) -> BrainState {
    state.adenosine_signal = state.adenosine_signal.clamp(0.0, 2.0);
    state.arousal_drive = state.arousal_drive.clamp(0.0, 2.0);
    state.neural_excitation = state.neural_excitation.clamp(0.0, 2.0);
    state.neural_inhibition = state.neural_inhibition.clamp(0.0, 2.0);

    state
}