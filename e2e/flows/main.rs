mod appearance;
mod greet;
mod language;
mod restart;

use std::process::ExitCode;

use e2e::Flow;

const FLOWS: [Flow; 4] = [greet::FLOW, language::FLOW, appearance::FLOW, restart::FLOW];

fn main() -> ExitCode {
    e2e::main(&FLOWS)
}
