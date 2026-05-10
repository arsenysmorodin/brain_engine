mod brain_state;
mod emergent_state;
mod simulation;
mod substance;

use brain_state::BrainState;
use emergent_state::EmergentState;
use simulation::{apply_stack, substance_activity};
use substance::Substance;

fn main() {
    let stack = vec![
        Substance::caffeine_100mg(),
        Substance::theanine_200mg(),
    ];

    let baseline = BrainState::baseline();

    println!("Simulating stack:");
    for substance in &stack {
        println!("- {} {}mg", substance.name, substance.dose_mg);
    }

    println!();
    println!("Baseline: {:?}", baseline);
    println!();

    for hour in 0..13 {
        let time = hour as f32;
        let state = apply_stack(&baseline, &stack, time);
        let emergent = EmergentState::from_brain_state(&state);

        println!("Hour {:02}", hour);

        for substance in &stack {
            let activity = substance_activity(substance, time);
            println!("  {:12} activity {:.2}", substance.name, activity);
        }

        println!(
            "  BrainState:   adenosine {:.2} | arousal {:.2} | excitation {:.2} | inhibition {:.2}",
            state.adenosine_signal,
            state.arousal_drive,
            state.neural_excitation,
            state.neural_inhibition,
        );

        println!(
            "  Emergent:     alertness {:.2} | calm_focus {:.2} | overstimulation {:.2} | fatigue_masking {:.2}",
            emergent.alertness,
            emergent.calm_focus,
            emergent.overstimulation,
            emergent.fatigue_masking,
        );

        println!();
    }
}