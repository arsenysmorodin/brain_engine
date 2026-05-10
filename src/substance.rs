#[derive(Debug, Clone)]
pub enum Mechanism {
    ReduceAdenosineSignal { strength: f32 },
    IncreaseArousalDrive { strength: f32 },
    IncreaseNeuralExcitation { strength: f32 },
    IncreaseNeuralInhibition { strength: f32 },
}

#[derive(Debug, Clone)]
pub struct Substance {
    pub name: String,
    pub dose_mg: f32,
    pub onset_hours: f32,
    pub peak_hours: f32,
    pub half_life_hours: f32,
    pub mechanisms: Vec<Mechanism>,
}

impl Substance {
    pub fn caffeine_100mg() -> Self {
        Self {
            name: "Caffeine".to_string(),
            dose_mg: 100.0,
            onset_hours: 0.25,
            peak_hours: 1.0,
            half_life_hours: 5.0,
            mechanisms: vec![
                Mechanism::ReduceAdenosineSignal { strength: 0.45 },
                Mechanism::IncreaseArousalDrive { strength: 0.35 },
                Mechanism::IncreaseNeuralExcitation { strength: 0.25 },
            ],
        }
    }

    pub fn theanine_200mg() -> Self {
        Self {
            name: "L-Theanine".to_string(),
            dose_mg: 200.0,
            onset_hours: 0.5,
            peak_hours: 1.5,
            half_life_hours: 2.5,
            mechanisms: vec![
                Mechanism::IncreaseNeuralInhibition { strength: 0.25 },
            ],
        }
    }
}