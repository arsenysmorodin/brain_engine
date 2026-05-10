#[derive(Debug, Clone)]
pub struct BrainState {
    pub adenosine_signal: f32,
    pub arousal_drive: f32,
    pub neural_excitation: f32,
    pub neural_inhibition: f32,
}

impl BrainState {
    pub fn baseline() -> Self {
        Self {
            adenosine_signal: 1.0,
            arousal_drive: 1.0,
            neural_excitation: 1.0,
            neural_inhibition: 1.0,
        }
    }
}