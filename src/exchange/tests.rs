use super::{
    Call, ExchangeError, FD_BINDING_CAPACITY, FdBindingTable, MAX_ARG_REFS, MAX_ENV_REFS,
    UNSUPPORTED_WASIP1_CLOCK_ID_TOO_LARGE, UNSUPPORTED_WASIP1_INLINE_REPLY_TOO_LARGE,
    UNSUPPORTED_WASIP1_PATH_REPLY_TOO_LARGE, WASIP1_IO_CHUNK_CAPACITY, WasiBoundaryStep,
    WasiImportPending, WasiImportRequest, clock_id_u8, exact_io_reply_len, exact_path_reply_len,
    inline_io_request_len, split_args, split_environ, wasm_fd_stat,
};
use crate::{
    WasmError,
    protocol::{FdBinding, FdReadRow, FdWriteRow},
};
use core::mem::size_of;

#[test]
fn directory_child_rights_and_file_base_rights_are_distinct() {
    use crate::protocol::{self, FdReaddirRow, FdStat, MemRights};
    let dir = wasm_fd_stat(
        FdStat::new(3, MemRights::Read),
        Some(FdBinding::readdir(FdReaddirRow::Base)),
        4,
    );
    assert_eq!(dir.filetype(), protocol::WASIP1_FILETYPE_DIRECTORY);
    assert_eq!(dir.rights_base(), 1 << 14);
    assert_eq!(dir.rights_inheriting(), 2 | 64 | (1 << 14));
    for (rights, binding, expected) in [
        (MemRights::Read, FdBinding::read(FdReadRow::Base), 2),
        (MemRights::Write, FdBinding::write(FdWriteRow::Object), 64),
    ] {
        let file = wasm_fd_stat(FdStat::new(4, rights), Some(binding), 4);
        assert_eq!(file.flags(), 4);
        assert_eq!(file.rights_base(), expected);
        assert_eq!(file.rights_inheriting(), 0);
    }
}

#[test]
fn file_stat_cannot_report_rights_absent_from_the_open_binding() {
    use crate::protocol::{FdStat, MemRights};
    let stat = FdStat::new(6, MemRights::ReadWrite);
    for (binding, expected) in [
        (FdBinding::read(FdReadRow::Base), 2),
        (FdBinding::write(FdWriteRow::Object), 64),
        (FdBinding::none(), 0),
    ] {
        assert_eq!(wasm_fd_stat(stat, Some(binding), 0).rights_base(), expected);
    }
}

#[test]
fn binding_table_and_pending_token_stay_small() {
    assert!(
        size_of::<FdBindingTable>() <= FD_BINDING_CAPACITY * 8,
        "FdBindingTable uses {} bytes",
        size_of::<FdBindingTable>()
    );
    assert!(
        size_of::<Call>() <= 64,
        "Call uses {} bytes",
        size_of::<Call>()
    );
    assert!(
        size_of::<WasiImportRequest>() <= WASIP1_IO_CHUNK_CAPACITY + 16,
        "WasiImportRequest uses {} bytes",
        size_of::<WasiImportRequest>()
    );
    assert!(
        size_of::<WasiImportPending>() <= size_of::<WasiImportRequest>() + 48,
        "WasiImportPending uses {} bytes",
        size_of::<WasiImportPending>()
    );
    assert!(
        size_of::<WasiBoundaryStep>() <= size_of::<WasiImportPending>() + 8,
        "WasiBoundaryStep uses {} bytes",
        size_of::<WasiBoundaryStep>()
    );
}

#[test]
fn every_u8_fd_has_one_direct_metadata_slot() {
    let mut bindings = FdBindingTable::empty();
    let read = FdBinding::read(FdReadRow::Base);
    let write = FdBinding::write(FdWriteRow::Base);
    for fd in 0..=u8::MAX {
        bindings.bind_fd(fd, read, 4);
    }
    for fd in 0..=u8::MAX {
        assert_eq!(bindings.binding(fd), Some(read));
        assert_eq!(bindings.flags(fd), 4);
    }
    bindings.bind_fd(u8::MAX, write, 1);
    assert_eq!(bindings.binding(u8::MAX), Some(write));
    assert_eq!(bindings.flags(u8::MAX), 1);
    assert_eq!(bindings.binding(0), Some(read));
    bindings.remove_fd(u8::MAX);
    assert_eq!(bindings.binding(u8::MAX), None);
    assert_eq!(bindings.flags(u8::MAX), 0);
}

#[test]
fn inline_io_len_only_clamps_partial_transfer_imports() {
    assert_eq!(inline_io_request_len(0), 0);
    assert_eq!(
        inline_io_request_len(WASIP1_IO_CHUNK_CAPACITY),
        WASIP1_IO_CHUNK_CAPACITY as u8
    );
    assert_eq!(
        inline_io_request_len(WASIP1_IO_CHUNK_CAPACITY + 1),
        WASIP1_IO_CHUNK_CAPACITY as u8
    );

    assert!(matches!(
        exact_io_reply_len(WASIP1_IO_CHUNK_CAPACITY as u32),
        Ok(len) if len == WASIP1_IO_CHUNK_CAPACITY as u8
    ));
    assert!(matches!(
        exact_io_reply_len(WASIP1_IO_CHUNK_CAPACITY as u32 + 1),
        Err(ExchangeError::Wasm(WasmError::Unsupported(code)))
            if code == UNSUPPORTED_WASIP1_INLINE_REPLY_TOO_LARGE
    ));
}

#[test]
fn exact_path_and_clock_values_fail_fast() {
    let capacity = crate::protocol::WASIP1_PATH_CHUNK_CAPACITY;
    assert_eq!(exact_path_reply_len(capacity).unwrap() as usize, capacity);
    assert!(matches!(
        exact_path_reply_len(capacity + 1),
        Err(ExchangeError::Wasm(WasmError::Unsupported(code)))
            if code == UNSUPPORTED_WASIP1_PATH_REPLY_TOO_LARGE
    ));

    assert!(matches!(clock_id_u8(255), Ok(255)));
    assert!(matches!(
        clock_id_u8(256),
        Err(ExchangeError::Wasm(WasmError::Unsupported(code)))
            if code == UNSUPPORTED_WASIP1_CLOCK_ID_TOO_LARGE
    ));
}

#[test]
fn canonical_argument_and_environment_lists_preserve_every_entry() {
    let mut args = [&[][..]; MAX_ARG_REFS];
    let count = split_args(b"\0hibana\0", 2, &mut args).expect("arguments");
    assert_eq!(&args[..count], &[&b""[..], &b"hibana"[..]]);
    assert!(split_args(b"unterminated", 1, &mut args).is_err());

    let mut environ = [(&[][..], &[][..]); MAX_ENV_REFS];
    let count = split_environ(b"MODE=test=1\0EMPTY=\0", 2, &mut environ).expect("environment");
    assert_eq!(
        &environ[..count],
        &[(&b"MODE"[..], &b"test=1"[..]), (&b"EMPTY"[..], &b""[..]),]
    );
    assert!(split_environ(b"MISSING_SEPARATOR\0", 1, &mut environ).is_err());
}
