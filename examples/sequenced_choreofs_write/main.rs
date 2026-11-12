#[cfg(test)]
use hibana_wasip1_runtime::choreofs::ChoreoFsRequest;
#[cfg(test)]
mod admission;
mod shell_env;
#[path = "../wasi_shell_demo_lib/lib.rs"]
mod wasi_shell_demo_lib;

use std::{env, fs, path::PathBuf, process};

use hibana::{
    Endpoint, g,
    runtime::{
        SessionKitStorage,
        ids::SessionId,
        program::{Projectable, RoleProgram, project},
    },
};
use hibana_wasip1_runtime::{
    DEFAULT_GUEST_MEMORY_BYTES, GuestMemory,
    exchange::{ChoreoFsFiles, HibanaWasiGuestStorage, WasiImport},
    protocol,
};

use crate::shell_env::ShellEnv;
use crate::wasi_shell_demo_lib::{
    error::{DemoError, DemoResult},
    transport::InProcessTransport,
};

const SHELL_APP_ROLE: u8 = 0;
const SHELL_ENV_ROLE: u8 = 1;
const SHELL_IO_ROLE: u8 = 2;
const RETURN_ENV_LABEL: u8 = 201;
type Environment<'r> = g::Msg<200, Endpoint<'r, SHELL_IO_ROLE>>;
type ReturnEnvironment<'r> = g::Msg<RETURN_ENV_LABEL, Endpoint<'r, SHELL_IO_ROLE>>;
type GuestExited = g::Msg<202, i32>;
type GuestFailed = g::Msg<203, i32>;
const SESSION_ID: u32 = 0x5750_0001;

fn main() {
    match run() {
        Ok(status) => process::exit(status),
        Err(error) => {
            eprintln!("sequenced-choreofs-write failed: {error}");
            process::exit(1);
        }
    }
}

fn run() -> DemoResult<i32> {
    let module_path = parse_host_args()?;
    let module = fs::read(&module_path)?;

    println!("choreography: sequenced ChoreoFS write");
    let program = sequenced_choreofs_write_choreography();
    let mut shell_env = ShellEnv::new();
    let status = run_guest_session(&module, &program, &mut shell_env)?;
    if !shell_env.led_green() {
        return Err(DemoError::message(
            "sequenced write did not change the real output",
        ));
    }
    println!("Output: led.green = on");
    Ok(status)
}

// Global choreography defines progress by composing ordinary Hibana
// request/return rows. ShellEnv only materializes local object effects for
// messages admitted by this program.
fn sequenced_choreofs_write_choreography() -> impl hibana::runtime::program::Projectable {
    let memory_grow = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::MemoryGrowReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::MemoryGrowRetMsg>(),
        )
    };
    let fd_write = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::FdWriteReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::FdWriteRetMsg>(),
        )
    };
    let fd_write_object = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::FdWriteObjectReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::FdWriteObjectRetMsg>(),
        )
    };
    let fd_read = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::FdReadReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::FdReadRetMsg>(),
        )
    };
    let fd_readdir = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::FdReaddirReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::FdReaddirRetMsg>(),
        )
    };
    let fd_fdstat_get = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::FdFdstatGetReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::FdFdstatGetRetMsg>(),
        )
    };
    let fd_prestat_get = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::FdPrestatGetReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::FdPrestatGetRetMsg>(),
        )
    };
    let fd_prestat_dir_name = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::FdPrestatDirNameReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::FdPrestatDirNameRetMsg>(),
        )
    };
    let path_filestat_get = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::PathFilestatGetReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::PathFilestatGetRetMsg>(),
        )
    };
    let path_open = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::PathOpenReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::PathOpenRetMsg>(),
        )
    };
    let fd_filestat_get = || {
        g::seq(
            g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::FdFilestatGetReqMsg>(),
            g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::FdFilestatGetRetMsg>(),
        )
    };
    let fd_close = || {
        g::route(
            g::seq(
                g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::FdCloseReqMsg>(),
                g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::FdCloseRetMsg>(),
            ),
            g::seq(
                g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, protocol::FdCloseObjectReqMsg>(),
                g::send::<SHELL_ENV_ROLE, SHELL_IO_ROLE, protocol::FdCloseObjectRetMsg>(),
            ),
        )
    };

    let open_selector_flow = g::seq(fd_fdstat_get(), path_open());
    let object_log_read_flow = g::seq(
        path_filestat_get(),
        g::seq(
            fd_fdstat_get(),
            g::seq(
                path_open(),
                g::seq(
                    fd_filestat_get(),
                    g::seq(fd_read(), g::seq(fd_read(), fd_close())),
                ),
            ),
        ),
    );
    let output_write_flow = g::seq(
        fd_fdstat_get(),
        g::seq(
            path_open(),
            g::seq(
                fd_write_object(),
                g::seq(fd_write_object(), g::seq(fd_write(), fd_close())),
            ),
        ),
    );
    let sequenced_write_flow = g::seq(object_log_read_flow, output_write_flow);

    let imports = g::route(
        memory_grow(),
        g::route(
            fd_write(),
            g::route(
                fd_read(),
                g::route(
                    fd_readdir(),
                    g::route(
                        fd_close(),
                        g::route(
                            fd_filestat_get(),
                            g::route(
                                fd_prestat_get(),
                                g::route(
                                    fd_prestat_dir_name(),
                                    g::route(open_selector_flow, sequenced_write_flow),
                                ),
                            ),
                        ),
                    ),
                ),
            ),
        ),
    )
    .roll();
    let finish = || {
        g::route(
            g::seq(
                g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, GuestExited>(),
                g::send::<SHELL_APP_ROLE, SHELL_ENV_ROLE, ReturnEnvironment>(),
            ),
            g::seq(
                g::send::<SHELL_IO_ROLE, SHELL_ENV_ROLE, GuestFailed>(),
                g::send::<SHELL_APP_ROLE, SHELL_ENV_ROLE, ReturnEnvironment>(),
            ),
        )
    };
    g::seq(
        g::send::<SHELL_ENV_ROLE, SHELL_APP_ROLE, Environment>(),
        g::route(g::seq(imports, finish()), finish()),
    )
}

// Shell app role. The runtime resumes the guest and completes each pending
// import through this role's endpoint.
async fn run_shell_app_engine<'run>(
    module: &[u8],
    memory: &mut [u8],
    control: &mut Endpoint<'run, SHELL_APP_ROLE>,
) -> DemoResult<i32> {
    let io = control.recv::<Environment>().await?;
    let mut storage = HibanaWasiGuestStorage::uninit();
    let guest = storage.init(module, GuestMemory::new(memory), ChoreoFsFiles::new(io))?;
    let (exit, files) = guest.run().await?;
    let (mut io, ()) = files.into_parts();
    let status = exit.status() as i32;
    if status == 0 {
        io.send::<GuestExited>(&status).await?;
    } else {
        io.send::<GuestFailed>(&status).await?;
    }
    control.send::<ReturnEnvironment>(io).await?;
    Ok(status)
}

// Shell environment role. `offer()` appears only at route boundaries; once an
// arm is selected, the rest of that arm is direct endpoint `recv` / `send`.
async fn run_shell_env<'r>(
    shell_env_endpoint: &mut Endpoint<'r, SHELL_ENV_ROLE>,
    io: Endpoint<'r, SHELL_IO_ROLE>,
    shell_env: &mut ShellEnv,
) -> DemoResult<()> {
    shell_env_endpoint.send::<Environment>(io).await?;
    loop {
        let branch = shell_env_endpoint.offer().await?;
        match branch.label() {
            202 => {
                if branch.recv::<GuestExited>().await? != 0 {
                    return Err(DemoError::message("successful exit has nonzero status"));
                }
                let _io = shell_env_endpoint.recv::<ReturnEnvironment>().await?;
                return Ok(());
            }
            203 => {
                let _status = branch.recv::<GuestFailed>().await?;
                let _io = shell_env_endpoint.recv::<ReturnEnvironment>().await?;
                return Ok(());
            }
            _ => {}
        }
        if branch.label() == protocol::LABEL_ENGINE_MEMORY_GROW {
            let observed = branch.recv::<protocol::MemoryGrowReqMsg>().await?;
            let decision = if observed.0.would_fit() {
                protocol::MemoryGrowDecision::grant()
            } else {
                protocol::MemoryGrowDecision::reject()
            };
            shell_env_endpoint
                .send::<protocol::MemoryGrowRetMsg>(&protocol::MemoryGrowRet(decision))
                .await?;
            continue;
        }
        match offered_import(branch.label())? {
            WasiImport::FdWrite => {
                let observed = branch.recv::<protocol::FdWriteReqMsg>().await?;
                let response = shell_env.write_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdWriteRetMsg>(&response)
                    .await?;
            }
            WasiImport::FdRead => {
                let observed = branch.recv::<protocol::FdReadReqMsg>().await?;
                let response = shell_env.read_fd(observed)?;
                shell_env_endpoint
                    .send::<protocol::FdReadRetMsg>(&response)
                    .await?;
            }
            WasiImport::FdReaddir => {
                let observed = branch.recv::<protocol::FdReaddirReqMsg>().await?;
                let response = shell_env.read_dir_fd(observed)?;
                shell_env_endpoint
                    .send::<protocol::FdReaddirRetMsg>(&response)
                    .await?;
            }
            WasiImport::FdFdstatGet => {
                let observed = branch.recv::<protocol::FdFdstatGetReqMsg>().await?;
                let response = shell_env.stat_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdFdstatGetRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint
                    .recv::<protocol::PathOpenReqMsg>()
                    .await?;
                let response = shell_env.open_path(observed)?;
                shell_env_endpoint
                    .send::<protocol::PathOpenRetMsg>(&response)
                    .await?;
            }
            WasiImport::FdFilestatGet => {
                let observed = branch.recv::<protocol::FdFilestatGetReqMsg>().await?;
                let response = shell_env.file_stat_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdFilestatGetRetMsg>(&response)
                    .await?;
            }
            WasiImport::FdClose => {
                let observed = branch.recv::<protocol::FdCloseReqMsg>().await?;
                let response = shell_env.close_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdCloseRetMsg>(&response)
                    .await?;
            }
            WasiImport::FdCloseObject => {
                let observed = branch.recv::<protocol::FdCloseObjectReqMsg>().await?;
                let response = shell_env.close_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdCloseObjectRetMsg>(&response)
                    .await?;
            }
            WasiImport::FdPrestatGet => {
                let observed = branch.recv::<protocol::FdPrestatGetReqMsg>().await?;
                let response = shell_env.prestat_fd(observed.0);
                shell_env_endpoint
                    .send::<protocol::FdPrestatGetRetMsg>(&response)
                    .await?;
            }
            WasiImport::FdPrestatDirName => {
                let observed = branch.recv::<protocol::FdPrestatDirNameReqMsg>().await?;
                let response = shell_env.prestat_dir_name(observed.0)?;
                shell_env_endpoint
                    .send::<protocol::FdPrestatDirNameRetMsg>(&response)
                    .await?;
            }
            WasiImport::PathFilestatGet => {
                let observed = branch.recv::<protocol::PathFilestatGetReqMsg>().await?;
                let response = shell_env.file_stat_path(observed);
                shell_env_endpoint
                    .send::<protocol::PathFilestatGetRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint
                    .recv::<protocol::FdFdstatGetReqMsg>()
                    .await?;
                let response = shell_env.stat_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdFdstatGetRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint
                    .recv::<protocol::PathOpenReqMsg>()
                    .await?;
                let response = shell_env.open_path(observed)?;
                shell_env_endpoint
                    .send::<protocol::PathOpenRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint
                    .recv::<protocol::FdFilestatGetReqMsg>()
                    .await?;
                let response = shell_env.file_stat_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdFilestatGetRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint.recv::<protocol::FdReadReqMsg>().await?;
                let response = shell_env.read_fd(observed)?;
                shell_env_endpoint
                    .send::<protocol::FdReadRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint.recv::<protocol::FdReadReqMsg>().await?;
                let response = shell_env.read_fd(observed)?;
                shell_env_endpoint
                    .send::<protocol::FdReadRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint.recv::<protocol::FdCloseReqMsg>().await?;
                let response = shell_env.close_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdCloseRetMsg>(&response)
                    .await?;

                let observed = shell_env_endpoint
                    .recv::<protocol::FdFdstatGetReqMsg>()
                    .await?;
                let response = shell_env.stat_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdFdstatGetRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint
                    .recv::<protocol::PathOpenReqMsg>()
                    .await?;
                let response = shell_env.open_path(observed)?;
                shell_env_endpoint
                    .send::<protocol::PathOpenRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint
                    .recv::<protocol::FdWriteObjectReqMsg>()
                    .await?;
                let response = shell_env.write_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdWriteObjectRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint
                    .recv::<protocol::FdWriteObjectReqMsg>()
                    .await?;
                let response = shell_env.write_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdWriteObjectRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint.recv::<protocol::FdWriteReqMsg>().await?;
                let response = shell_env.write_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdWriteRetMsg>(&response)
                    .await?;
                let observed = shell_env_endpoint
                    .recv::<protocol::FdCloseObjectReqMsg>()
                    .await?;
                let response = shell_env.close_fd(observed);
                shell_env_endpoint
                    .send::<protocol::FdCloseObjectRetMsg>(&response)
                    .await?;
            }
            import => {
                return Err(DemoError::message(format!(
                    "route boundary reached unhandled import {import:?}"
                )));
            }
        }
    }
}

#[hibana_runtime::main(wasi_shell_demo_lib::Events)]
async fn run_guest_session<P>(
    module: &[u8],
    program: &P,
    shell_env: &mut ShellEnv,
) -> DemoResult<i32>
where
    P: Projectable,
{
    let shell_app_program: RoleProgram<SHELL_APP_ROLE> = project(program);
    let shell_env_program: RoleProgram<SHELL_ENV_ROLE> = project(program);

    let sid = SessionId::new(SESSION_ID);
    let io_program = project::<SHELL_IO_ROLE>(program);
    let transport = InProcessTransport::new(sid, SHELL_IO_ROLE, shell_env.binding.clone());
    let mut slab = vec![0u8; 256 * 1024];
    let mut kit_storage = SessionKitStorage::<InProcessTransport>::uninit();
    let kit = kit_storage.init();
    let rv = kit.rendezvous(&mut slab, transport.clone())?;
    let mut shell_app_endpoint = rv.enter(sid, &shell_app_program)?;
    let mut shell_env_endpoint = rv.enter(sid, &shell_env_program)?;
    let io = rv.enter(sid, &io_program)?;

    let mut guest_memory = [0u8; DEFAULT_GUEST_MEMORY_BYTES];
    let status = async {
        async {
            run_shell_env(&mut shell_env_endpoint, io, shell_env).await?;
        };
        run_shell_app_engine(module, &mut guest_memory, &mut shell_app_endpoint).await
    }
    .await?;
    if !transport.is_drained() {
        return Err(DemoError::message("unread frames after environment return"));
    }
    shell_env.flush_output();
    Ok(status)
}

fn offered_import(label: u8) -> DemoResult<WasiImport> {
    WasiImport::from_label(label)
        .ok_or_else(|| DemoError::message(format!("route boundary reached non-WASI label {label}")))
}

fn parse_host_args() -> DemoResult<PathBuf> {
    let mut args = env::args_os();
    let _program = args.next();
    let module_path = args.next().map(PathBuf::from).ok_or_else(|| {
        DemoError::message("usage: cargo run --example sequenced_choreofs_write -- <guest.wasm>")
    })?;
    if args.next().is_some() {
        return Err(DemoError::message(
            "usage: cargo run --example sequenced_choreofs_write -- <guest.wasm>",
        ));
    }
    Ok(module_path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[hibana_runtime::main(wasi_shell_demo_lib::Events)]
    #[test]
    async fn object_write_before_the_required_read_sends_no_frame() -> DemoResult<()> {
        let global = sequenced_choreofs_write_choreography();
        let owner_program = project::<SHELL_ENV_ROLE>(&global);
        let app_program = project::<SHELL_APP_ROLE>(&global);
        let io_program = project::<SHELL_IO_ROLE>(&global);
        let env = ShellEnv::new();
        let session = SessionId::new(1);
        let transport = InProcessTransport::new(session, SHELL_IO_ROLE, env.binding.clone());
        let mut slab = vec![0; 256 * 1024];
        let mut storage = SessionKitStorage::uninit();
        let runtime = storage.init().rendezvous(&mut slab, transport.clone())?;
        let mut owner = runtime.enter(session, &owner_program)?;
        let mut app = runtime.enter(session, &app_program)?;
        let io = runtime.enter(session, &io_program)?;

        owner.send::<Environment>(io).await?;
        let mut io = app.recv::<Environment>().await?;
        let request = protocol::FdWriteObjectReq(protocol::FdWrite::new(6, b"1")?);
        assert!(
            io.send::<protocol::FdWriteObjectReqMsg>(&request)
                .await
                .is_err()
        );
        assert!(transport.is_drained());
        assert!(!env.led_green());
        Ok(())
    }

    #[hibana_runtime::main(wasi_shell_demo_lib::Events)]
    #[test]
    async fn guest_exit_cannot_skip_an_unfinished_import() -> DemoResult<()> {
        let global = sequenced_choreofs_write_choreography();
        let owner_program = project::<SHELL_ENV_ROLE>(&global);
        let app_program = project::<SHELL_APP_ROLE>(&global);
        let io_program = project::<SHELL_IO_ROLE>(&global);
        let env = ShellEnv::new();
        let session = SessionId::new(2);
        let transport = InProcessTransport::new(session, SHELL_IO_ROLE, env.binding.clone());
        let mut slab = vec![0; 256 * 1024];
        let mut storage = SessionKitStorage::uninit();
        let runtime = storage.init().rendezvous(&mut slab, transport.clone())?;
        let mut owner = runtime.enter(session, &owner_program)?;
        let mut app = runtime.enter(session, &app_program)?;
        let io = runtime.enter(session, &io_program)?;

        owner.send::<Environment>(io).await?;
        let mut io = app.recv::<Environment>().await?;
        io.send::<protocol::FdFdstatGetReqMsg>(&protocol::FdFdstatGetReq(
            protocol::FdRequest::new(3),
        ))
        .await?;
        let request = owner.recv::<protocol::FdFdstatGetReqMsg>().await?;
        let response = env.stat_fd(request);
        owner.send::<protocol::FdFdstatGetRetMsg>(&response).await?;
        io.recv::<protocol::FdFdstatGetRetMsg>().await?;

        assert!(io.send::<GuestExited>(&0).await.is_err());
        assert!(transport.is_drained());
        assert!(!env.led_green());
        Ok(())
    }

    #[hibana_runtime::main(wasi_shell_demo_lib::Events)]
    #[test]
    async fn normal_exit_returns_the_same_environment_without_reissuing_it() -> DemoResult<()> {
        let global = sequenced_choreofs_write_choreography();
        let owner_program = project::<SHELL_ENV_ROLE>(&global);
        let app_program = project::<SHELL_APP_ROLE>(&global);
        let io_program = project::<SHELL_IO_ROLE>(&global);
        let env = ShellEnv::new();
        let session = SessionId::new(3);
        let transport = InProcessTransport::new(session, SHELL_IO_ROLE, env.binding.clone());
        let mut slab = vec![0; 256 * 1024];
        let mut storage = SessionKitStorage::uninit();
        let runtime = storage.init().rendezvous(&mut slab, transport.clone())?;
        let mut owner = runtime.enter(session, &owner_program)?;
        let mut app = runtime.enter(session, &app_program)?;
        let io = runtime.enter(session, &io_program)?;

        let write = protocol::FdWriteReq(protocol::FdWrite::new(1, b"ok")?);
        async {
            async {
                owner.send::<Environment>(io).await?;
                let request = owner.recv::<protocol::FdWriteReqMsg>().await?;
                let request = protocol::FdWriteReq::request(&request).0;
                let response = protocol::FdWriteDoneRet(protocol::FdWriteDone::new(
                    request.fd(),
                    request.len() as u8,
                ));
                owner.send::<protocol::FdWriteRetMsg>(&response).await?;
                let branch = owner.offer().await?;
                assert_eq!(branch.label(), 202);
                assert_eq!(branch.recv::<GuestExited>().await?, 0);
                let _returned = owner.recv::<ReturnEnvironment>().await?;
                Ok(())
            };
            async {
                let mut io = app.recv::<Environment>().await?;
                io.send::<protocol::FdWriteReqMsg>(&write).await?;
                io.recv::<protocol::FdWriteRetMsg>().await?;
                io.send::<GuestExited>(&0).await?;
                app.send::<ReturnEnvironment>(io).await?;
            };
            Ok(())
        }
        .await?;
        assert!(transport.is_drained());
        assert!(!env.led_green());
        assert!(runtime.enter(session, &io_program).is_err());
        let next_session = SessionId::new(4);
        let next_transport =
            InProcessTransport::new(next_session, SHELL_IO_ROLE, env.binding.clone());
        let mut next_slab = vec![0; 256 * 1024];
        let mut next_storage = SessionKitStorage::uninit();
        let next_runtime = next_storage
            .init()
            .rendezvous(&mut next_slab, next_transport)?;
        let _next_owner = next_runtime.enter(next_session, &owner_program)?;
        assert!(next_runtime.enter(next_session, &io_program).is_err());
        Ok(())
    }

    #[hibana_runtime::main(wasi_shell_demo_lib::Events)]
    #[test]
    async fn nonzero_exit_before_any_import_returns_the_environment() -> DemoResult<()> {
        let global = sequenced_choreofs_write_choreography();
        let owner_program = project::<SHELL_ENV_ROLE>(&global);
        let app_program = project::<SHELL_APP_ROLE>(&global);
        let io_program = project::<SHELL_IO_ROLE>(&global);
        let env = ShellEnv::new();
        let session = SessionId::new(5);
        let transport = InProcessTransport::new(session, SHELL_IO_ROLE, env.binding.clone());
        let mut slab = vec![0; 256 * 1024];
        let mut storage = SessionKitStorage::uninit();
        let runtime = storage.init().rendezvous(&mut slab, transport.clone())?;
        let mut owner = runtime.enter(session, &owner_program)?;
        let mut app = runtime.enter(session, &app_program)?;
        let io = runtime.enter(session, &io_program)?;

        async {
            async {
                owner.send::<Environment>(io).await?;
                let branch = owner.offer().await?;
                assert_eq!(branch.label(), 203);
                assert_eq!(branch.recv::<GuestFailed>().await?, 7);
                let _returned = owner.recv::<ReturnEnvironment>().await?;
                Ok(())
            };
            async {
                let mut io = app.recv::<Environment>().await?;
                io.send::<GuestFailed>(&7).await?;
                app.send::<ReturnEnvironment>(io).await?;
            };
            Ok(())
        }
        .await?;
        assert!(transport.is_drained());
        assert!(!env.led_green());
        Ok(())
    }
}
