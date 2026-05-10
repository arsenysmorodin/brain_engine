mod brain_state;
mod simulation;
mod substance;

use brain_state::BrainState;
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

        println!("Hour {:02}", hour);

        for substance in &stack {
            let activity = substance_activity(substance, time);
            println!("  {:12} activity {:.2}", substance.name, activity);
        }

        println!(
            "  BrainState: adenosine {:.2} | arousal {:.2} | excitation {:.2} | inhibition {:.2}",
            state.adenosine_signal,
            state.arousal_drive,
            state.neural_excitation,
            state.neural_inhibition,
        );

        println!();
    }
}