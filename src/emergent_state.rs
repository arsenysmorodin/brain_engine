use crate::brain_state::BrainState;

#[derive(Debug, Clone)]
pub struct EmergentState {
    pub alertness: f32,
    pub calm_focus: f32,
    pub overstimulation: f32,
    pub fatigue_masking: f32,
}

impl EmergentState {
    pub fn from_brain_state(state: &BrainState) -> Self {
        let alertness = (
            state.arousal_drive * 0.6
                + state.neural_excitation * 0.4
                - state.adenosine_signal * 0.3
        )
            .clamp(0.0, 2.0);

        let calm_focus = (
            state.arousal_drive * 0.4
                + state.neural_inhibition * 0.5
                - state.adenosine_signal * 0.2
        )
            .clamp(0.0, 2.0);

        let overstimulation = (
            state.neural_excitation * 0.7
                + state.arousal_drive * 0.4
                - state.neural_inhibition * 0.5
        )
            .clamp(0.0, 2.0);

        let fatigue_masking = (
            (1.0 - state.adenosine_signal).max(0.0)
                + (state.arousal_drive - 1.0).max(0.0)
        )
            .clamp(0.0, 2.0);

        Self {
            alertness,
            calm_focus,
            overstimulation,
            fatigue_masking,
        }
    }
}