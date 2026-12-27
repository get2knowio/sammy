use std::process::ExitCode;

fn main() -> ExitCode {
    #[cfg(unix)]
    let status = sammy_remote_gateway::operator::run(std::env::args_os().skip(1));
    #[cfg(not(unix))]
    let status = sammy_remote_gateway::unsupported::run();
    ExitCode::from(status)
}
