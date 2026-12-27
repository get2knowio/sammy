use std::process::ExitCode;

fn main() -> ExitCode {
    #[cfg(unix)]
    let status = start();
    #[cfg(not(unix))]
    let status = sammy_remote_device::unsupported::run();
    ExitCode::from(status)
}

#[cfg(unix)]
fn start() -> u8 {
    use sammy_remote_device::cli::{self, Command};
    use sammy_remote_device::diag::{self, Line};
    use sammy_remote_device::{describe, pair, run, state};

    let Ok(command) = cli::parse(std::env::args_os().skip(1)) else {
        diag::emit(Line::Usage);
        return 64;
    };
    let Ok(runtime) = tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
    else {
        diag::emit(Line::ServiceNotReachable);
        return 74;
    };
    let status = runtime.block_on(async {
        match command {
            Command::Pair {
                state,
                offer,
                service,
                device,
            } => pair::pair(&state, &offer, &service, &device).await,
            Command::Run { state, service } => run::run(&state, &service).await,
            Command::Describe { service, device } => describe::command(&service, &device).await,
            Command::Unpair { state } => match state::unpair(&state) {
                Ok(()) => 0,
                Err(state::StateError::NotRestricted) => {
                    diag::emit(Line::StateNotRestricted);
                    73
                }
                Err(_) => {
                    diag::emit(Line::StateNotUsable);
                    73
                }
            },
        }
    });
    runtime.shutdown_timeout(std::time::Duration::from_secs(1));
    status
}
