mod appearance;
mod greet;
mod language;
mod log;
mod restart;

use std::process::ExitCode;

use e2e::Flow;

const FLOWS: [Flow; 5] = [
    greet::FLOW,
    language::FLOW,
    appearance::FLOW,
    restart::FLOW,
    log::FLOW,
];

fn main() -> ExitCode {
    e2e::main(&FLOWS)
}
