use crate::{
    protocol::{BudgetExpired, BudgetRun, WASIP1_IO_CHUNK_CAPACITY, WASIP1_PATH_CHUNK_CAPACITY},
    wasip1::{WASIP1_PREVIEW1_MODULE, Wasip1ImportName},
};

const WASM_MAGIC: [u8; 4] = [0x00, 0x61, 0x73, 0x6d];
const WASM_VERSION: [u8; 4] = [0x01, 0x00, 0x00, 0x00];

const SECTION_TYPE: u8 = 1;
const SECTION_IMPORT: u8 = 2;
const SECTION_FUNCTION: u8 = 3;
const SECTION_TABLE: u8 = 4;
const SECTION_ELEMENT: u8 = 9;
const SECTION_EXPORT: u8 = 7;
const SECTION_START: u8 = 8;
const SECTION_CODE: u8 = 10;
const SECTION_DATA: u8 = 11;
const SECTION_DATA_COUNT: u8 = 12;
const SECTION_CUSTOM: u8 = 0;

const EXTERNAL_KIND_FUNC: u8 = 0;
const FUNC_TYPE_FORM: u8 = 0x60;
const VALTYPE_I32: u8 = 0x7f;
const VALTYPE_I64: u8 = 0x7e;
const VALTYPE_F32: u8 = 0x7d;
const VALTYPE_F64: u8 = 0x7c;
const VALTYPE_FUNCREF: u8 = 0x70;

const OPCODE_UNREACHABLE: u8 = 0x00;
const OPCODE_NOP: u8 = 0x01;
const OPCODE_BLOCK: u8 = 0x02;
const OPCODE_LOOP: u8 = 0x03;
const OPCODE_IF: u8 = 0x04;
const OPCODE_ELSE: u8 = 0x05;
const OPCODE_BR: u8 = 0x0c;
const OPCODE_BR_IF: u8 = 0x0d;
const OPCODE_BR_TABLE: u8 = 0x0e;
const OPCODE_RETURN: u8 = 0x0f;
const OPCODE_CALL: u8 = 0x10;
const OPCODE_CALL_INDIRECT: u8 = 0x11;
const OPCODE_SELECT: u8 = 0x1b;
const OPCODE_DROP: u8 = 0x1a;
const OPCODE_LOCAL_GET: u8 = 0x20;
const OPCODE_LOCAL_SET: u8 = 0x21;
const OPCODE_LOCAL_TEE: u8 = 0x22;
const OPCODE_GLOBAL_GET: u8 = 0x23;
const OPCODE_GLOBAL_SET: u8 = 0x24;
const OPCODE_TABLE_GET: u8 = 0x25;
const OPCODE_TABLE_SET: u8 = 0x26;
const OPCODE_I32_LOAD: u8 = 0x28;
const OPCODE_I64_LOAD: u8 = 0x29;
const OPCODE_F32_LOAD: u8 = 0x2a;
const OPCODE_F64_LOAD: u8 = 0x2b;
const OPCODE_I32_LOAD8_S: u8 = 0x2c;
const OPCODE_I32_LOAD8_U: u8 = 0x2d;
const OPCODE_I32_LOAD16_S: u8 = 0x2e;
const OPCODE_I32_LOAD16_U: u8 = 0x2f;
const OPCODE_I64_LOAD8_S: u8 = 0x30;
const OPCODE_I64_LOAD8_U: u8 = 0x31;
const OPCODE_I64_LOAD16_S: u8 = 0x32;
const OPCODE_I64_LOAD16_U: u8 = 0x33;
const OPCODE_I64_LOAD32_S: u8 = 0x34;
const OPCODE_I64_LOAD32_U: u8 = 0x35;
const OPCODE_I32_STORE: u8 = 0x36;
const OPCODE_I64_STORE: u8 = 0x37;
const OPCODE_F32_STORE: u8 = 0x38;
const OPCODE_F64_STORE: u8 = 0x39;
const OPCODE_I32_STORE8: u8 = 0x3a;
const OPCODE_I32_STORE16: u8 = 0x3b;
const OPCODE_I64_STORE8: u8 = 0x3c;
const OPCODE_I64_STORE16: u8 = 0x3d;
const OPCODE_I64_STORE32: u8 = 0x3e;
const OPCODE_MEMORY_SIZE: u8 = 0x3f;
const OPCODE_MEMORY_GROW: u8 = 0x40;
const OPCODE_I32_CONST: u8 = 0x41;
const OPCODE_I64_CONST: u8 = 0x42;
const OPCODE_F32_CONST: u8 = 0x43;
const OPCODE_F64_CONST: u8 = 0x44;
const OPCODE_I32_EQZ: u8 = 0x45;
const OPCODE_I32_EQ: u8 = 0x46;
const OPCODE_I32_NE: u8 = 0x47;
const OPCODE_I32_LT_S: u8 = 0x48;
const OPCODE_I32_LT_U: u8 = 0x49;
const OPCODE_I32_GT_S: u8 = 0x4a;
const OPCODE_I32_GT_U: u8 = 0x4b;
const OPCODE_I32_LE_S: u8 = 0x4c;
const OPCODE_I32_LE_U: u8 = 0x4d;
const OPCODE_I32_GE_S: u8 = 0x4e;
const OPCODE_I32_GE_U: u8 = 0x4f;
const OPCODE_I64_EQZ: u8 = 0x50;
const OPCODE_I64_EQ: u8 = 0x51;
const OPCODE_I64_NE: u8 = 0x52;
const OPCODE_I64_LT_S: u8 = 0x53;
const OPCODE_I64_LT_U: u8 = 0x54;
const OPCODE_I64_GT_S: u8 = 0x55;
const OPCODE_I64_GT_U: u8 = 0x56;
const OPCODE_I64_LE_S: u8 = 0x57;
const OPCODE_I64_LE_U: u8 = 0x58;
const OPCODE_I64_GE_S: u8 = 0x59;
const OPCODE_I64_GE_U: u8 = 0x5a;
const OPCODE_F32_EQ: u8 = 0x5b;
const OPCODE_F32_NE: u8 = 0x5c;
const OPCODE_F32_LT: u8 = 0x5d;
const OPCODE_F32_GT: u8 = 0x5e;
const OPCODE_F32_LE: u8 = 0x5f;
const OPCODE_F32_GE: u8 = 0x60;
const OPCODE_F64_EQ: u8 = 0x61;
const OPCODE_F64_NE: u8 = 0x62;
const OPCODE_F64_LT: u8 = 0x63;
const OPCODE_F64_GT: u8 = 0x64;
const OPCODE_F64_LE: u8 = 0x65;
const OPCODE_F64_GE: u8 = 0x66;
const OPCODE_I32_CLZ: u8 = 0x67;
const OPCODE_I32_CTZ: u8 = 0x68;
const OPCODE_I32_POPCNT: u8 = 0x69;
const OPCODE_I32_ADD: u8 = 0x6a;
const OPCODE_I32_SUB: u8 = 0x6b;
const OPCODE_I32_MUL: u8 = 0x6c;
const OPCODE_I32_DIV_S: u8 = 0x6d;
const OPCODE_I32_DIV_U: u8 = 0x6e;
const OPCODE_I32_REM_S: u8 = 0x6f;
const OPCODE_I32_REM_U: u8 = 0x70;
const OPCODE_I32_AND: u8 = 0x71;
const OPCODE_I32_OR: u8 = 0x72;
const OPCODE_I32_XOR: u8 = 0x73;
const OPCODE_I32_SHL: u8 = 0x74;
const OPCODE_I32_SHR_S: u8 = 0x75;
const OPCODE_I32_SHR_U: u8 = 0x76;
const OPCODE_I32_ROTL: u8 = 0x77;
const OPCODE_I32_ROTR: u8 = 0x78;
const OPCODE_I64_CLZ: u8 = 0x79;
const OPCODE_I64_CTZ: u8 = 0x7a;
const OPCODE_I64_POPCNT: u8 = 0x7b;
const OPCODE_I64_ADD: u8 = 0x7c;
const OPCODE_I64_SUB: u8 = 0x7d;
const OPCODE_I64_MUL: u8 = 0x7e;
const OPCODE_I64_DIV_S: u8 = 0x7f;
const OPCODE_I64_DIV_U: u8 = 0x80;
const OPCODE_I64_REM_S: u8 = 0x81;
const OPCODE_I64_REM_U: u8 = 0x82;
const OPCODE_I64_AND: u8 = 0x83;
const OPCODE_I64_OR: u8 = 0x84;
const OPCODE_I64_XOR: u8 = 0x85;
const OPCODE_I64_SHL: u8 = 0x86;
const OPCODE_I64_SHR_S: u8 = 0x87;
const OPCODE_I64_SHR_U: u8 = 0x88;
const OPCODE_I64_ROTL: u8 = 0x89;
const OPCODE_I64_ROTR: u8 = 0x8a;
const OPCODE_F32_ABS: u8 = 0x8b;
const OPCODE_F32_NEG: u8 = 0x8c;
const OPCODE_F32_CEIL: u8 = 0x8d;
const OPCODE_F32_FLOOR: u8 = 0x8e;
const OPCODE_F32_TRUNC: u8 = 0x8f;
const OPCODE_F32_NEAREST: u8 = 0x90;
const OPCODE_F32_SQRT: u8 = 0x91;
const OPCODE_F32_ADD: u8 = 0x92;
const OPCODE_F32_SUB: u8 = 0x93;
const OPCODE_F32_MUL: u8 = 0x94;
const OPCODE_F32_DIV: u8 = 0x95;
const OPCODE_F32_MIN: u8 = 0x96;
const OPCODE_F32_MAX: u8 = 0x97;
const OPCODE_F32_COPYSIGN: u8 = 0x98;
const OPCODE_F64_ABS: u8 = 0x99;
const OPCODE_F64_NEG: u8 = 0x9a;
const OPCODE_F64_CEIL: u8 = 0x9b;
const OPCODE_F64_FLOOR: u8 = 0x9c;
const OPCODE_F64_TRUNC: u8 = 0x9d;
const OPCODE_F64_NEAREST: u8 = 0x9e;
const OPCODE_F64_SQRT: u8 = 0x9f;
const OPCODE_F64_ADD: u8 = 0xa0;
const OPCODE_F64_SUB: u8 = 0xa1;
const OPCODE_F64_MUL: u8 = 0xa2;
const OPCODE_F64_DIV: u8 = 0xa3;
const OPCODE_F64_MIN: u8 = 0xa4;
const OPCODE_F64_MAX: u8 = 0xa5;
const OPCODE_F64_COPYSIGN: u8 = 0xa6;
const OPCODE_I32_WRAP_I64: u8 = 0xa7;
const OPCODE_I32_TRUNC_F32_S: u8 = 0xa8;
const OPCODE_I32_TRUNC_F32_U: u8 = 0xa9;
const OPCODE_I32_TRUNC_F64_S: u8 = 0xaa;
const OPCODE_I32_TRUNC_F64_U: u8 = 0xab;
const OPCODE_I64_EXTEND_I32_S: u8 = 0xac;
const OPCODE_I64_EXTEND_I32_U: u8 = 0xad;
const OPCODE_I64_TRUNC_F32_S: u8 = 0xae;
const OPCODE_I64_TRUNC_F32_U: u8 = 0xaf;
const OPCODE_I64_TRUNC_F64_S: u8 = 0xb0;
const OPCODE_I64_TRUNC_F64_U: u8 = 0xb1;
const OPCODE_F32_CONVERT_I32_S: u8 = 0xb2;
const OPCODE_F32_CONVERT_I32_U: u8 = 0xb3;
const OPCODE_F32_CONVERT_I64_S: u8 = 0xb4;
const OPCODE_F32_CONVERT_I64_U: u8 = 0xb5;
const OPCODE_F32_DEMOTE_F64: u8 = 0xb6;
const OPCODE_F64_CONVERT_I32_S: u8 = 0xb7;
const OPCODE_F64_CONVERT_I32_U: u8 = 0xb8;
const OPCODE_F64_CONVERT_I64_S: u8 = 0xb9;
const OPCODE_F64_CONVERT_I64_U: u8 = 0xba;
const OPCODE_F64_PROMOTE_F32: u8 = 0xbb;
const OPCODE_I32_REINTERPRET_F32: u8 = 0xbc;
const OPCODE_I64_REINTERPRET_F64: u8 = 0xbd;
const OPCODE_F32_REINTERPRET_I32: u8 = 0xbe;
const OPCODE_F64_REINTERPRET_I64: u8 = 0xbf;
const OPCODE_I32_EXTEND8_S: u8 = 0xc0;
const OPCODE_I32_EXTEND16_S: u8 = 0xc1;
const OPCODE_I64_EXTEND8_S: u8 = 0xc2;
const OPCODE_I64_EXTEND16_S: u8 = 0xc3;
const OPCODE_I64_EXTEND32_S: u8 = 0xc4;
const OPCODE_REF_NULL: u8 = 0xd0;
const OPCODE_REF_IS_NULL: u8 = 0xd1;
const OPCODE_REF_FUNC: u8 = 0xd2;
const OPCODE_MISC: u8 = 0xfc;
const OPCODE_END: u8 = 0x0b;

const SECTION_MEMORY: u8 = 5;
const SECTION_GLOBAL: u8 = 6;
const WASM_MAX_DATA_SEGMENTS: usize = 8;
#[cfg(test)]
const TEST_RESUME_FUEL: u32 = 1024;
const WASM_BLOCKTYPE_EMPTY: u8 = 0x40;
const CORE_WASM_MAX_TYPES: usize = 24;
const CORE_WASM_MAX_IMPORTS: usize = 16;
const CORE_WASM_MAX_FUNCTIONS: usize = 384;
const CORE_WASM_MAX_GLOBALS: usize = 16;
const CORE_WASM_MAX_PARAMS: usize = 12;
const CORE_WASM_MAX_RESULTS: usize = 1;
const CORE_WASM_VALUE_STACK_CAPACITY: usize = 128;
const CORE_WASM_LOCAL_CAPACITY: usize = 32;
const CORE_WASM_CALL_STACK_CAPACITY: usize = 64;
const CORE_WASM_CONTROL_STACK_CAPACITY: usize = 512;
const CORE_WASM_CONTROL_TARGET_CAPACITY: usize = 320;
const CORE_WASM_CONTROL_TARGET_FRAME_NONE: u8 = u8::MAX;
const CORE_WASM_BR_TABLE_CAPACITY: usize = 64;
const CORE_WASM_TABLE_CAPACITY: usize = 256;
const CORE_WASM_MAX_ELEMENT_SEGMENTS: usize = 8;
const CORE_WASM_DATA_COUNT_NONE: u8 = u8::MAX;
const CORE_WASM_PAGE_SIZE: usize = 64 * 1024;
#[cfg(any(test, target_arch = "arm"))]
const VM_OBJECT_BUDGET_BYTES: usize = 64 * 1024;
#[cfg(test)]
const WASIP1_EVENTTYPE_CLOCK: u8 = 0;
#[cfg(test)]
const WASIP1_EVENT_SIZE: usize = 32;
#[cfg(test)]
pub const WASIP1_FILETYPE_REGULAR_FILE: u8 = 4;
pub const WASIP1_FDSTAT_SIZE: usize = 24;
pub const WASIP1_FDSTAT_FILETYPE_OFFSET: u32 = 0;
pub const WASIP1_FDSTAT_FLAGS_OFFSET: u32 = 2;
pub const WASIP1_FDSTAT_RIGHTS_BASE_OFFSET: u32 = 8;
pub const WASIP1_FDSTAT_RIGHTS_INHERITING_OFFSET: u32 = 16;
const WASIP1_PRESTAT_SIZE: usize = 8;
const WASIP1_PRESTAT_TAG_DIR: u8 = 0;
const WASIP1_PRESTAT_DIR_NAME_LEN_OFFSET: usize = 4;
const WASIP1_FILESTAT_SIZE: usize = 64;
const WASIP1_FILESTAT_FILETYPE_OFFSET: usize = 16;
const WASIP1_FILESTAT_NLINK_OFFSET: usize = 24;
const WASIP1_FILESTAT_SIZE_OFFSET: usize = 32;

pub const GUEST_MEMORY_PAGE_SIZE: usize = CORE_WASM_PAGE_SIZE;
pub const DEFAULT_GUEST_MEMORY_BYTES: usize = CORE_WASM_PAGE_SIZE;

pub struct GuestMemory<'a> {
    bytes: &'a mut [u8],
    committed_pages: u32,
}

impl<'a> GuestMemory<'a> {
    pub fn new(bytes: &'a mut [u8]) -> Self {
        Self {
            bytes,
            committed_pages: 0,
        }
    }

    pub const fn committed_pages(&self) -> u32 {
        self.committed_pages
    }

    pub fn capacity_pages(&self) -> u32 {
        let pages = self.bytes.len() / CORE_WASM_PAGE_SIZE;
        pages.min(u32::MAX as usize) as u32
    }

    pub const fn capacity_bytes(&self) -> usize {
        self.bytes.len()
    }

    pub(super) fn committed_len(&self) -> Result<usize, WasmError> {
        (self.committed_pages as usize)
            .checked_mul(CORE_WASM_PAGE_SIZE)
            .ok_or(WasmError::Truncated)
    }

    pub(super) fn clear(&mut self) {
        self.as_mut_slice().fill(0);
        self.committed_pages = 0;
    }

    pub(super) fn commit_pages(&mut self, pages: u32) -> Result<(), WasmError> {
        if pages > self.capacity_pages() {
            return Err(WasmError::Truncated);
        }
        self.committed_pages = pages;
        Ok(())
    }

    fn commit_initial_layout(&mut self, layout: InitialMemoryLayout) {
        debug_assert!(layout.pages <= self.capacity_pages());
        self.committed_pages = layout.pages;
    }

    fn as_slice(&self) -> &[u8] {
        self.bytes
    }

    fn as_mut_slice(&mut self) -> &mut [u8] {
        self.bytes
    }
}

impl core::ops::Deref for GuestMemory<'_> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.as_slice()
    }
}

impl core::ops::DerefMut for GuestMemory<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.as_mut_slice()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WasmError {
    Truncated,
    Invalid(u16),
    Unsupported(u16),
    UnsupportedOpcode(u8),
    StackOverflow,
    StackUnderflow,
    PendingCall,
    PendingRequired,
    PendingMismatch,
    Trap,
    FuelExhausted,
    PathTooLong,
}

impl WasmError {
    pub const fn diagnostic_code(self) -> u32 {
        match self {
            Self::Truncated => 0x5700_0001,
            Self::Invalid(code) => 0x5701_0000 | code as u32,
            Self::Unsupported(code) => 0x5702_0000 | code as u32,
            Self::UnsupportedOpcode(opcode) => 0x5703_0000 | opcode as u32,
            Self::StackOverflow => 0x5700_0002,
            Self::StackUnderflow => 0x5700_0003,
            Self::PendingCall => 0x5700_0004,
            Self::PendingRequired => 0x5700_0005,
            Self::PendingMismatch => 0x5700_0006,
            Self::Trap => 0x5700_0007,
            Self::FuelExhausted => 0x5700_0008,
            Self::PathTooLong => 0x5700_0009,
        }
    }
}

const fn diagnostic_message_code(message: &'static str) -> u16 {
    let bytes = message.as_bytes();
    let mut code = 0x811c_u32;
    let mut idx = 0usize;
    while idx < bytes.len() {
        code ^= bytes[idx] as u32;
        code = code.wrapping_mul(0x0101);
        idx += 1;
    }
    (code & 0x0000_ffff) as u16
}

macro_rules! invalid {
    ($message:literal) => {{
        const CODE: u16 = diagnostic_message_code($message);
        WasmError::Invalid(CODE)
    }};
}

macro_rules! unsupported {
    ($message:literal) => {{
        const CODE: u16 = diagnostic_message_code($message);
        WasmError::Unsupported(CODE)
    }};
}

macro_rules! diagnostic {
    ($message:literal) => {{
        const CODE: u16 = diagnostic_message_code($message);
        CODE
    }};
}

#[path = "poll.rs"]
mod poll;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ValueKind {
    I32,
    I64,
    F32,
    F64,
    FuncRef,
}

impl ValueKind {
    fn decode(byte: u8) -> Result<Self, WasmError> {
        match byte {
            VALTYPE_I32 => Ok(Self::I32),
            VALTYPE_I64 => Ok(Self::I64),
            VALTYPE_F32 => Ok(Self::F32),
            VALTYPE_F64 => Ok(Self::F64),
            VALTYPE_FUNCREF => Ok(Self::FuncRef),
            _ => Err(unsupported!("unsupported core value type")),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Value {
    I32(u32),
    I64(u64),
    F32(u32),
    F64(u64),
    FuncRef(u32),
}

impl Value {
    const fn zero(kind: ValueKind) -> Self {
        match kind {
            ValueKind::I32 => Self::I32(0),
            ValueKind::I64 => Self::I64(0),
            ValueKind::F32 => Self::F32(0),
            ValueKind::F64 => Self::F64(0),
            ValueKind::FuncRef => Self::FuncRef(u32::MAX),
        }
    }

    fn kind(self) -> ValueKind {
        match self {
            Self::I32(_) => ValueKind::I32,
            Self::I64(_) => ValueKind::I64,
            Self::F32(_) => ValueKind::F32,
            Self::F64(_) => ValueKind::F64,
            Self::FuncRef(_) => ValueKind::FuncRef,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct FuncType {
    params: [ValueKind; CORE_WASM_MAX_PARAMS],
    param_count: usize,
    results: [ValueKind; CORE_WASM_MAX_RESULTS],
    result_count: usize,
}

impl FuncType {
    const EMPTY: Self = Self {
        params: [ValueKind::I32; CORE_WASM_MAX_PARAMS],
        param_count: 0,
        results: [ValueKind::I32; CORE_WASM_MAX_RESULTS],
        result_count: 0,
    };
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Wasip1Row {
    FdWrite,
    FdRead,
    FdFdstatGet,
    FdPrestatGet,
    FdPrestatDirName,
    FdFilestatGet,
    FdClose,
    FdReaddir,
    ClockResGet,
    ClockTimeGet,
    PollOneoff,
    RandomGet,
    PathOpen,
    PathFilestatGet,
    ArgsSizesGet,
    ArgsGet,
    EnvironSizesGet,
    EnvironGet,
    ProcExit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImportPlanDiagnostics {
    import_count: u16,
}

impl ImportPlanDiagnostics {
    pub const fn import_count(self) -> u16 {
        self.import_count
    }
}

#[derive(Clone, Copy)]
struct ImportPlan {
    entries: [Option<Wasip1Row>; CORE_WASM_MAX_IMPORTS],
    import_count: u16,
}

impl ImportPlan {
    const fn empty() -> Self {
        Self {
            entries: [None; CORE_WASM_MAX_IMPORTS],
            import_count: 0,
        }
    }

    fn push(
        &mut self,
        function_index: usize,
        row: Wasip1Row,
        ty: FuncType,
    ) -> Result<(), WasmError> {
        row.validate_signature(ty)?;
        let Some(slot) = self.entries.get_mut(function_index) else {
            return Err(unsupported!("too many core wasm imports"));
        };
        *slot = Some(row);
        self.import_count = self
            .import_count
            .checked_add(1)
            .ok_or(unsupported!("too many core wasm imports"))?;
        Ok(())
    }

    fn entry(&self, function_index: u32) -> Result<Wasip1Row, WasmError> {
        self.entries
            .get(function_index as usize)
            .copied()
            .flatten()
            .ok_or(invalid!("missing import plan row"))
    }

    const fn diagnostics(&self) -> ImportPlanDiagnostics {
        ImportPlanDiagnostics {
            import_count: self.import_count,
        }
    }
}

impl Wasip1Row {
    const fn from_import(name: Wasip1ImportName) -> Option<Self> {
        match name {
            Wasip1ImportName::FdWrite => Some(Self::FdWrite),
            Wasip1ImportName::FdRead => Some(Self::FdRead),
            Wasip1ImportName::FdFdstatGet => Some(Self::FdFdstatGet),
            Wasip1ImportName::FdPrestatGet => Some(Self::FdPrestatGet),
            Wasip1ImportName::FdPrestatDirName => Some(Self::FdPrestatDirName),
            Wasip1ImportName::FdFilestatGet => Some(Self::FdFilestatGet),
            Wasip1ImportName::FdClose => Some(Self::FdClose),
            Wasip1ImportName::FdReaddir => Some(Self::FdReaddir),
            Wasip1ImportName::ClockResGet => Some(Self::ClockResGet),
            Wasip1ImportName::ClockTimeGet => Some(Self::ClockTimeGet),
            Wasip1ImportName::PollOneoff => Some(Self::PollOneoff),
            Wasip1ImportName::RandomGet => Some(Self::RandomGet),
            Wasip1ImportName::PathOpen => Some(Self::PathOpen),
            Wasip1ImportName::PathFilestatGet => Some(Self::PathFilestatGet),
            Wasip1ImportName::ArgsSizesGet => Some(Self::ArgsSizesGet),
            Wasip1ImportName::ArgsGet => Some(Self::ArgsGet),
            Wasip1ImportName::EnvironSizesGet => Some(Self::EnvironSizesGet),
            Wasip1ImportName::EnvironGet => Some(Self::EnvironGet),
            Wasip1ImportName::ProcExit => Some(Self::ProcExit),
            _ => None,
        }
    }

    fn validate_signature(self, ty: FuncType) -> Result<(), WasmError> {
        match self {
            Self::FdWrite => {
                Interpreter::expect_import_signature(
                    ty,
                    &[
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                    ],
                    1,
                    diagnostic!("fd_write import signature mismatch"),
                )?;
                Ok(())
            }
            Self::FdRead => {
                Interpreter::expect_import_signature(
                    ty,
                    &[
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                    ],
                    1,
                    diagnostic!("fd_read import signature mismatch"),
                )?;
                Ok(())
            }
            Self::FdFdstatGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I32],
                    1,
                    diagnostic!("fd_fdstat_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::FdPrestatGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I32],
                    1,
                    diagnostic!("fd_prestat_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::FdPrestatDirName => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I32, ValueKind::I32],
                    1,
                    diagnostic!("fd_prestat_dir_name import signature mismatch"),
                )?;
                Ok(())
            }
            Self::FdFilestatGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I32],
                    1,
                    diagnostic!("fd_filestat_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::FdClose => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32],
                    1,
                    diagnostic!("fd_close import signature mismatch"),
                )?;
                Ok(())
            }
            Self::FdReaddir => {
                Interpreter::expect_import_signature(
                    ty,
                    &[
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I64,
                        ValueKind::I32,
                    ],
                    1,
                    diagnostic!("fd_readdir import signature mismatch"),
                )?;
                Ok(())
            }
            Self::ClockResGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I32],
                    1,
                    diagnostic!("clock_res_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::ClockTimeGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I64, ValueKind::I32],
                    1,
                    diagnostic!("clock_time_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::PollOneoff => {
                Interpreter::expect_import_signature(
                    ty,
                    &[
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                    ],
                    1,
                    diagnostic!("poll_oneoff import signature mismatch"),
                )?;
                Ok(())
            }
            Self::RandomGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I32],
                    1,
                    diagnostic!("random_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::PathOpen => {
                Interpreter::expect_import_signature(
                    ty,
                    &[
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I64,
                        ValueKind::I64,
                        ValueKind::I32,
                        ValueKind::I32,
                    ],
                    1,
                    diagnostic!("path_open import signature mismatch"),
                )?;
                Ok(())
            }
            Self::PathFilestatGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                        ValueKind::I32,
                    ],
                    1,
                    diagnostic!("path_filestat_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::ArgsSizesGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I32],
                    1,
                    diagnostic!("args_sizes_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::ArgsGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I32],
                    1,
                    diagnostic!("args_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::EnvironSizesGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I32],
                    1,
                    diagnostic!("environ_sizes_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::EnvironGet => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32, ValueKind::I32],
                    1,
                    diagnostic!("environ_get import signature mismatch"),
                )?;
                Ok(())
            }
            Self::ProcExit => {
                Interpreter::expect_import_signature(
                    ty,
                    &[ValueKind::I32],
                    0,
                    diagnostic!("proc_exit import signature mismatch"),
                )?;
                Ok(())
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct MemoryGrowEvent {
    pub(super) previous_pages: u32,
    pub(super) requested_pages: u32,
    pub(super) max_pages: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExecutionEvent {
    Wasip1Call,
    MemoryGrow(MemoryGrowEvent),
    Done,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum VmEvent {
    FdWrite(FdWriteCall),
    FdRead(FdReadCall),
    FdFdstatGet(FdRequestCall),
    FdPrestatGet(FdRequestCall),
    FdPrestatDirName(FdPrestatDirNameCall),
    FdFilestatGet(FdRequestCall),
    FdClose(FdRequestCall),
    ClockResGet(ClockResGetCall),
    ClockTimeGet(ClockTimeGetCall),
    PollOneoff(PollOneoffCall),
    RandomGet(RandomGetCall),
    PathOpen(PathOpenCall),
    PathFilestatGet(PathFilestatGetCall),
    FdReaddir(FdReaddirCall),
    ArgsSizesGet(ArgsSizesGetCall),
    ArgsGet(ArgsGetCall),
    EnvironSizesGet(EnvironSizesGetCall),
    EnvironGet(EnvironGetCall),
    MemoryGrow(MemoryGrowEvent),
    BudgetExpired(BudgetExpired),
    Exit(u32),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PendingWasip1Call {
    FdWrite(FdWriteCall),
    FdRead(FdReadCall),
    FdFdstatGet(FdRequestCall),
    FdPrestatGet(FdRequestCall),
    FdPrestatDirName(FdPrestatDirNameCall),
    FdFilestatGet(FdRequestCall),
    FdClose(FdRequestCall),
    FdReaddir(FdReaddirCall),
    ClockResGet(ClockResGetCall),
    ClockTimeGet(ClockTimeGetCall),
    PollOneoff(PollOneoffCall),
    RandomGet(RandomGetCall),
    PathOpen(PathOpenCall),
    PathFilestatGet(PathFilestatGetCall),
    ArgsSizesGet(ArgsSizesGetCall),
    ArgsGet(ArgsGetCall),
    EnvironSizesGet(EnvironSizesGetCall),
    EnvironGet(EnvironGetCall),
    ProcExit(u32),
}

impl PendingWasip1Call {
    const fn result_count(self) -> usize {
        match self {
            Self::ProcExit(_) => 0,
            _ => 1,
        }
    }

    const fn into_event(self) -> VmEvent {
        match self {
            Self::FdWrite(call) => VmEvent::FdWrite(call),
            Self::FdRead(call) => VmEvent::FdRead(call),
            Self::FdFdstatGet(call) => VmEvent::FdFdstatGet(call),
            Self::FdPrestatGet(call) => VmEvent::FdPrestatGet(call),
            Self::FdPrestatDirName(call) => VmEvent::FdPrestatDirName(call),
            Self::FdFilestatGet(call) => VmEvent::FdFilestatGet(call),
            Self::FdClose(call) => VmEvent::FdClose(call),
            Self::FdReaddir(call) => VmEvent::FdReaddir(call),
            Self::ClockResGet(call) => VmEvent::ClockResGet(call),
            Self::ClockTimeGet(call) => VmEvent::ClockTimeGet(call),
            Self::PollOneoff(call) => VmEvent::PollOneoff(call),
            Self::RandomGet(call) => VmEvent::RandomGet(call),
            Self::PathOpen(call) => VmEvent::PathOpen(call),
            Self::PathFilestatGet(call) => VmEvent::PathFilestatGet(call),
            Self::ArgsSizesGet(call) => VmEvent::ArgsSizesGet(call),
            Self::ArgsGet(call) => VmEvent::ArgsGet(call),
            Self::EnvironSizesGet(call) => VmEvent::EnvironSizesGet(call),
            Self::EnvironGet(call) => VmEvent::EnvironGet(call),
            Self::ProcExit(code) => VmEvent::Exit(code),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PathOpenCall {
    fd: u8,
    path_ptr: u32,
    path_len: u32,
    rights_base: u64,
    open_flags: u32,
    fd_flags: u32,
    opened_fd_ptr: u32,
}

impl PathOpenCall {
    pub(super) const fn fd(self) -> u8 {
        self.fd
    }

    pub(super) const fn rights_base(self) -> u64 {
        self.rights_base
    }
    pub(super) const fn open_flags(self) -> u32 {
        self.open_flags
    }
    pub(super) const fn fd_flags(self) -> u32 {
        self.fd_flags
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PathFilestatGetCall {
    fd: u8,
    flags: u32,
    path_ptr: u32,
    path_len: u32,
    stat_ptr: u32,
}

impl PathFilestatGetCall {
    pub(super) const fn fd(self) -> u8 {
        self.fd
    }

    pub(super) const fn flags(self) -> u32 {
        self.flags
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FdReaddirCall {
    fd: u8,
    buf: u32,
    buf_len: u32,
    cookie: u64,
    bufused: u32,
}

impl FdReaddirCall {
    pub(super) const fn fd(self) -> u8 {
        self.fd
    }

    pub(super) const fn cookie(self) -> u64 {
        self.cookie
    }

    pub(super) const fn max_len(self) -> usize {
        self.buf_len as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FdPrestatDirNameCall {
    fd: u8,
    path_ptr: u32,
    path_len: u32,
}

impl FdPrestatDirNameCall {
    pub(super) const fn fd(self) -> u8 {
        self.fd
    }

    pub(super) const fn max_len(self) -> usize {
        self.path_len as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PathBytes {
    bytes: [u8; WASIP1_PATH_CHUNK_CAPACITY],
    len: usize,
}

impl PathBytes {
    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.split_at(self.len).0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FdStat {
    filetype: u8,
    flags: u16,
    rights_base: u64,
    rights_inheriting: u64,
}

impl FdStat {
    pub const fn new(filetype: u8, flags: u16, rights_base: u64, rights_inheriting: u64) -> Self {
        Self {
            filetype,
            flags,
            rights_base,
            rights_inheriting,
        }
    }

    pub const fn filetype(self) -> u8 {
        self.filetype
    }

    pub const fn flags(self) -> u16 {
        self.flags
    }

    pub const fn rights_base(self) -> u64 {
        self.rights_base
    }

    pub const fn rights_inheriting(self) -> u64 {
        self.rights_inheriting
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FileStat {
    filetype: u8,
    size: u64,
}

impl FileStat {
    pub const fn new(filetype: u8, size: u64) -> Self {
        Self { filetype, size }
    }

    pub const fn filetype(self) -> u8 {
        self.filetype
    }

    pub const fn size(self) -> u64 {
        self.size
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FdReadCall {
    fd: u8,
    iovs: u32,
    iovs_len: u32,
    nread: u32,
}

impl FdReadCall {
    pub(super) const fn fd(self) -> u8 {
        self.fd
    }

    #[cfg(test)]
    const fn iovs(self) -> u32 {
        self.iovs
    }

    #[cfg(test)]
    const fn iovs_len(self) -> u32 {
        self.iovs_len
    }

    #[cfg(test)]
    const fn nread(self) -> u32 {
        self.nread
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FdRequestCall {
    fd: u8,
    out_ptr: u32,
}

impl FdRequestCall {
    pub(super) const fn fd(self) -> u8 {
        self.fd
    }

    #[cfg(test)]
    const fn out_ptr(self) -> u32 {
        self.out_ptr
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ClockResGetCall {
    clock_id: u32,
    resolution_ptr: u32,
}

impl ClockResGetCall {
    pub(super) const fn clock_id(self) -> u32 {
        self.clock_id
    }

    #[cfg(test)]
    const fn resolution_ptr(self) -> u32 {
        self.resolution_ptr
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ClockTimeGetCall {
    clock_id: u32,
    precision: u64,
    time_ptr: u32,
}

impl ClockTimeGetCall {
    pub(super) const fn clock_id(self) -> u32 {
        self.clock_id
    }

    pub(super) const fn precision(self) -> u64 {
        self.precision
    }

    #[cfg(test)]
    const fn time_ptr(self) -> u32 {
        self.time_ptr
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct RandomGetCall {
    buf: u32,
    buf_len: u32,
}

impl RandomGetCall {
    #[cfg(test)]
    const fn buf(self) -> u32 {
        self.buf
    }

    pub(super) const fn buf_len(self) -> u32 {
        self.buf_len
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ArgsSizesGetCall {
    argc_ptr: u32,
    argv_buf_size_ptr: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct ArgsGetCall {
    argv: u32,
    argv_buf: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EnvironSizesGetCall {
    environ_count_ptr: u32,
    environ_buf_size_ptr: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct EnvironGetCall {
    environ: u32,
    environ_buf: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CodeBody<'a> {
    body: &'a [u8],
    code_start: u32,
    local_count: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Instr {
    Nop,
    Simple(u8),
    U32(u8, u32),
    CallIndirect { type_index: u32, table_index: u32 },
    Mem { opcode: u8, offset: u32 },
    I32Const(u32),
    I64Const(u64),
    F32Const(u32),
    F64Const(u64),
    BrTable(BrTableInstr),
    Misc(MiscInstr),
    Block(ControlInstr),
    Loop(ControlInstr),
    If(ControlInstr),
    Else,
    End,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ControlInstr {
    result_count: usize,
    result_kind: ValueKind,
    else_pos: u32,
    end_pos: u32,
}

impl ControlInstr {
    const NONE: u32 = u32::MAX;

    const fn new(result_count: usize, result_kind: ValueKind) -> Self {
        Self {
            result_count,
            result_kind,
            else_pos: Self::NONE,
            end_pos: Self::NONE,
        }
    }

    const fn else_pos(self) -> usize {
        if self.else_pos == Self::NONE {
            usize::MAX
        } else {
            self.else_pos as usize
        }
    }

    fn end(self) -> Result<usize, WasmError> {
        if self.end_pos == Self::NONE {
            Err(invalid!("decoded control instruction missing end"))
        } else {
            Ok(self.end_pos as usize)
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct CoreControlTarget {
    start_pos: u32,
    else_pos: u32,
    end_pos: u32,
}

impl CoreControlTarget {
    const NONE: u32 = u32::MAX;
    const EMPTY: Self = Self {
        start_pos: 0,
        else_pos: Self::NONE,
        end_pos: 0,
    };

    fn new(start_pos: usize) -> Result<Self, WasmError> {
        Ok(Self {
            start_pos: u32::try_from(start_pos)
                .map_err(|_| unsupported!("core wasm body too large"))?,
            else_pos: Self::NONE,
            end_pos: Self::NONE,
        })
    }

    const fn start(self) -> usize {
        self.start_pos as usize
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BrTableInstr {
    labels: [u16; CORE_WASM_BR_TABLE_CAPACITY],
    label_count: u8,
    default: u16,
}

impl BrTableInstr {
    const EMPTY: Self = Self {
        labels: [0; CORE_WASM_BR_TABLE_CAPACITY],
        label_count: 0,
        default: 0,
    };

    const fn selected_depth(self, selected: usize) -> usize {
        if selected < self.label_count as usize {
            self.labels[selected] as usize
        } else {
            self.default as usize
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MiscInstr {
    MemoryInit { data_index: usize },
    DataDrop { data_index: usize },
    MemoryCopy,
    MemoryFill,
    TableInit { elem_index: usize, table_index: u32 },
    ElemDrop { elem_index: usize },
    TableCopy { dst_table: u32, src_table: u32 },
    TableGrow { table_index: u32 },
    TableSize { table_index: u32 },
    TableFill { table_index: u32 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct DataSegment<'a> {
    active: bool,
    offset: u32,
    bytes: &'a [u8],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ElementSegment<'a> {
    // Function indices are immutable, validated bytes in the borrowed module.
    // Only the instantiated table needs mutable storage for all table slots.
    functions: &'a [u8],
    function_count: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Global {
    kind: ValueKind,
    mutable: bool,
    initial: Value,
}

// Each local stores its payload and exactly one type tag. Keeping the tags
// separate avoids the alignment padding of a full Value in every frame slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct LocalValues {
    words: [u64; CORE_WASM_LOCAL_CAPACITY],
    kinds: [ValueKind; CORE_WASM_LOCAL_CAPACITY],
}
impl LocalValues {
    const fn empty() -> Self {
        Self {
            words: [0; CORE_WASM_LOCAL_CAPACITY],
            kinds: [ValueKind::I32; CORE_WASM_LOCAL_CAPACITY],
        }
    }
    fn get(&self, index: usize) -> Option<Value> {
        let word = *self.words.get(index)?;
        Some(match self.kinds[index] {
            ValueKind::I32 => Value::I32(word as u32),
            ValueKind::I64 => Value::I64(word),
            ValueKind::F32 => Value::F32(word as u32),
            ValueKind::F64 => Value::F64(word),
            ValueKind::FuncRef => Value::FuncRef(word as u32),
        })
    }
    fn initialize(&mut self, index: usize, value: Value) -> Result<(), WasmError> {
        let word = self.words.get_mut(index).ok_or(WasmError::StackOverflow)?;
        *word = match value {
            Value::I32(v) | Value::F32(v) | Value::FuncRef(v) => v as u64,
            Value::I64(v) | Value::F64(v) => v,
        };
        self.kinds[index] = value.kind();
        Ok(())
    }
    fn initialize_range(
        &mut self,
        range: core::ops::Range<usize>,
        value: Value,
    ) -> Result<(), WasmError> {
        if range.start > range.end || range.end > CORE_WASM_LOCAL_CAPACITY {
            return Err(WasmError::StackOverflow);
        }
        for index in range {
            self.initialize(index, value)?;
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Frame<'a> {
    code: &'a [u8],
    pc: usize,
    locals: LocalValues,
    local_count: usize,
    control_base: usize,
    control_len: usize,
}

impl<'a> Frame<'a> {
    fn empty() -> Self {
        Self {
            code: &[],
            pc: 0,
            locals: LocalValues::empty(),
            local_count: 0,
            control_base: 0,
            control_len: 0,
        }
    }
}

type Frames<'a> = [Frame<'a>; CORE_WASM_CALL_STACK_CAPACITY];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PendingExecution {
    Wasip1(PendingWasip1Call),
    MemoryGrow(MemoryGrowEvent),
}

#[derive(Clone, Copy)]
enum Wasip1Result {
    None,
    I32(u32),
}

impl Wasip1Result {
    const fn count(self) -> usize {
        match self {
            Self::None => 0,
            Self::I32(_) => 1,
        }
    }
}

#[derive(Clone, Copy)]
struct PreparedWasip1Completion {
    call: PendingWasip1Call,
    result: Wasip1Result,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WasiVectorLayout {
    count: u8,
    bytes: u8,
}

impl WasiVectorLayout {
    fn arguments(count: u32, bytes: u32) -> Result<Self, WasmError> {
        let layout = Self::bounded(count, bytes)?;
        if layout.count > layout.bytes {
            return Err(invalid!("argument sizes cannot describe canonical strings"));
        }
        Ok(layout)
    }

    fn environment(count: u32, bytes: u32) -> Result<Self, WasmError> {
        let layout = Self::bounded(count, bytes)?;
        let minimum = layout
            .count
            .checked_mul(3)
            .ok_or(invalid!("environment size count overflow"))?;
        if minimum > layout.bytes {
            return Err(invalid!(
                "environment sizes cannot describe canonical entries"
            ));
        }
        Ok(layout)
    }

    fn bounded(count: u32, bytes: u32) -> Result<Self, WasmError> {
        let count = u8::try_from(count)
            .map_err(|_| unsupported!("WASI vector count exceeds compact capacity"))?;
        let bytes = u8::try_from(bytes)
            .map_err(|_| unsupported!("WASI vector bytes exceed compact capacity"))?;
        if bytes as usize > WASIP1_IO_CHUNK_CAPACITY {
            return Err(unsupported!(
                "WASI vector bytes exceed transport payload capacity"
            ));
        }
        Ok(Self { count, bytes })
    }

    fn matches(self, count: usize, bytes: usize) -> bool {
        count == self.count as usize && bytes == self.bytes as usize
    }
}

#[derive(Clone, Copy)]
pub(super) struct Module<'a> {
    types: [FuncType; CORE_WASM_MAX_TYPES],
    type_count: usize,
    import_type_indices: [u32; CORE_WASM_MAX_IMPORTS],
    import_plan: ImportPlan,
    import_count: usize,
    function_type_indices: [u32; CORE_WASM_MAX_FUNCTIONS],
    function_count: usize,
    globals: [Option<Global>; CORE_WASM_MAX_GLOBALS],
    global_count: usize,
    code_bodies: [Option<CodeBody<'a>>; CORE_WASM_MAX_FUNCTIONS],
    data_segments: [Option<DataSegment<'a>>; WASM_MAX_DATA_SEGMENTS],
    declared_data_count: u8,
    element_segments: [Option<ElementSegment<'a>>; CORE_WASM_MAX_ELEMENT_SEGMENTS],
    table_functions: [u32; CORE_WASM_TABLE_CAPACITY],
    element_active_mask: u8,
    table_min: usize,
    table_max: usize,
    table_present: bool,
    start_function_index: u32,
    memory_min_pages: u32,
    memory_max_pages: u32,
    memory_present: bool,
}

pub(super) struct Interpreter<'a> {
    module: Module<'a>,
    frames: Frames<'a>,
    frame_len: usize,
    values: [Value; CORE_WASM_VALUE_STACK_CAPACITY],
    value_len: usize,
    globals: [Value; CORE_WASM_MAX_GLOBALS],
    global_kinds: [ValueKind; CORE_WASM_MAX_GLOBALS],
    global_mutable: [bool; CORE_WASM_MAX_GLOBALS],
    global_count: usize,
    memory: GuestMemory<'a>,
    data_dropped: [bool; WASM_MAX_DATA_SEGMENTS],
    element_dropped: [bool; CORE_WASM_MAX_ELEMENT_SEGMENTS],
    table_functions: [u32; CORE_WASM_TABLE_CAPACITY],
    table_size: usize,
    controls: [ControlFrame; CORE_WASM_CONTROL_STACK_CAPACITY],
    control_len: usize,
    control_targets: [CoreControlTarget; CORE_WASM_CONTROL_TARGET_CAPACITY],
    control_target_count: usize,
    control_target_frame: u8,
    pending: Option<PendingExecution>,
    done: bool,
}

pub(super) struct Vm<'a> {
    core: Interpreter<'a>,
    args_layout: Option<WasiVectorLayout>,
    environ_layout: Option<WasiVectorLayout>,
    state: VmState,
}

#[derive(Clone, Copy)]
enum VmState {
    Running,
    Exited(u32),
    Faulted(WasmError),
}

#[cfg(target_arch = "arm")]
const _: () = assert!(core::mem::size_of::<Vm<'static>>() <= VM_OBJECT_BUDGET_BYTES);
const _: () = assert!(!core::mem::needs_drop::<Vm<'static>>());

static EMPTY_MODULE: Module<'static> = Module::empty();

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct FdWriteCall {
    fd: u8,
    iovs: u32,
    iovs_len: u32,
    nwritten: u32,
}

impl FdWriteCall {
    pub(super) const fn fd(self) -> u8 {
        self.fd
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct PollOneoffCall {
    in_ptr: u32,
    out_ptr: u32,
    nsubscriptions: u32,
    nevents: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ControlKind {
    Block,
    Loop,
    If,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct ControlFrame {
    kind: ControlKind,
    result_kind: ValueKind,
    result_count: u8,
    stack_height: u8,
    start_pos: u32,
    end_pos: u32,
}

impl ControlFrame {
    const EMPTY: Self = Self {
        kind: ControlKind::Block,
        result_kind: ValueKind::I32,
        stack_height: 0,
        result_count: 0,
        start_pos: 0,
        end_pos: 0,
    };

    fn new(
        kind: ControlKind,
        start_pos: usize,
        end_pos: usize,
        result_count: usize,
        result_kind: ValueKind,
        stack_height: usize,
    ) -> Result<Self, WasmError> {
        Ok(Self {
            kind,
            result_kind,
            result_count: u8::try_from(result_count)
                .map_err(|_| unsupported!("core control result count too large"))?,
            stack_height: u8::try_from(stack_height)
                .map_err(|_| unsupported!("core value stack too deep"))?,
            start_pos: u32::try_from(start_pos)
                .map_err(|_| unsupported!("core wasm body too large"))?,
            end_pos: u32::try_from(end_pos)
                .map_err(|_| unsupported!("core wasm body too large"))?,
        })
    }

    const fn result_count(self) -> usize {
        self.result_count as usize
    }

    const fn stack_height(self) -> usize {
        self.stack_height as usize
    }

    const fn start_pos(self) -> usize {
        self.start_pos as usize
    }

    const fn end_next_pos(self) -> usize {
        self.end_pos as usize + 1
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct InlinePayload {
    bytes: [u8; WASIP1_IO_CHUNK_CAPACITY],
    len: u8,
}

impl InlinePayload {
    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.split_at(self.len as usize).0
    }
}

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn is_empty(&self) -> bool {
        self.pos == self.bytes.len()
    }

    fn read_u8(&mut self) -> Result<u8, WasmError> {
        let byte = *self.bytes.get(self.pos).ok_or(WasmError::Truncated)?;
        self.pos += 1;
        Ok(byte)
    }

    fn read_bytes(&mut self, len: usize) -> Result<&'a [u8], WasmError> {
        let end = self.pos.checked_add(len).ok_or(WasmError::Truncated)?;
        let slice = self.bytes.get(self.pos..end).ok_or(WasmError::Truncated)?;
        self.pos = end;
        Ok(slice)
    }

    fn read_fixed_u32(&mut self) -> Result<u32, WasmError> {
        let bytes = self.read_bytes(4)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn read_fixed_u64(&mut self) -> Result<u64, WasmError> {
        let bytes = self.read_bytes(8)?;
        Ok(u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    fn read_name(&mut self) -> Result<&'a [u8], WasmError> {
        let len = self.read_var_u32()? as usize;
        self.read_bytes(len)
    }

    fn read_var_u32(&mut self) -> Result<u32, WasmError> {
        let mut shift = 0u32;
        let mut value = 0u32;
        loop {
            if shift >= 35 {
                return Err(invalid!("u32 leb too wide"));
            }
            let byte = self.read_u8()?;
            if shift == 28 && byte & 0xf0 != 0 {
                return Err(invalid!("u32 leb exceeds value width"));
            }
            value |= ((byte & 0x7f) as u32) << shift;
            if byte & 0x80 == 0 {
                return Ok(value);
            }
            shift += 7;
        }
    }

    fn read_var_i32(&mut self) -> Result<i32, WasmError> {
        let mut shift = 0u32;
        let mut value = 0i32;
        let mut byte;
        loop {
            if shift >= 35 {
                return Err(invalid!("i32 leb too wide"));
            }
            byte = self.read_u8()?;
            if shift == 28 {
                let payload = byte & 0x7f;
                let unused = payload & 0x70;
                if (payload & 0x08 == 0 && unused != 0) || (payload & 0x08 != 0 && unused != 0x70) {
                    return Err(invalid!("i32 leb exceeds value width"));
                }
            }
            value |= ((byte & 0x7f) as i32) << shift;
            shift += 7;
            if byte & 0x80 == 0 {
                break;
            }
        }
        if shift < 32 && (byte & 0x40) != 0 {
            value |= (!0i32) << shift;
        }
        Ok(value)
    }

    fn read_var_i64(&mut self) -> Result<i64, WasmError> {
        let mut shift = 0u32;
        let mut value = 0i64;
        let mut byte;
        loop {
            if shift >= 70 {
                return Err(invalid!("i64 leb too wide"));
            }
            byte = self.read_u8()?;
            if shift == 63 && !matches!(byte & 0x7f, 0x00 | 0x7f) {
                return Err(invalid!("i64 leb exceeds value width"));
            }
            value |= ((byte & 0x7f) as i64) << shift;
            shift += 7;
            if byte & 0x80 == 0 {
                break;
            }
        }
        if shift < 64 && (byte & 0x40) != 0 {
            value |= (!0i64) << shift;
        }
        Ok(value)
    }
}

fn core_section_rank(section_id: u8) -> Result<u8, WasmError> {
    match section_id {
        SECTION_TYPE => Ok(1),
        SECTION_IMPORT => Ok(2),
        SECTION_FUNCTION => Ok(3),
        SECTION_TABLE => Ok(4),
        SECTION_MEMORY => Ok(5),
        SECTION_GLOBAL => Ok(6),
        SECTION_EXPORT => Ok(7),
        SECTION_START => Ok(8),
        SECTION_ELEMENT => Ok(9),
        SECTION_DATA_COUNT => Ok(10),
        SECTION_CODE => Ok(11),
        SECTION_DATA => Ok(12),
        _ => Err(unsupported!("unsupported core wasm section")),
    }
}

impl<'a> Module<'a> {
    const fn empty() -> Self {
        Self {
            types: [FuncType::EMPTY; CORE_WASM_MAX_TYPES],
            type_count: 0,
            import_type_indices: [0; CORE_WASM_MAX_IMPORTS],
            import_plan: ImportPlan::empty(),
            import_count: 0,
            function_type_indices: [0; CORE_WASM_MAX_FUNCTIONS],
            function_count: 0,
            globals: [None; CORE_WASM_MAX_GLOBALS],
            global_count: 0,
            code_bodies: [None; CORE_WASM_MAX_FUNCTIONS],
            data_segments: [None; WASM_MAX_DATA_SEGMENTS],
            declared_data_count: CORE_WASM_DATA_COUNT_NONE,
            element_segments: [None; CORE_WASM_MAX_ELEMENT_SEGMENTS],
            table_functions: [u32::MAX; CORE_WASM_TABLE_CAPACITY],
            element_active_mask: 0,
            table_min: 0,
            table_max: 0,
            table_present: false,
            start_function_index: u32::MAX,
            memory_min_pages: 0,
            memory_max_pages: 0,
            memory_present: false,
        }
    }

    /// # Safety
    ///
    /// `dst` must point to aligned writable storage for `Self` that is not read
    /// or dropped unless this function returns `Ok(())`.
    unsafe fn parse_in_place(dst: *mut Self, bytes: &'a [u8]) -> Result<(), WasmError> {
        // SAFETY: the caller owns valid unpublished storage. Copying
        // `EMPTY_MODULE` establishes a fully initialized `Module` before
        // `parse_from` obtains the only mutable reference to it.
        unsafe {
            core::ptr::copy_nonoverlapping(
                core::ptr::addr_of!(EMPTY_MODULE).cast::<Self>(),
                dst,
                1,
            );
            (&mut *dst).parse_from(bytes)?;
        }
        Ok(())
    }

    fn parse_from(&mut self, bytes: &'a [u8]) -> Result<(), WasmError> {
        let mut reader = Reader::new(bytes);
        if reader.read_bytes(4)? != WASM_MAGIC {
            return Err(invalid!("invalid wasm magic"));
        }
        if reader.read_bytes(4)? != WASM_VERSION {
            return Err(invalid!("unsupported wasm version"));
        }

        let mut saw_export = false;
        let mut last_section_rank = 0;

        while !reader.is_empty() {
            let section_id = reader.read_u8()?;
            if section_id != SECTION_CUSTOM {
                let section_rank = core_section_rank(section_id)?;
                if section_rank <= last_section_rank {
                    return Err(invalid!("core wasm section order invalid or duplicated"));
                }
                last_section_rank = section_rank;
            }
            let section_len = reader.read_var_u32()? as usize;
            let section_bytes = reader.read_bytes(section_len)?;
            let mut section = Reader::new(section_bytes);
            match section_id {
                SECTION_TYPE => self.parse_core_type_section(&mut section)?,
                SECTION_IMPORT => self.parse_core_import_section(&mut section)?,
                SECTION_FUNCTION => self.parse_core_function_section(&mut section)?,
                SECTION_TABLE => self.parse_core_table_section(&mut section)?,
                SECTION_MEMORY => self.parse_core_memory_section(&mut section)?,
                SECTION_GLOBAL => self.parse_core_global_section(&mut section)?,
                SECTION_EXPORT => {
                    self.parse_core_export_section(&mut section)?;
                    saw_export = true;
                }
                SECTION_ELEMENT => self.parse_core_element_section(&mut section)?,
                SECTION_DATA_COUNT => self.parse_core_data_count_section(&mut section)?,
                SECTION_CODE => self.parse_core_code_section(&mut section)?,
                SECTION_DATA => self.parse_core_data_section(&mut section)?,
                SECTION_CUSTOM => {
                    let remaining = section
                        .bytes
                        .len()
                        .checked_sub(section.pos)
                        .ok_or(WasmError::Truncated)?;
                    section.read_bytes(remaining)?;
                }
                _ => return Err(unsupported!("unsupported core wasm section")),
            }
            if !section.is_empty() {
                return Err(invalid!("section has trailing bytes"));
            }
        }

        if !saw_export || self.start_function_index == u32::MAX {
            return Err(invalid!("missing _start or __main_void export"));
        }
        if self.function_count > 0
            && self.code_bodies[..self.function_count]
                .iter()
                .any(Option::is_none)
        {
            return Err(invalid!("missing core wasm code body"));
        }
        if self.declared_data_count != CORE_WASM_DATA_COUNT_NONE
            && self.declared_data_count as usize != self.data_segments.iter().flatten().count()
        {
            return Err(invalid!("core data count does not match data section"));
        }
        Ok(())
    }

    fn parse_core_data_count_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()?;
        if count > WASM_MAX_DATA_SEGMENTS as u32 {
            return Err(unsupported!("too many core wasm data segments"));
        }
        self.declared_data_count =
            u8::try_from(count).map_err(|_| unsupported!("too many core wasm data segments"))?;
        Ok(())
    }

    fn parse_core_type_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()? as usize;
        if count > CORE_WASM_MAX_TYPES {
            return Err(unsupported!("too many core wasm function types"));
        }
        self.type_count = count;
        for slot in self.types.iter_mut().take(count) {
            if section.read_u8()? != FUNC_TYPE_FORM {
                return Err(invalid!("type section expects function forms"));
            }
            let param_count = section.read_var_u32()? as usize;
            if param_count > CORE_WASM_MAX_PARAMS {
                return Err(unsupported!("too many core wasm params"));
            }
            let mut ty = FuncType::EMPTY;
            ty.param_count = param_count;
            for slot in ty.params.iter_mut().take(param_count) {
                *slot = ValueKind::decode(section.read_u8()?)?;
            }

            let result_count = section.read_var_u32()? as usize;
            if result_count > CORE_WASM_MAX_RESULTS {
                return Err(unsupported!("too many core wasm results"));
            }
            ty.result_count = result_count;
            for slot in ty.results.iter_mut().take(result_count) {
                *slot = ValueKind::decode(section.read_u8()?)?;
            }
            *slot = ty;
        }
        Ok(())
    }

    fn parse_core_import_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()? as usize;
        if count > CORE_WASM_MAX_IMPORTS {
            return Err(unsupported!("too many core wasm imports"));
        }
        self.import_count = count;
        for index in 0..count {
            let module = section.read_name()?;
            let name = section.read_name()?;
            let name = decode_host_import(module, name)?;
            if section.read_u8()? != EXTERNAL_KIND_FUNC {
                return Err(unsupported!("core wasm only supports function imports"));
            }
            let type_index = section.read_var_u32()?;
            let ty = self.core_func_type(type_index)?;
            let row = Wasip1Row::from_import(name)
                .ok_or(WasmError::Unsupported(UNSUPPORTED_WASIP1_IMPORT))?;
            self.import_plan.push(index, row, ty)?;
            self.import_type_indices[index] = type_index;
        }
        Ok(())
    }

    fn parse_core_function_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()? as usize;
        if count > CORE_WASM_MAX_FUNCTIONS {
            return Err(unsupported!("too many core wasm functions"));
        }
        self.function_count = count;
        for index in 0..count {
            let type_index = section.read_var_u32()?;
            self.core_func_type(type_index)?;
            self.function_type_indices[index] = type_index;
        }
        Ok(())
    }

    fn parse_core_table_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()?;
        if count > 1 {
            return Err(unsupported!("too many core wasm tables"));
        }
        self.table_present = count == 1;
        for _ in 0..count {
            if section.read_u8()? != VALTYPE_FUNCREF {
                return Err(unsupported!("only funcref tables are supported"));
            }
            let flags = section.read_u8()?;
            if flags & !0x01 != 0 {
                return Err(unsupported!("unsupported core table limits"));
            }
            let min = section.read_var_u32()? as usize;
            if min > CORE_WASM_TABLE_CAPACITY {
                return Err(unsupported!("core table too large"));
            }
            self.table_min = min;
            self.table_max = if flags & 0x01 != 0 {
                let max = section.read_var_u32()? as usize;
                if max < min || max > CORE_WASM_TABLE_CAPACITY {
                    return Err(unsupported!("core table limit too large"));
                }
                max
            } else {
                CORE_WASM_TABLE_CAPACITY
            };
        }
        Ok(())
    }

    fn parse_core_element_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()? as usize;
        if count > CORE_WASM_MAX_ELEMENT_SEGMENTS {
            return Err(unsupported!("too many core element segments"));
        }
        for slot in self.element_segments.iter_mut() {
            *slot = None;
        }
        self.element_active_mask = 0;
        for segment_index in 0..count {
            let kind = section.read_var_u32()?;
            match kind {
                0 => {
                    let offset = parse_core_i32_offset_expr(section)? as usize;
                    let segment = self.parse_core_funcidx_element_payload(section)?;
                    self.install_core_element_segment(offset, segment)?;
                    self.element_segments[segment_index] = Some(segment);
                    self.element_active_mask |= 1u8 << segment_index;
                }
                1 => {
                    if section.read_u8()? != 0 {
                        return Err(unsupported!("only function element kind supported"));
                    }
                    let segment = self.parse_core_funcidx_element_payload(section)?;
                    self.element_segments[segment_index] = Some(segment);
                }
                2 => {
                    if section.read_var_u32()? != 0 {
                        return Err(invalid!("core element table index must be zero"));
                    }
                    let offset = parse_core_i32_offset_expr(section)? as usize;
                    if section.read_u8()? != 0 {
                        return Err(unsupported!("only function element kind supported"));
                    }
                    let segment = self.parse_core_funcidx_element_payload(section)?;
                    self.install_core_element_segment(offset, segment)?;
                    self.element_segments[segment_index] = Some(segment);
                    self.element_active_mask |= 1u8 << segment_index;
                }
                _ => {
                    return Err(unsupported!("unsupported core element section mode"));
                }
            }
        }
        Ok(())
    }

    fn parse_core_funcidx_element_payload(
        &self,
        section: &mut Reader<'a>,
    ) -> Result<ElementSegment<'a>, WasmError> {
        let func_count = section.read_var_u32()? as usize;
        if func_count > CORE_WASM_TABLE_CAPACITY {
            return Err(unsupported!("core element segment too large"));
        }
        let start = section.pos;
        for _ in 0..func_count {
            let function_index = section.read_var_u32()?;
            self.core_func_type_index(function_index)?;
        }
        Ok(ElementSegment {
            functions: &section.bytes[start..section.pos],
            function_count: func_count,
        })
    }

    fn install_core_element_segment(
        &mut self,
        offset: usize,
        segment: ElementSegment<'a>,
    ) -> Result<(), WasmError> {
        let end = offset
            .checked_add(segment.function_count)
            .ok_or(invalid!("active element segment exceeds initial table"))?;
        if !self.table_present || end > self.table_min {
            return Err(invalid!("active element segment exceeds initial table"));
        }
        let mut functions = Reader::new(segment.functions);
        for dst in self
            .table_functions
            .iter_mut()
            .skip(offset)
            .take(segment.function_count)
        {
            *dst = functions.read_var_u32()?;
        }
        Ok(())
    }

    fn parse_core_memory_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()?;
        if count != 1 {
            return Err(unsupported!("core wasm supports at most one memory"));
        }
        let flags = section.read_u8()?;
        if flags & !0x01 != 0 {
            return Err(unsupported!("unsupported core memory flags"));
        }
        let min = section.read_var_u32()?;
        let max = if flags & 0x01 != 0 {
            section.read_var_u32()?
        } else {
            u32::MAX
        };
        if min > max {
            return Err(unsupported!("core wasm memory minimum exceeds maximum"));
        }
        self.memory_present = true;
        self.memory_min_pages = min;
        self.memory_max_pages = max;
        Ok(())
    }

    fn parse_core_global_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()? as usize;
        if count > CORE_WASM_MAX_GLOBALS {
            return Err(unsupported!("too many core wasm globals"));
        }
        self.global_count = count;
        for slot in self.globals.iter_mut().take(count) {
            let kind = ValueKind::decode(section.read_u8()?)?;
            let mutable = match section.read_u8()? {
                0 => false,
                1 => true,
                _ => return Err(invalid!("invalid core global mutability")),
            };
            let initial = Self::parse_core_const_expr(section, kind)?;
            *slot = Some(Global {
                kind,
                mutable,
                initial,
            });
        }
        Ok(())
    }

    fn parse_core_const_expr(
        section: &mut Reader<'a>,
        kind: ValueKind,
    ) -> Result<Value, WasmError> {
        let value = match (kind, section.read_u8()?) {
            (ValueKind::I32, OPCODE_I32_CONST) => Value::I32(section.read_var_i32()? as u32),
            (ValueKind::I64, OPCODE_I64_CONST) => Value::I64(section.read_var_i64()? as u64),
            (ValueKind::F32, OPCODE_F32_CONST) => Value::F32(section.read_fixed_u32()?),
            (ValueKind::F64, OPCODE_F64_CONST) => Value::F64(section.read_fixed_u64()?),
            (ValueKind::FuncRef, OPCODE_REF_NULL) => {
                let heap_type = section.read_u8()?;
                if heap_type != VALTYPE_FUNCREF {
                    return Err(unsupported!("only null funcref globals supported"));
                }
                Value::FuncRef(u32::MAX)
            }
            _ => return Err(unsupported!("unsupported core global init expr")),
        };
        if section.read_u8()? != OPCODE_END {
            return Err(invalid!("core global init expr must end"));
        }
        Ok(value)
    }

    fn parse_core_export_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()?;
        let mut start_export = None;
        let mut main_export = None;
        for _ in 0..count {
            let name = section.read_name()?;
            let kind = section.read_u8()?;
            let index = section.read_var_u32()?;
            if name == b"_start" {
                if start_export.is_some() {
                    return Err(invalid!("duplicate _start export"));
                }
                start_export = Some((kind, index));
            } else if name == b"__main_void" {
                if main_export.is_some() {
                    return Err(invalid!("duplicate __main_void export"));
                }
                main_export = Some((kind, index));
            }
        }
        if let Some((kind, index)) = start_export.or(main_export) {
            self.require_start_export(kind, index)?;
            self.start_function_index = index;
        }
        Ok(())
    }

    fn require_start_export(&self, kind: u8, index: u32) -> Result<(), WasmError> {
        if kind != EXTERNAL_KIND_FUNC {
            return Err(invalid!("start entry must export a function"));
        }
        if index < self.import_count as u32 {
            return Err(invalid!("start entry must be a local function"));
        }
        let type_index = self.core_func_type_index(index)?;
        let ty = self.core_func_type(type_index)?;
        if ty.param_count != 0 || ty.result_count != 0 {
            return Err(invalid!("start entry must have type () -> ()"));
        }
        Ok(())
    }

    fn parse_core_code_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()? as usize;
        if count != self.function_count {
            return Err(invalid!("core code/function count mismatch"));
        }
        for local_index in 0..count {
            let body_len = section.read_var_u32()? as usize;
            let body = section.read_bytes(body_len)?;
            let mut body_reader = Reader::new(body);
            let function_type = self.core_func_type(self.function_type_indices[local_index])?;
            let mut local_count = function_type.param_count;

            let local_decl_count = body_reader.read_var_u32()?;
            for _ in 0..local_decl_count {
                let count = body_reader.read_var_u32()? as usize;
                ValueKind::decode(body_reader.read_u8()?)?;
                let end = local_count
                    .checked_add(count)
                    .ok_or(unsupported!("too many core wasm locals"))?;
                if end > CORE_WASM_LOCAL_CAPACITY {
                    return Err(unsupported!("too many core wasm locals"));
                }
                local_count = end;
            }
            self.code_bodies[local_index] = Some(CodeBody {
                body,
                code_start: u32::try_from(body_reader.pos)
                    .map_err(|_| unsupported!("core code offset exceeds u32"))?,
                local_count: u8::try_from(local_count)
                    .map_err(|_| unsupported!("too many core wasm locals"))?,
            });
        }
        Ok(())
    }

    fn parse_core_data_section(&mut self, section: &mut Reader<'a>) -> Result<(), WasmError> {
        let count = section.read_var_u32()? as usize;
        if count > self.data_segments.len() {
            return Err(unsupported!("too many core wasm data segments"));
        }
        for slot in self.data_segments.iter_mut() {
            *slot = None;
        }
        for slot in self.data_segments.iter_mut().take(count) {
            let mode = section.read_var_u32()?;
            let (active, offset) = match mode {
                0 => (true, parse_core_i32_offset_expr(section)?),
                1 => (false, 0),
                2 => {
                    if section.read_var_u32()? != 0 {
                        return Err(invalid!("core data memory index must be zero"));
                    }
                    (true, parse_core_i32_offset_expr(section)?)
                }
                _ => return Err(unsupported!("unsupported core data segment mode")),
            };
            let bytes_len = section.read_var_u32()? as usize;
            let bytes = section.read_bytes(bytes_len)?;
            *slot = Some(DataSegment {
                active,
                offset: offset as u32,
                bytes,
            });
        }
        Ok(())
    }

    fn core_func_type(&self, type_index: u32) -> Result<FuncType, WasmError> {
        self.types
            .get(type_index as usize)
            .copied()
            .filter(|_| (type_index as usize) < self.type_count)
            .ok_or(invalid!("core function type index out of range"))
    }

    fn core_func_type_index(&self, function_index: u32) -> Result<u32, WasmError> {
        if function_index < self.import_count as u32 {
            self.import_type_indices
                .get(function_index as usize)
                .copied()
                .ok_or(invalid!("core import index out of range"))
        } else {
            let local_index = function_index
                .checked_sub(self.import_count as u32)
                .ok_or(invalid!("core function index underflow"))?
                as usize;
            self.function_type_indices
                .get(local_index)
                .copied()
                .filter(|_| local_index < self.function_count)
                .ok_or(invalid!("core function index out of range"))
        }
    }

    fn core_function_body(&self, function_index: u32) -> Result<CodeBody<'a>, WasmError> {
        let local_index = function_index
            .checked_sub(self.import_count as u32)
            .ok_or(invalid!("core function body points to import"))?
            as usize;
        self.code_bodies
            .get(local_index)
            .copied()
            .flatten()
            .filter(|_| local_index < self.function_count)
            .ok_or(invalid!("core function body out of range"))
    }
}

#[derive(Clone, Copy)]
struct InitialMemoryLayout {
    pages: u32,
    committed_len: usize,
}

impl InitialMemoryLayout {
    fn prepare(module: &Module<'_>, memory: &GuestMemory<'_>) -> Result<Self, WasmError> {
        if module.memory_min_pages > memory.capacity_pages() {
            return Err(unsupported!("core wasm memory too large"));
        }
        let committed_len = (module.memory_min_pages as usize)
            .checked_mul(CORE_WASM_PAGE_SIZE)
            .ok_or(WasmError::Truncated)?;
        for segment in module.data_segments.iter().copied().flatten() {
            if !segment.active {
                continue;
            }
            if !module.memory_present {
                return Err(invalid!("active data segment requires memory"));
            }
            let start = segment.offset as usize;
            let end = start
                .checked_add(segment.bytes.len())
                .ok_or(WasmError::Truncated)?;
            if end > committed_len {
                return Err(WasmError::Truncated);
            }
        }
        Ok(Self {
            pages: module.memory_min_pages,
            committed_len,
        })
    }
}

impl<'a> Interpreter<'a> {
    /// # Safety
    ///
    /// `dst` must point to aligned writable storage whose `module` field is an
    /// initialized `Module<'a>`. No other field may be read or dropped unless
    /// this function returns `Ok(())`.
    unsafe fn init_from_parsed_module_in_place(
        dst: *mut Interpreter<'a>,
        memory: GuestMemory<'a>,
    ) -> Result<(), WasmError> {
        // SAFETY: the function's contract requires this field to have been
        // initialized by `Module::parse_in_place` and keeps `dst` exclusive.
        let module = unsafe { &*core::ptr::addr_of!((*dst).module) };
        let memory_layout = InitialMemoryLayout::prepare(module, &memory)?;
        let global_count = module.global_count;
        let table_size = module.table_min;
        let start_function_index = module.start_function_index;
        let mut data_dropped = [false; WASM_MAX_DATA_SEGMENTS];
        for (index, segment) in module.data_segments.iter().copied().enumerate() {
            data_dropped[index] = segment.is_some_and(|segment| segment.active);
        }
        let mut element_dropped = [false; CORE_WASM_MAX_ELEMENT_SEGMENTS];
        for (index, dropped) in element_dropped.iter_mut().enumerate() {
            *dropped = module.element_active_mask & (1u8 << index) != 0;
        }
        // SAFETY: all destinations are distinct fields in the caller-owned
        // unpublished allocation. Every field other than `module` is written
        // here before a reference to the complete `Interpreter` is formed.
        unsafe {
            core::ptr::addr_of_mut!((*dst).memory).write(memory);
            write_empty_frames(core::ptr::addr_of_mut!((*dst).frames));
            core::ptr::addr_of_mut!((*dst).frame_len).write(0);
            core::ptr::addr_of_mut!((*dst).values)
                .write([Value::I32(0); CORE_WASM_VALUE_STACK_CAPACITY]);
            core::ptr::addr_of_mut!((*dst).value_len).write(0);
            core::ptr::addr_of_mut!((*dst).globals).write([Value::I32(0); CORE_WASM_MAX_GLOBALS]);
            core::ptr::addr_of_mut!((*dst).global_kinds)
                .write([ValueKind::I32; CORE_WASM_MAX_GLOBALS]);
            core::ptr::addr_of_mut!((*dst).global_mutable).write([false; CORE_WASM_MAX_GLOBALS]);
            core::ptr::addr_of_mut!((*dst).global_count).write(global_count);
            core::ptr::addr_of_mut!((*dst).data_dropped).write(data_dropped);
            core::ptr::addr_of_mut!((*dst).element_dropped).write(element_dropped);
            core::ptr::addr_of_mut!((*dst).table_functions)
                .write([u32::MAX; CORE_WASM_TABLE_CAPACITY]);
            core::ptr::addr_of_mut!((*dst).table_size).write(table_size);
            core::ptr::addr_of_mut!((*dst).controls)
                .write([ControlFrame::EMPTY; CORE_WASM_CONTROL_STACK_CAPACITY]);
            core::ptr::addr_of_mut!((*dst).control_len).write(0);
            core::ptr::addr_of_mut!((*dst).control_targets)
                .write([CoreControlTarget::EMPTY; CORE_WASM_CONTROL_TARGET_CAPACITY]);
            core::ptr::addr_of_mut!((*dst).control_target_count).write(0);
            core::ptr::addr_of_mut!((*dst).control_target_frame)
                .write(CORE_WASM_CONTROL_TARGET_FRAME_NONE);
            core::ptr::addr_of_mut!((*dst).pending).write(None);
            core::ptr::addr_of_mut!((*dst).done).write(false);
        }
        // SAFETY: `module` was initialized by contract and the block above
        // initialized every remaining field, so `dst` now contains a valid
        // exclusively owned `Interpreter`.
        let instance = unsafe { &mut *dst };
        for index in 0..CORE_WASM_TABLE_CAPACITY {
            instance.table_functions[index] = instance.module.table_functions[index];
        }
        for (index, global) in instance
            .module
            .globals
            .iter()
            .copied()
            .flatten()
            .take(global_count)
            .enumerate()
        {
            instance.globals[index] = global.initial;
            instance.global_kinds[index] = global.kind;
            instance.global_mutable[index] = global.mutable;
        }
        instance.push_frame(start_function_index)?;
        instance.memory.clear();
        instance.memory.commit_initial_layout(memory_layout);
        instance.publish_initial_data_segments(memory_layout);
        Ok(())
    }
}

/// # Safety
///
/// `dst` must point to aligned writable unpublished storage for a complete
/// `Frames<'a>` array.
unsafe fn write_empty_frames<'a>(dst: *mut Frames<'a>) {
    for index in 0..CORE_WASM_CALL_STACK_CAPACITY {
        // SAFETY: the caller guarantees the complete array is writable, and
        // each loop iteration initializes one distinct in-bounds element.
        unsafe {
            core::ptr::addr_of_mut!((*dst)[index]).write(Frame::empty());
        }
    }
}

fn parse_core_i32_offset_expr(section: &mut Reader<'_>) -> Result<i32, WasmError> {
    if section.read_u8()? != OPCODE_I32_CONST {
        return Err(invalid!("core offset must be i32.const"));
    }
    let offset = section.read_var_i32()?;
    if offset < 0 {
        return Err(invalid!("core offset is negative"));
    }
    if section.read_u8()? != OPCODE_END {
        return Err(invalid!("core offset expression must end"));
    }
    Ok(offset)
}

fn decode_host_import(module: &[u8], name: &[u8]) -> Result<Wasip1ImportName, WasmError> {
    if module != WASIP1_PREVIEW1_MODULE.as_bytes() {
        return Err(unsupported!("unsupported host import module"));
    }
    let name =
        Wasip1ImportName::from_bytes(name).ok_or(unsupported!("unsupported wasi p1 import"))?;
    Ok(name)
}

fn decode_core_block_type(byte: u8) -> Result<(usize, ValueKind), WasmError> {
    if byte == WASM_BLOCKTYPE_EMPTY {
        Ok((0, ValueKind::I32))
    } else {
        Ok((1, ValueKind::decode(byte)?))
    }
}

fn decode_core_control_targets(
    code: &[u8],
    targets: &mut [CoreControlTarget; CORE_WASM_CONTROL_TARGET_CAPACITY],
) -> Result<usize, WasmError> {
    let mut reader = Reader::new(code);
    let mut stack = [usize::MAX; CORE_WASM_CONTROL_STACK_CAPACITY];
    let mut depth = 0usize;
    let mut count = 0usize;
    let mut saw_function_end = false;

    while !reader.is_empty() {
        let opcode_pos = reader.pos;
        let opcode = reader.read_u8()?;
        match opcode {
            OPCODE_BLOCK | OPCODE_LOOP | OPCODE_IF => {
                reader.read_u8()?;
                let target_index = count;
                let slot = targets
                    .get_mut(target_index)
                    .ok_or(unsupported!("too many core wasm control targets"))?;
                *slot = CoreControlTarget::new(reader.pos)?;
                count += 1;
                let stack_slot = stack
                    .get_mut(depth)
                    .ok_or(unsupported!("core wasm control stack too deep"))?;
                *stack_slot = target_index;
                depth += 1;
            }
            OPCODE_ELSE => {
                if depth == 0 {
                    return Err(invalid!("else without if"));
                }
                let target_index = stack[depth - 1];
                let target = targets
                    .get_mut(target_index)
                    .ok_or(invalid!("core control target missing"))?;
                if target.else_pos != ControlInstr::NONE {
                    return Err(invalid!("duplicate else"));
                }
                target.else_pos = u32::try_from(opcode_pos)
                    .map_err(|_| unsupported!("core wasm body too large"))?;
            }
            OPCODE_END => {
                if depth == 0 {
                    saw_function_end = true;
                    if !reader.is_empty() {
                        return Err(invalid!("core function has trailing code"));
                    }
                } else {
                    depth -= 1;
                    let target_index = stack[depth];
                    let target = targets
                        .get_mut(target_index)
                        .ok_or(invalid!("core control target missing"))?;
                    target.end_pos = u32::try_from(opcode_pos)
                        .map_err(|_| unsupported!("core wasm body too large"))?;
                    stack[depth] = usize::MAX;
                }
            }
            _ => skip_core_immediates(&mut reader, opcode)?,
        }
    }

    if !saw_function_end || depth != 0 {
        return Err(invalid!("unterminated core wasm control structure"));
    }
    Ok(count)
}

fn skip_core_immediates(reader: &mut Reader<'_>, opcode: u8) -> Result<(), WasmError> {
    match opcode {
        OPCODE_BR | OPCODE_BR_IF | OPCODE_CALL | OPCODE_LOCAL_GET | OPCODE_LOCAL_SET
        | OPCODE_LOCAL_TEE | OPCODE_GLOBAL_GET | OPCODE_GLOBAL_SET | OPCODE_REF_FUNC
        | OPCODE_TABLE_GET | OPCODE_TABLE_SET | OPCODE_MEMORY_SIZE | OPCODE_MEMORY_GROW => {
            reader.read_var_u32()?;
        }
        OPCODE_BR_TABLE => {
            let count = reader.read_var_u32()? as usize;
            for _ in 0..count {
                reader.read_var_u32()?;
            }
            reader.read_var_u32()?;
        }
        OPCODE_CALL_INDIRECT => {
            reader.read_var_u32()?;
            reader.read_var_u32()?;
        }
        OPCODE_I32_LOAD | OPCODE_I64_LOAD | OPCODE_F32_LOAD | OPCODE_F64_LOAD
        | OPCODE_I32_LOAD8_S | OPCODE_I32_LOAD8_U | OPCODE_I32_LOAD16_S | OPCODE_I32_LOAD16_U
        | OPCODE_I64_LOAD8_S | OPCODE_I64_LOAD8_U | OPCODE_I64_LOAD16_S | OPCODE_I64_LOAD16_U
        | OPCODE_I64_LOAD32_S | OPCODE_I64_LOAD32_U | OPCODE_I32_STORE | OPCODE_I64_STORE
        | OPCODE_F32_STORE | OPCODE_F64_STORE | OPCODE_I32_STORE8 | OPCODE_I32_STORE16
        | OPCODE_I64_STORE8 | OPCODE_I64_STORE16 | OPCODE_I64_STORE32 => {
            reader.read_var_u32()?;
            reader.read_var_u32()?;
        }
        OPCODE_I32_CONST => {
            reader.read_var_i32()?;
        }
        OPCODE_I64_CONST => {
            reader.read_var_i64()?;
        }
        OPCODE_F32_CONST => {
            reader.read_fixed_u32()?;
        }
        OPCODE_F64_CONST => {
            reader.read_fixed_u64()?;
        }
        OPCODE_REF_NULL => {
            reader.read_u8()?;
        }
        OPCODE_MISC => {
            decode_core_misc_instr(reader)?;
        }
        _ => {}
    }
    Ok(())
}

fn decode_core_br_table(reader: &mut Reader<'_>) -> Result<BrTableInstr, WasmError> {
    let count = reader.read_var_u32()? as usize;
    if count > CORE_WASM_BR_TABLE_CAPACITY {
        return Err(unsupported!("core br_table too large"));
    }
    let mut table = BrTableInstr::EMPTY;
    table.label_count = u8::try_from(count).map_err(|_| unsupported!("core br_table too large"))?;
    for slot in table.labels.iter_mut().take(count) {
        *slot = u16::try_from(reader.read_var_u32()?)
            .map_err(|_| unsupported!("core br_table depth too large"))?;
    }
    table.default = u16::try_from(reader.read_var_u32()?)
        .map_err(|_| unsupported!("core br_table depth too large"))?;
    Ok(table)
}

fn decode_core_misc_instr(reader: &mut Reader<'_>) -> Result<MiscInstr, WasmError> {
    let subopcode = reader.read_var_u32()?;
    match subopcode {
        8 => {
            let data_index = reader.read_var_u32()? as usize;
            if reader.read_var_u32()? != 0 {
                return Err(invalid!("core memory.init memory index must be zero"));
            }
            Ok(MiscInstr::MemoryInit { data_index })
        }
        9 => Ok(MiscInstr::DataDrop {
            data_index: reader.read_var_u32()? as usize,
        }),
        10 => {
            if reader.read_var_u32()? != 0 || reader.read_var_u32()? != 0 {
                return Err(invalid!("core memory.copy memory index must be zero"));
            }
            Ok(MiscInstr::MemoryCopy)
        }
        11 => {
            if reader.read_var_u32()? != 0 {
                return Err(invalid!("core memory.fill memory index must be zero"));
            }
            Ok(MiscInstr::MemoryFill)
        }
        12 => {
            let elem_index = reader.read_var_u32()? as usize;
            let table_index = reader.read_var_u32()?;
            Ok(MiscInstr::TableInit {
                elem_index,
                table_index,
            })
        }
        13 => Ok(MiscInstr::ElemDrop {
            elem_index: reader.read_var_u32()? as usize,
        }),
        14 => Ok(MiscInstr::TableCopy {
            dst_table: reader.read_var_u32()?,
            src_table: reader.read_var_u32()?,
        }),
        15 => Ok(MiscInstr::TableGrow {
            table_index: reader.read_var_u32()?,
        }),
        16 => Ok(MiscInstr::TableSize {
            table_index: reader.read_var_u32()?,
        }),
        17 => Ok(MiscInstr::TableFill {
            table_index: reader.read_var_u32()?,
        }),
        _ => Err(unsupported!("unsupported misc opcode")),
    }
}

const UNSUPPORTED_WASIP1_IMPORT: u16 =
    diagnostic_message_code("wasip1 import unsupported by hibana WASI P1 runtime");

impl<'a> Interpreter<'a> {
    #[cfg(test)]
    fn resume(&mut self) -> Result<ExecutionEvent, WasmError> {
        self.run(TEST_RESUME_FUEL)
    }

    #[cfg(test)]
    /// # Safety
    ///
    /// `dst` must point to aligned writable storage for `Self` that is not read
    /// or dropped unless this function returns `Ok(())`.
    unsafe fn init_in_place(
        dst: *mut Self,
        module: &'a [u8],
        memory: GuestMemory<'a>,
    ) -> Result<(), WasmError> {
        // SAFETY: the caller provides exclusive unpublished storage. Parsing
        // initializes `module`, then the shared initializer writes every
        // remaining interpreter field.
        unsafe {
            Module::parse_in_place(core::ptr::addr_of_mut!((*dst).module), module)?;
            Self::init_from_parsed_module_in_place(dst, memory)?;
        }
        Ok(())
    }

    fn run(&mut self, mut fuel: u32) -> Result<ExecutionEvent, WasmError> {
        if self.done {
            return Ok(ExecutionEvent::Done);
        }
        if self.pending.is_some() {
            return Err(WasmError::PendingCall);
        }

        loop {
            if self.frame_len == 0 {
                self.done = true;
                return Ok(ExecutionEvent::Done);
            }
            if fuel == 0 {
                return Err(WasmError::FuelExhausted);
            }
            fuel -= 1;
            let instr = self.current_instr()?;
            let event = self.exec_instr(instr)?;
            if let Some(event) = event {
                return Ok(event);
            }
        }
    }

    fn pending_wasip1_call(&self) -> Result<PendingWasip1Call, WasmError> {
        match self.pending.as_ref() {
            Some(PendingExecution::Wasip1(call)) => Ok(*call),
            _ => Err(invalid!("missing pending wasi import")),
        }
    }

    fn exec_instr(&mut self, instr: Instr) -> Result<Option<ExecutionEvent>, WasmError> {
        match instr {
            Instr::Nop => {}
            Instr::Simple(opcode) => return self.exec_simple(opcode),
            Instr::U32(opcode, value) => return self.exec_u32(opcode, value),
            Instr::CallIndirect {
                type_index,
                table_index,
            } => {
                if table_index != 0 {
                    return Err(invalid!("core table instruction index must be zero"));
                }
                self.require_table()?;
                let table_index = self.pop_core_i32()? as usize;
                let function_index = *self
                    .table_functions
                    .get(table_index)
                    .ok_or(invalid!("core call_indirect table out of range"))?;
                if table_index >= self.table_size || function_index == u32::MAX {
                    return Err(invalid!("core call_indirect empty slot"));
                }
                if self.module.core_func_type_index(function_index)? != type_index {
                    return Err(invalid!("core call_indirect type mismatch"));
                }
                if function_index < self.module.import_count as u32 {
                    return Ok(Some(self.call_core_import(function_index)?));
                }
                self.push_frame(function_index)?;
            }
            Instr::Mem { opcode, offset } => self.exec_mem(opcode, offset)?,
            Instr::I32Const(value) => self.push_core_value(Value::I32(value))?,
            Instr::I64Const(value) => self.push_core_value(Value::I64(value))?,
            Instr::F32Const(value) => self.push_core_value(Value::F32(value))?,
            Instr::F64Const(value) => self.push_core_value(Value::F64(value))?,
            Instr::BrTable(table) => {
                let selected = self.pop_core_i32()? as usize;
                self.core_branch(table.selected_depth(selected))?;
            }
            Instr::Misc(instr) => self.exec_misc(instr)?,
            Instr::Block(target) | Instr::Loop(target) => {
                let frame = self.current_frame()?;
                let start_pos = frame.pc;
                let end_pos = target.end()?;
                let kind = match instr {
                    Instr::Loop(_) => ControlKind::Loop,
                    _ => ControlKind::Block,
                };
                let stack_height = self.value_len;
                self.push_core_control(ControlFrame::new(
                    kind,
                    start_pos,
                    end_pos,
                    target.result_count,
                    target.result_kind,
                    stack_height,
                )?)?;
            }
            Instr::If(target) => {
                let condition = self.pop_core_i32()?;
                let frame = self.current_frame()?;
                let start_pos = frame.pc;
                let else_pos = target.else_pos();
                let end_pos = target.end()?;
                let stack_height = self.value_len;
                if condition != 0 {
                    self.push_core_control(ControlFrame::new(
                        ControlKind::If,
                        start_pos,
                        end_pos,
                        target.result_count,
                        target.result_kind,
                        stack_height,
                    )?)?;
                } else if else_pos != usize::MAX {
                    let else_start = else_pos.checked_add(1).ok_or(WasmError::Truncated)?;
                    self.push_core_control(ControlFrame::new(
                        ControlKind::If,
                        else_start,
                        end_pos,
                        target.result_count,
                        target.result_kind,
                        stack_height,
                    )?)?;
                    self.current_frame_mut()?.pc = else_start;
                } else if target.result_count == 0 {
                    self.current_frame_mut()?.pc =
                        end_pos.checked_add(1).ok_or(WasmError::Truncated)?;
                } else {
                    return Err(invalid!("if result requires else arm"));
                }
            }
            Instr::Else => {
                let control = self.pop_core_control()?;
                if control.kind != ControlKind::If {
                    return Err(invalid!("else without if"));
                }
                self.normalize_core_control_result(control)?;
                self.current_frame_mut()?.pc = control.end_next_pos();
            }
            Instr::End => {
                if self.current_frame()?.control_len == 0 {
                    self.pop_frame()?;
                } else {
                    let control = self.pop_core_control()?;
                    self.normalize_core_control_result(control)?;
                }
            }
        }
        Ok(None)
    }

    fn exec_u32(&mut self, opcode: u8, value: u32) -> Result<Option<ExecutionEvent>, WasmError> {
        match opcode {
            OPCODE_BR => self.core_branch(value as usize)?,
            OPCODE_BR_IF => {
                if self.pop_core_i32()? != 0 {
                    self.core_branch(value as usize)?;
                }
            }
            OPCODE_CALL => {
                if value < self.module.import_count as u32 {
                    return Ok(Some(self.call_core_import(value)?));
                }
                self.push_frame(value)?;
            }
            OPCODE_LOCAL_GET => {
                let local = value as usize;
                let value = self
                    .current_frame()?
                    .locals
                    .get(local)
                    .ok_or(invalid!("core local.get out of range"))?;
                if local >= self.current_frame()?.local_count {
                    return Err(invalid!("core local.get inactive local"));
                }
                self.push_core_value(value)?;
            }
            OPCODE_LOCAL_SET => {
                let value_to_set = self.pop_core_value()?;
                self.set_core_local(value as usize, value_to_set)?;
            }
            OPCODE_LOCAL_TEE => {
                let value_index = self
                    .value_len
                    .checked_sub(1)
                    .ok_or(WasmError::StackUnderflow)?;
                let value_to_set = *self
                    .values
                    .get(value_index)
                    .ok_or(WasmError::StackUnderflow)?;
                self.set_core_local(value as usize, value_to_set)?;
            }
            OPCODE_GLOBAL_GET => {
                let global = value as usize;
                if global >= self.global_count {
                    return Err(invalid!("core global.get out of range"));
                }
                let value = *self
                    .globals
                    .get(global)
                    .ok_or(invalid!("core global.get out of range"))?;
                self.push_core_value(value)?;
            }
            OPCODE_GLOBAL_SET => {
                let global = value as usize;
                if global >= self.global_count {
                    return Err(invalid!("core global.set out of range"));
                }
                if !self.global_mutable[global] {
                    return Err(invalid!("core global.set immutable global"));
                }
                let value_to_set = self.pop_core_value()?;
                if value_to_set.kind() != self.global_kinds[global] {
                    return Err(invalid!("core global type mismatch"));
                }
                self.globals[global] = value_to_set;
            }
            OPCODE_TABLE_GET => {
                if value != 0 {
                    return Err(invalid!("core table instruction index must be zero"));
                }
                self.require_table()?;
                let index = self.pop_core_i32()? as usize;
                if index >= self.table_size {
                    return Err(invalid!("core table.get out of range"));
                }
                self.push_core_value(Value::FuncRef(self.table_functions[index]))?;
            }
            OPCODE_TABLE_SET => {
                if value != 0 {
                    return Err(invalid!("core table instruction index must be zero"));
                }
                self.require_table()?;
                let value_to_set = self.pop_core_funcref()?;
                let index = self.pop_core_i32()? as usize;
                if index >= self.table_size {
                    return Err(invalid!("core table.set out of range"));
                }
                if value_to_set != u32::MAX {
                    self.module.core_func_type_index(value_to_set)?;
                }
                self.table_functions[index] = value_to_set;
            }
            OPCODE_REF_FUNC => {
                self.module.core_func_type_index(value)?;
                self.push_core_value(Value::FuncRef(value))?;
            }
            OPCODE_REF_NULL => {
                if value as u8 != VALTYPE_FUNCREF {
                    return Err(unsupported!("only null funcref is supported"));
                }
                self.push_core_value(Value::FuncRef(u32::MAX))?;
            }
            OPCODE_MEMORY_SIZE => {
                if value != 0 {
                    return Err(invalid!("core memory instruction index must be zero"));
                }
                self.require_memory()?;
                self.push_core_value(Value::I32(self.memory.committed_pages()))?;
            }
            OPCODE_MEMORY_GROW => {
                if value != 0 {
                    return Err(invalid!("core memory instruction index must be zero"));
                }
                self.require_memory()?;
                let requested_pages = self.pop_core_i32()?;
                let previous_pages = self.memory.committed_pages();
                let event = MemoryGrowEvent {
                    previous_pages,
                    requested_pages,
                    max_pages: self
                        .memory
                        .capacity_pages()
                        .min(self.module.memory_max_pages),
                };
                self.pending = Some(PendingExecution::MemoryGrow(event));
                return Ok(Some(ExecutionEvent::MemoryGrow(event)));
            }
            _ => return Err(WasmError::UnsupportedOpcode(opcode)),
        }
        Ok(None)
    }

    fn exec_mem(&mut self, opcode: u8, offset: u32) -> Result<(), WasmError> {
        match opcode {
            OPCODE_I32_LOAD => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I32(self.core_read_u32(addr)?))?;
            }
            OPCODE_I64_LOAD => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I64(self.core_read_u64(addr)?))?;
            }
            OPCODE_F32_LOAD => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::F32(self.core_read_u32(addr)?))?;
            }
            OPCODE_F64_LOAD => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::F64(self.core_read_u64(addr)?))?;
            }
            OPCODE_I32_LOAD8_S => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I32((self.core_read_u8(addr)? as i8 as i32) as u32))?;
            }
            OPCODE_I32_LOAD8_U => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I32(self.core_read_u8(addr)? as u32))?;
            }
            OPCODE_I32_LOAD16_S => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I32((self.core_read_u16(addr)? as i16 as i32) as u32))?;
            }
            OPCODE_I32_LOAD16_U => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I32(self.core_read_u16(addr)? as u32))?;
            }
            OPCODE_I64_LOAD8_S => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I64((self.core_read_u8(addr)? as i8 as i64) as u64))?;
            }
            OPCODE_I64_LOAD8_U => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I64(self.core_read_u8(addr)? as u64))?;
            }
            OPCODE_I64_LOAD16_S => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I64((self.core_read_u16(addr)? as i16 as i64) as u64))?;
            }
            OPCODE_I64_LOAD16_U => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I64(self.core_read_u16(addr)? as u64))?;
            }
            OPCODE_I64_LOAD32_S => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I64((self.core_read_u32(addr)? as i32 as i64) as u64))?;
            }
            OPCODE_I64_LOAD32_U => {
                let addr = self.core_effective_addr(offset)?;
                self.push_core_value(Value::I64(self.core_read_u32(addr)? as u64))?;
            }
            OPCODE_I32_STORE => {
                let value = self.pop_core_i32()?;
                let addr = self.core_effective_addr(offset)?;
                self.core_write_u32(addr, value)?;
            }
            OPCODE_I64_STORE => {
                let value = self.pop_core_i64()?;
                let addr = self.core_effective_addr(offset)?;
                self.core_write_u64(addr, value)?;
            }
            OPCODE_F32_STORE => {
                let value = self.pop_core_f32_bits()?;
                let addr = self.core_effective_addr(offset)?;
                self.core_write_u32(addr, value)?;
            }
            OPCODE_F64_STORE => {
                let value = self.pop_core_f64_bits()?;
                let addr = self.core_effective_addr(offset)?;
                self.core_write_u64(addr, value)?;
            }
            OPCODE_I32_STORE8 => {
                let value = self.pop_core_i32()? as u8;
                let addr = self.core_effective_addr(offset)?;
                self.core_write_u8(addr, value)?;
            }
            OPCODE_I32_STORE16 => {
                let value = self.pop_core_i32()? as u16;
                let addr = self.core_effective_addr(offset)?;
                self.core_write_u16(addr, value)?;
            }
            OPCODE_I64_STORE8 => {
                let value = self.pop_core_i64()? as u8;
                let addr = self.core_effective_addr(offset)?;
                self.core_write_u8(addr, value)?;
            }
            OPCODE_I64_STORE16 => {
                let value = self.pop_core_i64()? as u16;
                let addr = self.core_effective_addr(offset)?;
                self.core_write_u16(addr, value)?;
            }
            OPCODE_I64_STORE32 => {
                let value = self.pop_core_i64()? as u32;
                let addr = self.core_effective_addr(offset)?;
                self.core_write_u32(addr, value)?;
            }
            _ => return Err(WasmError::UnsupportedOpcode(opcode)),
        }
        Ok(())
    }

    fn exec_simple(&mut self, opcode: u8) -> Result<Option<ExecutionEvent>, WasmError> {
        match opcode {
            OPCODE_UNREACHABLE => return Err(WasmError::Trap),
            OPCODE_NOP => {}
            OPCODE_RETURN => self.pop_frame()?,
            OPCODE_DROP => {
                self.pop_core_value()?;
            }
            OPCODE_SELECT => {
                let condition = self.pop_core_i32()?;
                let alternate = self.pop_core_value()?;
                let consequent = self.pop_core_value()?;
                if consequent.kind() != alternate.kind() {
                    return Err(invalid!("core select operand type mismatch"));
                }
                self.push_core_value(if condition != 0 {
                    consequent
                } else {
                    alternate
                })?;
            }
            OPCODE_I32_EQZ => {
                let value = self.pop_core_i32()?;
                self.push_core_value(Value::I32((value == 0) as u32))?;
            }
            OPCODE_I32_EQ => self.core_binary_i32(|a, b| (a == b) as u32)?,
            OPCODE_I32_NE => self.core_binary_i32(|a, b| (a != b) as u32)?,
            OPCODE_I32_LT_S => self.core_binary_i32(|a, b| ((a as i32) < (b as i32)) as u32)?,
            OPCODE_I32_LT_U => self.core_binary_i32(|a, b| (a < b) as u32)?,
            OPCODE_I32_GT_S => self.core_binary_i32(|a, b| ((a as i32) > (b as i32)) as u32)?,
            OPCODE_I32_GT_U => self.core_binary_i32(|a, b| (a > b) as u32)?,
            OPCODE_I32_LE_S => self.core_binary_i32(|a, b| ((a as i32) <= (b as i32)) as u32)?,
            OPCODE_I32_LE_U => self.core_binary_i32(|a, b| (a <= b) as u32)?,
            OPCODE_I32_GE_S => self.core_binary_i32(|a, b| ((a as i32) >= (b as i32)) as u32)?,
            OPCODE_I32_GE_U => self.core_binary_i32(|a, b| (a >= b) as u32)?,
            OPCODE_I64_EQZ => {
                let value = self.pop_core_i64()?;
                self.push_core_value(Value::I32((value == 0) as u32))?;
            }
            OPCODE_I64_EQ => self.core_binary_i64_cmp(|a, b| a == b)?,
            OPCODE_I64_NE => self.core_binary_i64_cmp(|a, b| a != b)?,
            OPCODE_I64_LT_S => self.core_binary_i64_cmp(|a, b| (a as i64) < (b as i64))?,
            OPCODE_I64_LT_U => self.core_binary_i64_cmp(|a, b| a < b)?,
            OPCODE_I64_GT_S => self.core_binary_i64_cmp(|a, b| (a as i64) > (b as i64))?,
            OPCODE_I64_GT_U => self.core_binary_i64_cmp(|a, b| a > b)?,
            OPCODE_I64_LE_S => self.core_binary_i64_cmp(|a, b| (a as i64) <= (b as i64))?,
            OPCODE_I64_LE_U => self.core_binary_i64_cmp(|a, b| a <= b)?,
            OPCODE_I64_GE_S => self.core_binary_i64_cmp(|a, b| (a as i64) >= (b as i64))?,
            OPCODE_I64_GE_U => self.core_binary_i64_cmp(|a, b| a >= b)?,
            OPCODE_F32_EQ => self.core_binary_f32_cmp(|a, b| a == b)?,
            OPCODE_F32_NE => self.core_binary_f32_cmp(|a, b| a != b)?,
            OPCODE_F32_LT => self.core_binary_f32_cmp(|a, b| a < b)?,
            OPCODE_F32_GT => self.core_binary_f32_cmp(|a, b| a > b)?,
            OPCODE_F32_LE => self.core_binary_f32_cmp(|a, b| a <= b)?,
            OPCODE_F32_GE => self.core_binary_f32_cmp(|a, b| a >= b)?,
            OPCODE_F64_EQ => self.core_binary_f64_cmp(|a, b| a == b)?,
            OPCODE_F64_NE => self.core_binary_f64_cmp(|a, b| a != b)?,
            OPCODE_F64_LT => self.core_binary_f64_cmp(|a, b| a < b)?,
            OPCODE_F64_GT => self.core_binary_f64_cmp(|a, b| a > b)?,
            OPCODE_F64_LE => self.core_binary_f64_cmp(|a, b| a <= b)?,
            OPCODE_F64_GE => self.core_binary_f64_cmp(|a, b| a >= b)?,
            OPCODE_I32_CLZ => {
                let value = self.pop_core_i32()?;
                self.push_core_value(Value::I32(value.leading_zeros()))?;
            }
            OPCODE_I32_CTZ => {
                let value = self.pop_core_i32()?;
                self.push_core_value(Value::I32(value.trailing_zeros()))?;
            }
            OPCODE_I32_POPCNT => {
                let value = self.pop_core_i32()?;
                self.push_core_value(Value::I32(value.count_ones()))?;
            }
            OPCODE_I32_ADD => self.core_binary_i32(u32::wrapping_add)?,
            OPCODE_I32_SUB => self.core_binary_i32(u32::wrapping_sub)?,
            OPCODE_I32_MUL => self.core_binary_i32(u32::wrapping_mul)?,
            OPCODE_I32_DIV_S => {
                let rhs = self.pop_core_i32()? as i32;
                if rhs == 0 {
                    return Err(WasmError::Trap);
                }
                let lhs = self.pop_core_i32()? as i32;
                if lhs == i32::MIN && rhs == -1 {
                    return Err(WasmError::Trap);
                }
                self.push_core_value(Value::I32(lhs.wrapping_div(rhs) as u32))?;
            }
            OPCODE_I32_DIV_U => {
                let rhs = self.pop_core_i32()?;
                if rhs == 0 {
                    return Err(WasmError::Trap);
                }
                let lhs = self.pop_core_i32()?;
                self.push_core_value(Value::I32(lhs / rhs))?;
            }
            OPCODE_I32_REM_S => {
                let rhs = self.pop_core_i32()? as i32;
                if rhs == 0 {
                    return Err(WasmError::Trap);
                }
                let lhs = self.pop_core_i32()? as i32;
                self.push_core_value(Value::I32(lhs.wrapping_rem(rhs) as u32))?;
            }
            OPCODE_I32_REM_U => {
                let rhs = self.pop_core_i32()?;
                if rhs == 0 {
                    return Err(WasmError::Trap);
                }
                let lhs = self.pop_core_i32()?;
                self.push_core_value(Value::I32(lhs % rhs))?;
            }
            OPCODE_I32_AND => self.core_binary_i32(|a, b| a & b)?,
            OPCODE_I32_OR => self.core_binary_i32(|a, b| a | b)?,
            OPCODE_I32_XOR => self.core_binary_i32(|a, b| a ^ b)?,
            OPCODE_I32_SHL => self.core_binary_i32(|a, b| a.wrapping_shl(b & 31))?,
            OPCODE_I32_SHR_S => self.core_binary_i32(|a, b| ((a as i32) >> (b & 31)) as u32)?,
            OPCODE_I32_SHR_U => self.core_binary_i32(|a, b| a.wrapping_shr(b & 31))?,
            OPCODE_I32_ROTL => self.core_binary_i32(|a, b| a.rotate_left(b & 31))?,
            OPCODE_I32_ROTR => self.core_binary_i32(|a, b| a.rotate_right(b & 31))?,
            OPCODE_I64_CLZ => {
                let value = self.pop_core_i64()?;
                self.push_core_value(Value::I64(value.leading_zeros() as u64))?;
            }
            OPCODE_I64_CTZ => {
                let value = self.pop_core_i64()?;
                self.push_core_value(Value::I64(value.trailing_zeros() as u64))?;
            }
            OPCODE_I64_POPCNT => {
                let value = self.pop_core_i64()?;
                self.push_core_value(Value::I64(value.count_ones() as u64))?;
            }
            OPCODE_I64_ADD => self.core_binary_i64(u64::wrapping_add)?,
            OPCODE_I64_SUB => self.core_binary_i64(u64::wrapping_sub)?,
            OPCODE_I64_MUL => self.core_binary_i64(u64::wrapping_mul)?,
            OPCODE_I64_DIV_S => {
                let rhs = self.pop_core_i64()? as i64;
                if rhs == 0 {
                    return Err(WasmError::Trap);
                }
                let lhs = self.pop_core_i64()? as i64;
                if lhs == i64::MIN && rhs == -1 {
                    return Err(WasmError::Trap);
                }
                self.push_core_value(Value::I64(lhs.wrapping_div(rhs) as u64))?;
            }
            OPCODE_I64_DIV_U => {
                let rhs = self.pop_core_i64()?;
                if rhs == 0 {
                    return Err(WasmError::Trap);
                }
                let lhs = self.pop_core_i64()?;
                self.push_core_value(Value::I64(lhs / rhs))?;
            }
            OPCODE_I64_REM_S => {
                let rhs = self.pop_core_i64()? as i64;
                if rhs == 0 {
                    return Err(WasmError::Trap);
                }
                let lhs = self.pop_core_i64()? as i64;
                self.push_core_value(Value::I64(lhs.wrapping_rem(rhs) as u64))?;
            }
            OPCODE_I64_REM_U => {
                let rhs = self.pop_core_i64()?;
                if rhs == 0 {
                    return Err(WasmError::Trap);
                }
                let lhs = self.pop_core_i64()?;
                self.push_core_value(Value::I64(lhs % rhs))?;
            }
            OPCODE_I64_AND => self.core_binary_i64(|a, b| a & b)?,
            OPCODE_I64_OR => self.core_binary_i64(|a, b| a | b)?,
            OPCODE_I64_XOR => self.core_binary_i64(|a, b| a ^ b)?,
            OPCODE_I64_SHL => {
                let rhs = self.pop_core_i64()? as u32;
                let lhs = self.pop_core_i64()?;
                self.push_core_value(Value::I64(lhs.wrapping_shl(rhs & 63)))?;
            }
            OPCODE_I64_SHR_S => {
                let rhs = self.pop_core_i64()? as u32;
                let lhs = self.pop_core_i64()? as i64;
                self.push_core_value(Value::I64((lhs >> (rhs & 63)) as u64))?;
            }
            OPCODE_I64_SHR_U => {
                let rhs = self.pop_core_i64()? as u32;
                let lhs = self.pop_core_i64()?;
                self.push_core_value(Value::I64(lhs.wrapping_shr(rhs & 63)))?;
            }
            OPCODE_I64_ROTL => {
                self.core_binary_i64(|a, b| a.rotate_left((b & 63) as u32))?;
            }
            OPCODE_I64_ROTR => {
                self.core_binary_i64(|a, b| a.rotate_right((b & 63) as u32))?;
            }
            OPCODE_F32_ABS => self.core_unary_f32(wasm_f32_abs)?,
            OPCODE_F32_NEG => self.core_unary_f32(wasm_f32_neg)?,
            OPCODE_F32_CEIL => self.core_unary_f32(wasm_f32_ceil)?,
            OPCODE_F32_FLOOR => self.core_unary_f32(wasm_f32_floor)?,
            OPCODE_F32_TRUNC => self.core_unary_f32(wasm_f32_trunc)?,
            OPCODE_F32_NEAREST => self.core_unary_f32(wasm_f32_nearest)?,
            OPCODE_F32_SQRT | OPCODE_F64_SQRT => {
                return Err(WasmError::UnsupportedOpcode(opcode));
            }
            OPCODE_F32_ADD => self.core_binary_f32(|a, b| a + b)?,
            OPCODE_F32_SUB => self.core_binary_f32(|a, b| a - b)?,
            OPCODE_F32_MUL => self.core_binary_f32(|a, b| a * b)?,
            OPCODE_F32_DIV => self.core_binary_f32(|a, b| a / b)?,
            OPCODE_F32_MIN => self.core_binary_f32(wasm_f32_min)?,
            OPCODE_F32_MAX => self.core_binary_f32(wasm_f32_max)?,
            OPCODE_F32_COPYSIGN => self.core_binary_f32(wasm_f32_copysign)?,
            OPCODE_F64_ABS => self.core_unary_f64(wasm_f64_abs)?,
            OPCODE_F64_NEG => self.core_unary_f64(wasm_f64_neg)?,
            OPCODE_F64_CEIL => self.core_unary_f64(wasm_f64_ceil)?,
            OPCODE_F64_FLOOR => self.core_unary_f64(wasm_f64_floor)?,
            OPCODE_F64_TRUNC => self.core_unary_f64(wasm_f64_trunc)?,
            OPCODE_F64_NEAREST => self.core_unary_f64(wasm_f64_nearest)?,
            OPCODE_F64_ADD => self.core_binary_f64(|a, b| a + b)?,
            OPCODE_F64_SUB => self.core_binary_f64(|a, b| a - b)?,
            OPCODE_F64_MUL => self.core_binary_f64(|a, b| a * b)?,
            OPCODE_F64_DIV => self.core_binary_f64(|a, b| a / b)?,
            OPCODE_F64_MIN => self.core_binary_f64(wasm_f64_min)?,
            OPCODE_F64_MAX => self.core_binary_f64(wasm_f64_max)?,
            OPCODE_F64_COPYSIGN => self.core_binary_f64(wasm_f64_copysign)?,
            OPCODE_I32_WRAP_I64 => {
                let value = self.pop_core_i64()? as u32;
                self.push_core_value(Value::I32(value))?;
            }
            OPCODE_I32_TRUNC_F32_S => {
                let value = trunc_f32_to_i32_s(self.pop_core_f32()?)?;
                self.push_core_value(Value::I32(value))?;
            }
            OPCODE_I32_TRUNC_F32_U => {
                let value = trunc_f32_to_i32_u(self.pop_core_f32()?)?;
                self.push_core_value(Value::I32(value))?;
            }
            OPCODE_I32_TRUNC_F64_S => {
                let value = trunc_f64_to_i32_s(self.pop_core_f64()?)?;
                self.push_core_value(Value::I32(value))?;
            }
            OPCODE_I32_TRUNC_F64_U => {
                let value = trunc_f64_to_i32_u(self.pop_core_f64()?)?;
                self.push_core_value(Value::I32(value))?;
            }
            OPCODE_I64_EXTEND_I32_S => {
                let value = self.pop_core_i32()? as i32 as i64 as u64;
                self.push_core_value(Value::I64(value))?;
            }
            OPCODE_I64_EXTEND_I32_U => {
                let value = self.pop_core_i32()? as u64;
                self.push_core_value(Value::I64(value))?;
            }
            OPCODE_I64_TRUNC_F32_S => {
                let value = trunc_f32_to_i64_s(self.pop_core_f32()?)?;
                self.push_core_value(Value::I64(value))?;
            }
            OPCODE_I64_TRUNC_F32_U => {
                let value = trunc_f32_to_i64_u(self.pop_core_f32()?)?;
                self.push_core_value(Value::I64(value))?;
            }
            OPCODE_I64_TRUNC_F64_S => {
                let value = trunc_f64_to_i64_s(self.pop_core_f64()?)?;
                self.push_core_value(Value::I64(value))?;
            }
            OPCODE_I64_TRUNC_F64_U => {
                let value = trunc_f64_to_i64_u(self.pop_core_f64()?)?;
                self.push_core_value(Value::I64(value))?;
            }
            OPCODE_F32_CONVERT_I32_S => {
                let value = self.pop_core_i32()? as i32 as f32;
                self.push_core_value(Value::F32(value.to_bits()))?;
            }
            OPCODE_F32_CONVERT_I32_U => {
                let value = self.pop_core_i32()? as f32;
                self.push_core_value(Value::F32(value.to_bits()))?;
            }
            OPCODE_F32_CONVERT_I64_S => {
                let value = self.pop_core_i64()? as i64 as f32;
                self.push_core_value(Value::F32(value.to_bits()))?;
            }
            OPCODE_F32_CONVERT_I64_U => {
                let value = self.pop_core_i64()? as f32;
                self.push_core_value(Value::F32(value.to_bits()))?;
            }
            OPCODE_F32_DEMOTE_F64 => {
                let value = self.pop_core_f64()? as f32;
                self.push_core_value(Value::F32(value.to_bits()))?;
            }
            OPCODE_F64_CONVERT_I32_S => {
                let value = self.pop_core_i32()? as i32 as f64;
                self.push_core_value(Value::F64(value.to_bits()))?;
            }
            OPCODE_F64_CONVERT_I32_U => {
                let value = self.pop_core_i32()? as f64;
                self.push_core_value(Value::F64(value.to_bits()))?;
            }
            OPCODE_F64_CONVERT_I64_S => {
                let value = self.pop_core_i64()? as i64 as f64;
                self.push_core_value(Value::F64(value.to_bits()))?;
            }
            OPCODE_F64_CONVERT_I64_U => {
                let value = self.pop_core_i64()? as f64;
                self.push_core_value(Value::F64(value.to_bits()))?;
            }
            OPCODE_F64_PROMOTE_F32 => {
                let value = self.pop_core_f32()? as f64;
                self.push_core_value(Value::F64(value.to_bits()))?;
            }
            OPCODE_I32_REINTERPRET_F32 => {
                let value = self.pop_core_f32_bits()?;
                self.push_core_value(Value::I32(value))?;
            }
            OPCODE_I64_REINTERPRET_F64 => {
                let value = self.pop_core_f64_bits()?;
                self.push_core_value(Value::I64(value))?;
            }
            OPCODE_F32_REINTERPRET_I32 => {
                let value = self.pop_core_i32()?;
                self.push_core_value(Value::F32(value))?;
            }
            OPCODE_F64_REINTERPRET_I64 => {
                let value = self.pop_core_i64()?;
                self.push_core_value(Value::F64(value))?;
            }
            OPCODE_I32_EXTEND8_S => {
                let value = self.pop_core_i32()? as i8 as i32 as u32;
                self.push_core_value(Value::I32(value))?;
            }
            OPCODE_I32_EXTEND16_S => {
                let value = self.pop_core_i32()? as i16 as i32 as u32;
                self.push_core_value(Value::I32(value))?;
            }
            OPCODE_I64_EXTEND8_S => {
                let value = self.pop_core_i64()? as i8 as i64 as u64;
                self.push_core_value(Value::I64(value))?;
            }
            OPCODE_I64_EXTEND16_S => {
                let value = self.pop_core_i64()? as i16 as i64 as u64;
                self.push_core_value(Value::I64(value))?;
            }
            OPCODE_I64_EXTEND32_S => {
                let value = self.pop_core_i64()? as i32 as i64 as u64;
                self.push_core_value(Value::I64(value))?;
            }
            OPCODE_REF_IS_NULL => {
                let value = self.pop_core_funcref()?;
                self.push_core_value(Value::I32((value == u32::MAX) as u32))?;
            }
            _ => return Err(WasmError::UnsupportedOpcode(opcode)),
        }
        Ok(None)
    }

    fn exec_misc(&mut self, instr: MiscInstr) -> Result<(), WasmError> {
        match instr {
            MiscInstr::MemoryInit { data_index } => {
                self.require_data_count()?;
                let len = self.pop_core_i32()? as usize;
                let src_addr = self.pop_core_i32()? as usize;
                let dst =
                    usize::try_from(self.pop_core_i32()?).map_err(|_| WasmError::Truncated)?;
                self.core_memory_init(data_index, dst, src_addr, len)?;
            }
            MiscInstr::DataDrop { data_index } => {
                self.require_data_count()?;
                if data_index >= self.data_dropped.len()
                    || self.module.data_segments[data_index].is_none()
                {
                    return Err(invalid!("core data.drop out of range"));
                }
                self.data_dropped[data_index] = true;
            }
            MiscInstr::MemoryCopy => {
                let len = self.pop_core_i32()? as usize;
                let src =
                    usize::try_from(self.pop_core_i32()?).map_err(|_| WasmError::Truncated)?;
                let dst =
                    usize::try_from(self.pop_core_i32()?).map_err(|_| WasmError::Truncated)?;
                self.core_memory_copy(dst, src, len)?;
            }
            MiscInstr::MemoryFill => {
                let len = self.pop_core_i32()? as usize;
                let value = self.pop_core_i32()? as u8;
                let dst =
                    usize::try_from(self.pop_core_i32()?).map_err(|_| WasmError::Truncated)?;
                self.core_memory_fill(dst, value, len)?;
            }
            MiscInstr::TableInit {
                elem_index,
                table_index,
            } => {
                if table_index != 0 {
                    return Err(invalid!("core table instruction index must be zero"));
                }
                self.require_table()?;
                let len = self.pop_core_i32()? as usize;
                let src = self.pop_core_i32()? as usize;
                let dst = self.pop_core_i32()? as usize;
                self.core_table_init(elem_index, dst, src, len)?;
            }
            MiscInstr::ElemDrop { elem_index } => {
                if elem_index >= self.element_dropped.len()
                    || self.module.element_segments[elem_index].is_none()
                {
                    return Err(invalid!("core elem.drop out of range"));
                }
                self.element_dropped[elem_index] = true;
            }
            MiscInstr::TableCopy {
                dst_table,
                src_table,
            } => {
                if dst_table != 0 || src_table != 0 {
                    return Err(invalid!("core table instruction index must be zero"));
                }
                self.require_table()?;
                let len = self.pop_core_i32()? as usize;
                let src = self.pop_core_i32()? as usize;
                let dst = self.pop_core_i32()? as usize;
                self.core_table_copy(dst, src, len)?;
            }
            MiscInstr::TableGrow { table_index } => {
                if table_index != 0 {
                    return Err(invalid!("core table instruction index must be zero"));
                }
                self.require_table()?;
                let delta = self.pop_core_i32()? as usize;
                let init = self.pop_core_funcref()?;
                if init != u32::MAX {
                    self.module.core_func_type_index(init)?;
                }
                let previous = self.table_size;
                let Some(new_size) = self.table_size.checked_add(delta) else {
                    self.push_core_value(Value::I32(u32::MAX))?;
                    return Ok(());
                };
                if new_size > self.module.table_max {
                    self.push_core_value(Value::I32(u32::MAX))?;
                } else {
                    for slot in self
                        .table_functions
                        .iter_mut()
                        .take(new_size)
                        .skip(self.table_size)
                    {
                        *slot = init;
                    }
                    self.table_size = new_size;
                    self.push_core_value(Value::I32(previous as u32))?;
                }
            }
            MiscInstr::TableSize { table_index } => {
                if table_index != 0 {
                    return Err(invalid!("core table instruction index must be zero"));
                }
                self.require_table()?;
                self.push_core_value(Value::I32(self.table_size as u32))?;
            }
            MiscInstr::TableFill { table_index } => {
                if table_index != 0 {
                    return Err(invalid!("core table instruction index must be zero"));
                }
                self.require_table()?;
                let len = self.pop_core_i32()? as usize;
                let value = self.pop_core_funcref()?;
                let start = self.pop_core_i32()? as usize;
                if value != u32::MAX {
                    self.module.core_func_type_index(value)?;
                }
                self.core_table_fill(start, value, len)?;
            }
        }
        Ok(())
    }

    fn prepare_wasip1_completion(
        &self,
        expected: PendingWasip1Call,
        result: Wasip1Result,
    ) -> Result<PreparedWasip1Completion, WasmError> {
        match self.pending.as_ref() {
            Some(PendingExecution::Wasip1(call)) if *call == expected => {}
            Some(_) => return Err(WasmError::PendingMismatch),
            None => return Err(WasmError::PendingRequired),
        }
        if result.count() != expected.result_count() {
            return Err(WasmError::PendingMismatch);
        }
        self.value_len
            .checked_add(result.count())
            .filter(|len| *len <= CORE_WASM_VALUE_STACK_CAPACITY)
            .ok_or(WasmError::StackOverflow)?;
        Ok(PreparedWasip1Completion {
            call: expected,
            result,
        })
    }

    fn commit_wasip1_completion(&mut self, prepared: PreparedWasip1Completion) {
        debug_assert_eq!(self.pending, Some(PendingExecution::Wasip1(prepared.call)));
        self.pending = None;
        if let Wasip1Result::I32(value) = prepared.result {
            debug_assert!(self.value_len < CORE_WASM_VALUE_STACK_CAPACITY);
            self.values[self.value_len] = Value::I32(value);
            self.value_len += 1;
        }
    }

    pub(super) fn finish_memory_grow_event(
        &mut self,
        expected: MemoryGrowEvent,
        grant: bool,
    ) -> Result<(), WasmError> {
        let pending = self.pending.take().ok_or(WasmError::PendingRequired)?;
        let PendingExecution::MemoryGrow(event) = pending else {
            self.pending = Some(pending);
            return Err(WasmError::PendingMismatch);
        };
        if event != expected {
            self.pending = Some(PendingExecution::MemoryGrow(event));
            return Err(WasmError::PendingMismatch);
        }
        if self.value_len >= CORE_WASM_VALUE_STACK_CAPACITY {
            self.pending = Some(PendingExecution::MemoryGrow(event));
            return Err(WasmError::StackOverflow);
        }
        if grant {
            let Some(new_pages) = event.previous_pages.checked_add(event.requested_pages) else {
                self.pending = Some(PendingExecution::MemoryGrow(event));
                return Err(WasmError::Truncated);
            };
            if new_pages > event.max_pages {
                self.pending = Some(PendingExecution::MemoryGrow(event));
                return Err(WasmError::PendingMismatch);
            }
            if let Err(error) = self.memory.commit_pages(new_pages) {
                self.pending = Some(PendingExecution::MemoryGrow(event));
                return Err(error);
            }
            self.values[self.value_len] = Value::I32(event.previous_pages);
        } else {
            self.values[self.value_len] = Value::I32(u32::MAX);
        }
        self.value_len += 1;
        Ok(())
    }

    #[cfg(test)]
    fn memory_pages(&self) -> u32 {
        self.memory.committed_pages()
    }

    pub(super) fn read_memory(&self, addr: u32, out: &mut [u8]) -> Result<(), WasmError> {
        let range = self.core_memory_range(addr, out.len())?;
        let bytes = self.memory.get(range).ok_or(WasmError::Truncated)?;
        out.copy_from_slice(bytes);
        Ok(())
    }

    pub(super) fn write_memory(&mut self, addr: u32, bytes: &[u8]) -> Result<(), WasmError> {
        let range = self.core_memory_range(addr, bytes.len())?;
        let dst = self.memory.get_mut(range).ok_or(WasmError::Truncated)?;
        dst.copy_from_slice(bytes);
        Ok(())
    }

    pub(super) fn read_memory_u32(&self, addr: u32) -> Result<u32, WasmError> {
        let offset = self.core_translate_addr(addr)?;
        self.core_read_u32(offset)
    }

    pub(super) fn write_memory_u32(&mut self, addr: u32, value: u32) -> Result<(), WasmError> {
        let offset = self.core_translate_addr(addr)?;
        self.core_write_u32(offset, value)
    }

    pub(super) fn write_filestat(&mut self, addr: u32, stat: FileStat) -> Result<(), WasmError> {
        let mut bytes = [0u8; WASIP1_FILESTAT_SIZE];
        bytes[WASIP1_FILESTAT_FILETYPE_OFFSET] = stat.filetype();
        bytes[WASIP1_FILESTAT_NLINK_OFFSET..WASIP1_FILESTAT_NLINK_OFFSET + 8]
            .copy_from_slice(&(1u64).to_le_bytes());
        bytes[WASIP1_FILESTAT_SIZE_OFFSET..WASIP1_FILESTAT_SIZE_OFFSET + 8]
            .copy_from_slice(&stat.size().to_le_bytes());
        self.write_memory(addr, &bytes)
    }

    fn publish_initial_data_segments(&mut self, layout: InitialMemoryLayout) {
        let segments = self.module.data_segments;
        for segment in segments.into_iter().flatten() {
            if !segment.active {
                continue;
            }
            let start = segment.offset as usize;
            let end = start + segment.bytes.len();
            debug_assert!(end <= layout.committed_len);
            self.memory[start..end].copy_from_slice(segment.bytes);
        }
    }

    fn push_frame(&mut self, function_index: u32) -> Result<(), WasmError> {
        if function_index < self.module.import_count as u32 {
            return Err(invalid!("cannot push import frame"));
        }
        let body = self.module.core_function_body(function_index)?;
        let type_index = self.module.core_func_type_index(function_index)?;
        let ty = self.module.core_func_type(type_index)?;
        let arg_start = self
            .value_len
            .checked_sub(ty.param_count)
            .ok_or(WasmError::StackUnderflow)?;
        for index in 0..ty.param_count {
            let value = self.values[arg_start + index];
            if value.kind() != ty.params[index] {
                return Err(invalid!("core call argument type mismatch"));
            }
        }
        self.value_len = arg_start;
        {
            let control_base = self.control_len;
            let slot = self
                .frames
                .get_mut(self.frame_len)
                .ok_or(WasmError::StackOverflow)?;
            *slot = Frame::empty();
            slot.code = &body.body[body.code_start as usize..];
            slot.local_count = body.local_count as usize;
            slot.control_base = control_base;
            slot.control_len = 0;

            for index in 0..ty.param_count {
                slot.locals
                    .initialize(index, self.values[arg_start + index])?;
            }
            // Local declarations remain borrowed from the immutable module.
            // Expand only the called function's locals into its active frame.
            let mut declarations = Reader::new(&body.body[..body.code_start as usize]);
            let groups = declarations.read_var_u32()?;
            let mut next = ty.param_count;
            for _ in 0..groups {
                let count = declarations.read_var_u32()? as usize;
                let kind = ValueKind::decode(declarations.read_u8()?)?;
                let end = next.checked_add(count).ok_or(WasmError::StackOverflow)?;
                slot.locals.initialize_range(next..end, Value::zero(kind))?;
                next = end;
            }
            if next != body.local_count as usize || !declarations.is_empty() {
                return Err(invalid!("core local declaration mismatch"));
            }
        }
        self.frame_len += 1;
        self.control_target_frame = CORE_WASM_CONTROL_TARGET_FRAME_NONE;
        Ok(())
    }

    fn pop_frame(&mut self) -> Result<(), WasmError> {
        if self.frame_len == 0 {
            return Err(WasmError::StackUnderflow);
        }
        let control_base = self.frames[self.frame_len - 1].control_base;
        self.control_len = control_base;
        self.frame_len -= 1;
        if self.frame_len == 0 {
            self.done = true;
            self.control_len = 0;
            self.control_target_count = 0;
            self.control_target_frame = CORE_WASM_CONTROL_TARGET_FRAME_NONE;
        } else {
            self.control_target_frame = CORE_WASM_CONTROL_TARGET_FRAME_NONE;
        }
        Ok(())
    }

    fn expect_import_signature(
        ty: FuncType,
        params: &[ValueKind],
        result_count: usize,
        diagnostic: u16,
    ) -> Result<(), WasmError> {
        if ty.param_count != params.len() || ty.result_count != result_count {
            return Err(WasmError::Invalid(diagnostic));
        }
        for (index, expected) in params.iter().copied().enumerate() {
            if ty.params[index] != expected {
                return Err(WasmError::Invalid(diagnostic));
            }
        }
        Ok(())
    }

    fn pop_import_fd(&mut self) -> Result<u8, WasmError> {
        let fd = self.pop_core_i32()?;
        if fd > u8::MAX as u32 {
            return Err(invalid!("fd does not fit u8"));
        }
        Ok(fd as u8)
    }

    fn begin_wasip1_import(&mut self, row: Wasip1Row) -> Result<PendingWasip1Call, WasmError> {
        match row {
            Wasip1Row::FdWrite => {
                let nwritten = self.pop_core_i32()?;
                let iovs_len = self.pop_core_i32()?;
                let iovs = self.pop_core_i32()?;
                let fd = self.pop_import_fd()?;
                Ok(PendingWasip1Call::FdWrite(FdWriteCall {
                    fd,
                    iovs,
                    iovs_len,
                    nwritten,
                }))
            }
            Wasip1Row::FdRead => {
                let nread = self.pop_core_i32()?;
                let iovs_len = self.pop_core_i32()?;
                let iovs = self.pop_core_i32()?;
                let fd = self.pop_import_fd()?;
                Ok(PendingWasip1Call::FdRead(FdReadCall {
                    fd,
                    iovs,
                    iovs_len,
                    nread,
                }))
            }
            Wasip1Row::FdFdstatGet => {
                let out_ptr = self.pop_core_i32()?;
                let fd = self.pop_import_fd()?;
                Ok(PendingWasip1Call::FdFdstatGet(FdRequestCall {
                    fd,
                    out_ptr,
                }))
            }
            Wasip1Row::FdPrestatGet => {
                let out_ptr = self.pop_core_i32()?;
                let fd = self.pop_import_fd()?;
                Ok(PendingWasip1Call::FdPrestatGet(FdRequestCall {
                    fd,
                    out_ptr,
                }))
            }
            Wasip1Row::FdPrestatDirName => {
                let path_len = self.pop_core_i32()?;
                let path_ptr = self.pop_core_i32()?;
                let fd = self.pop_import_fd()?;
                Ok(PendingWasip1Call::FdPrestatDirName(FdPrestatDirNameCall {
                    fd,
                    path_ptr,
                    path_len,
                }))
            }
            Wasip1Row::FdFilestatGet => {
                let out_ptr = self.pop_core_i32()?;
                let fd = self.pop_import_fd()?;
                Ok(PendingWasip1Call::FdFilestatGet(FdRequestCall {
                    fd,
                    out_ptr,
                }))
            }
            Wasip1Row::FdClose => {
                let fd = self.pop_import_fd()?;
                Ok(PendingWasip1Call::FdClose(FdRequestCall { fd, out_ptr: 0 }))
            }
            Wasip1Row::FdReaddir => {
                let bufused = self.pop_core_i32()?;
                let cookie = self.pop_core_i64()?;
                let buf_len = self.pop_core_i32()?;
                let buf = self.pop_core_i32()?;
                let fd = self.pop_import_fd()?;
                Ok(PendingWasip1Call::FdReaddir(FdReaddirCall {
                    fd,
                    buf,
                    buf_len,
                    cookie,
                    bufused,
                }))
            }
            Wasip1Row::ClockResGet => {
                let resolution_ptr = self.pop_core_i32()?;
                let clock_id = self.pop_core_i32()?;
                Ok(PendingWasip1Call::ClockResGet(ClockResGetCall {
                    clock_id,
                    resolution_ptr,
                }))
            }
            Wasip1Row::ClockTimeGet => {
                let time_ptr = self.pop_core_i32()?;
                let precision = self.pop_core_i64()?;
                let clock_id = self.pop_core_i32()?;
                Ok(PendingWasip1Call::ClockTimeGet(ClockTimeGetCall {
                    clock_id,
                    precision,
                    time_ptr,
                }))
            }
            Wasip1Row::PollOneoff => {
                let nevents = self.pop_core_i32()?;
                let nsubscriptions = self.pop_core_i32()?;
                let out_ptr = self.pop_core_i32()?;
                let in_ptr = self.pop_core_i32()?;
                Ok(PendingWasip1Call::PollOneoff(PollOneoffCall {
                    in_ptr,
                    out_ptr,
                    nsubscriptions,
                    nevents,
                }))
            }
            Wasip1Row::RandomGet => {
                let buf_len = self.pop_core_i32()?;
                let buf = self.pop_core_i32()?;
                Ok(PendingWasip1Call::RandomGet(RandomGetCall { buf, buf_len }))
            }
            Wasip1Row::PathOpen => {
                let opened_fd_ptr = self.pop_core_i32()?;
                let fd_flags = self.pop_core_i32()?;
                // Inheriting rights cannot authorize this descriptor's base I/O.
                self.pop_core_i64()?;
                let rights_base = self.pop_core_i64()?;
                let open_flags = self.pop_core_i32()?;
                let path_len = self.pop_core_i32()?;
                let path_ptr = self.pop_core_i32()?;
                self.pop_core_i32()?;
                let fd = self.pop_import_fd()?;
                Ok(PendingWasip1Call::PathOpen(PathOpenCall {
                    fd,
                    path_ptr,
                    path_len,
                    rights_base,
                    open_flags,
                    fd_flags,
                    opened_fd_ptr,
                }))
            }
            Wasip1Row::PathFilestatGet => {
                let stat_ptr = self.pop_core_i32()?;
                let path_len = self.pop_core_i32()?;
                let path_ptr = self.pop_core_i32()?;
                let flags = self.pop_core_i32()?;
                let fd = self.pop_import_fd()?;
                Ok(PendingWasip1Call::PathFilestatGet(PathFilestatGetCall {
                    fd,
                    flags,
                    path_ptr,
                    path_len,
                    stat_ptr,
                }))
            }
            Wasip1Row::ArgsSizesGet => {
                let argv_buf_size_ptr = self.pop_core_i32()?;
                let argc_ptr = self.pop_core_i32()?;
                Ok(PendingWasip1Call::ArgsSizesGet(ArgsSizesGetCall {
                    argc_ptr,
                    argv_buf_size_ptr,
                }))
            }
            Wasip1Row::ArgsGet => {
                let argv_buf = self.pop_core_i32()?;
                let argv = self.pop_core_i32()?;
                Ok(PendingWasip1Call::ArgsGet(ArgsGetCall { argv, argv_buf }))
            }
            Wasip1Row::EnvironSizesGet => {
                let environ_buf_size_ptr = self.pop_core_i32()?;
                let environ_count_ptr = self.pop_core_i32()?;
                Ok(PendingWasip1Call::EnvironSizesGet(EnvironSizesGetCall {
                    environ_count_ptr,
                    environ_buf_size_ptr,
                }))
            }
            Wasip1Row::EnvironGet => {
                let environ_buf = self.pop_core_i32()?;
                let environ = self.pop_core_i32()?;
                Ok(PendingWasip1Call::EnvironGet(EnvironGetCall {
                    environ,
                    environ_buf,
                }))
            }
            Wasip1Row::ProcExit => {
                let code = self.pop_core_i32()?;
                Ok(PendingWasip1Call::ProcExit(code))
            }
        }
    }

    fn call_core_import(&mut self, function_index: u32) -> Result<ExecutionEvent, WasmError> {
        let row = self.module.import_plan.entry(function_index)?;
        let call = self.begin_wasip1_import(row)?;
        self.pending = Some(PendingExecution::Wasip1(call));
        Ok(ExecutionEvent::Wasip1Call)
    }

    fn current_frame(&self) -> Result<&Frame<'a>, WasmError> {
        let index = self.current_frame_index()?;
        self.frames.get(index).ok_or(WasmError::StackUnderflow)
    }

    fn current_frame_mut(&mut self) -> Result<&mut Frame<'a>, WasmError> {
        let index = self.current_frame_index()?;
        self.frames.get_mut(index).ok_or(WasmError::StackUnderflow)
    }

    fn current_frame_index(&self) -> Result<usize, WasmError> {
        if self.frame_len == 0 {
            return Err(WasmError::StackUnderflow);
        }
        Ok(self.frame_len - 1)
    }

    fn current_instr(&mut self) -> Result<Instr, WasmError> {
        let opcode = self.current_read_u8()?;
        match opcode {
            OPCODE_NOP => Ok(Instr::Nop),
            OPCODE_BLOCK | OPCODE_LOOP | OPCODE_IF => {
                let block_type = self.current_read_u8()?;
                let (result_count, result_kind) = decode_core_block_type(block_type)?;
                self.ensure_current_frame_control_targets()?;
                let target = self.current_control_target(self.current_frame()?.pc)?;
                let mut control = ControlInstr::new(result_count, result_kind);
                if target.end_pos == CoreControlTarget::NONE {
                    return Err(invalid!("core control target missing end"));
                }
                control.else_pos = target.else_pos;
                control.end_pos = target.end_pos;
                match opcode {
                    OPCODE_BLOCK => Ok(Instr::Block(control)),
                    OPCODE_LOOP => Ok(Instr::Loop(control)),
                    _ => Ok(Instr::If(control)),
                }
            }
            OPCODE_ELSE => Ok(Instr::Else),
            OPCODE_END => Ok(Instr::End),
            OPCODE_BR | OPCODE_BR_IF | OPCODE_CALL | OPCODE_LOCAL_GET | OPCODE_LOCAL_SET
            | OPCODE_LOCAL_TEE | OPCODE_GLOBAL_GET | OPCODE_GLOBAL_SET | OPCODE_REF_FUNC
            | OPCODE_TABLE_GET | OPCODE_TABLE_SET | OPCODE_MEMORY_SIZE | OPCODE_MEMORY_GROW => {
                Ok(Instr::U32(opcode, self.current_read_var_u32()?))
            }
            OPCODE_BR_TABLE => Ok(Instr::BrTable(self.current_br_table()?)),
            OPCODE_CALL_INDIRECT => {
                let type_index = self.current_read_var_u32()?;
                let table_index = self.current_read_var_u32()?;
                Ok(Instr::CallIndirect {
                    type_index,
                    table_index,
                })
            }
            OPCODE_I32_LOAD | OPCODE_I64_LOAD | OPCODE_F32_LOAD | OPCODE_F64_LOAD
            | OPCODE_I32_LOAD8_S | OPCODE_I32_LOAD8_U | OPCODE_I32_LOAD16_S
            | OPCODE_I32_LOAD16_U | OPCODE_I64_LOAD8_S | OPCODE_I64_LOAD8_U
            | OPCODE_I64_LOAD16_S | OPCODE_I64_LOAD16_U | OPCODE_I64_LOAD32_S
            | OPCODE_I64_LOAD32_U | OPCODE_I32_STORE | OPCODE_I64_STORE | OPCODE_F32_STORE
            | OPCODE_F64_STORE | OPCODE_I32_STORE8 | OPCODE_I32_STORE16 | OPCODE_I64_STORE8
            | OPCODE_I64_STORE16 | OPCODE_I64_STORE32 => {
                self.current_read_var_u32()?;
                Ok(Instr::Mem {
                    opcode,
                    offset: self.current_read_var_u32()?,
                })
            }
            OPCODE_I32_CONST => Ok(Instr::I32Const(self.current_read_var_i32()? as u32)),
            OPCODE_I64_CONST => Ok(Instr::I64Const(self.current_read_var_i64()? as u64)),
            OPCODE_F32_CONST => Ok(Instr::F32Const(self.current_read_fixed_u32()?)),
            OPCODE_F64_CONST => Ok(Instr::F64Const(self.current_read_fixed_u64()?)),
            OPCODE_REF_NULL => Ok(Instr::U32(opcode, self.current_read_u8()? as u32)),
            OPCODE_MISC => Ok(Instr::Misc(self.current_misc_instr()?)),
            _ => Ok(Instr::Simple(opcode)),
        }
    }

    fn current_control_target(&self, start_pos: usize) -> Result<CoreControlTarget, WasmError> {
        self.control_targets
            .get(..self.control_target_count)
            .ok_or(invalid!("core control target range out of bounds"))?
            .iter()
            .copied()
            .find(|target| target.start() == start_pos)
            .ok_or(invalid!("core control target missing"))
    }

    fn ensure_current_frame_control_targets(&mut self) -> Result<(), WasmError> {
        let frame_index = self.current_frame_index()?;
        if self.control_target_frame == frame_index as u8 {
            return Ok(());
        }
        let code: &'a [u8] = self.frames[frame_index].code;
        self.control_target_count = decode_core_control_targets(code, &mut self.control_targets)?;
        self.control_target_frame = frame_index as u8;
        Ok(())
    }

    fn decode_current<T>(
        &mut self,
        decode: impl FnOnce(&mut Reader<'a>) -> Result<T, WasmError>,
    ) -> Result<T, WasmError> {
        let frame = self.current_frame_mut()?;
        let mut reader = Reader {
            bytes: frame.code,
            pos: frame.pc,
        };
        let value = decode(&mut reader)?;
        frame.pc = reader.pos;
        Ok(value)
    }

    fn current_read_u8(&mut self) -> Result<u8, WasmError> {
        self.decode_current(Reader::read_u8)
    }

    fn current_read_var_u32(&mut self) -> Result<u32, WasmError> {
        self.decode_current(Reader::read_var_u32)
    }

    fn current_read_var_i32(&mut self) -> Result<i32, WasmError> {
        self.decode_current(Reader::read_var_i32)
    }

    fn current_read_var_i64(&mut self) -> Result<i64, WasmError> {
        self.decode_current(Reader::read_var_i64)
    }

    fn current_read_fixed_u32(&mut self) -> Result<u32, WasmError> {
        self.decode_current(Reader::read_fixed_u32)
    }

    fn current_read_fixed_u64(&mut self) -> Result<u64, WasmError> {
        self.decode_current(Reader::read_fixed_u64)
    }

    fn current_br_table(&mut self) -> Result<BrTableInstr, WasmError> {
        self.decode_current(decode_core_br_table)
    }

    fn current_misc_instr(&mut self) -> Result<MiscInstr, WasmError> {
        self.decode_current(decode_core_misc_instr)
    }

    fn push_core_value(&mut self, value: Value) -> Result<(), WasmError> {
        let slot = self
            .values
            .get_mut(self.value_len)
            .ok_or(WasmError::StackOverflow)?;
        *slot = value;
        self.value_len += 1;
        Ok(())
    }

    fn pop_core_value(&mut self) -> Result<Value, WasmError> {
        if self.value_len == 0 {
            return Err(WasmError::StackUnderflow);
        }
        self.value_len -= 1;
        Ok(self.values[self.value_len])
    }

    fn pop_core_i32(&mut self) -> Result<u32, WasmError> {
        if self.value_len == 0 {
            return Err(WasmError::StackUnderflow);
        }
        self.value_len -= 1;
        match self.values[self.value_len] {
            Value::I32(value) => Ok(value),
            _ => Err(invalid!("expected i32 core value")),
        }
    }

    fn pop_core_i64(&mut self) -> Result<u64, WasmError> {
        if self.value_len == 0 {
            return Err(WasmError::StackUnderflow);
        }
        self.value_len -= 1;
        match self.values[self.value_len] {
            Value::I64(value) => Ok(value),
            _ => Err(invalid!("expected i64 core value")),
        }
    }

    fn pop_core_f32_bits(&mut self) -> Result<u32, WasmError> {
        if self.value_len == 0 {
            return Err(WasmError::StackUnderflow);
        }
        self.value_len -= 1;
        match self.values[self.value_len] {
            Value::F32(value) => Ok(value),
            _ => Err(invalid!("expected f32 core value")),
        }
    }

    fn pop_core_f64_bits(&mut self) -> Result<u64, WasmError> {
        if self.value_len == 0 {
            return Err(WasmError::StackUnderflow);
        }
        self.value_len -= 1;
        match self.values[self.value_len] {
            Value::F64(value) => Ok(value),
            _ => Err(invalid!("expected f64 core value")),
        }
    }

    fn pop_core_f32(&mut self) -> Result<f32, WasmError> {
        Ok(f32::from_bits(self.pop_core_f32_bits()?))
    }

    fn pop_core_f64(&mut self) -> Result<f64, WasmError> {
        Ok(f64::from_bits(self.pop_core_f64_bits()?))
    }

    fn pop_core_funcref(&mut self) -> Result<u32, WasmError> {
        if self.value_len == 0 {
            return Err(WasmError::StackUnderflow);
        }
        self.value_len -= 1;
        match self.values[self.value_len] {
            Value::FuncRef(value) => Ok(value),
            _ => Err(invalid!("expected funcref core value")),
        }
    }

    fn set_core_local(&mut self, local: usize, value: Value) -> Result<(), WasmError> {
        let frame = self.current_frame_mut()?;
        if local >= frame.local_count {
            return Err(invalid!("core local.set inactive local"));
        }
        // Initialization gives every local its declared kind. All later writes
        // pass this check before mutation, so the value retains that kind.
        if value.kind()
            != frame
                .locals
                .get(local)
                .ok_or(WasmError::StackOverflow)?
                .kind()
        {
            return Err(invalid!("core local type mismatch"));
        }
        frame.locals.initialize(local, value)
    }

    fn push_core_control(&mut self, control: ControlFrame) -> Result<(), WasmError> {
        let frame_index = self.current_frame_index()?;
        let control_base = self.frames[frame_index].control_base;
        let local_len = self.frames[frame_index].control_len;
        let pool_index = control_base
            .checked_add(local_len)
            .ok_or(WasmError::StackOverflow)?;
        if pool_index != self.control_len {
            return Err(invalid!("core control pool out of sync"));
        }
        let slot = self
            .controls
            .get_mut(pool_index)
            .ok_or(WasmError::StackOverflow)?;
        *slot = control;
        self.frames[frame_index].control_len = local_len + 1;
        self.control_len = pool_index + 1;
        Ok(())
    }

    fn pop_core_control(&mut self) -> Result<ControlFrame, WasmError> {
        let frame_index = self.current_frame_index()?;
        let local_len = self.frames[frame_index].control_len;
        if local_len == 0 {
            return Err(WasmError::StackUnderflow);
        }
        let next_local_len = local_len - 1;
        let pool_index = self.frames[frame_index]
            .control_base
            .checked_add(next_local_len)
            .ok_or(WasmError::StackUnderflow)?;
        if self.control_len != pool_index + 1 {
            return Err(invalid!("core control pool out of sync"));
        }
        let control = self.controls[pool_index];
        self.frames[frame_index].control_len = next_local_len;
        self.control_len = pool_index;
        Ok(control)
    }

    fn normalize_core_control_result(&mut self, control: ControlFrame) -> Result<(), WasmError> {
        if control.result_count() == 0 {
            self.value_len = self.value_len.min(control.stack_height());
            return Ok(());
        }
        let result = self.pop_core_value()?;
        if result.kind() != control.result_kind {
            return Err(invalid!("core block result type mismatch"));
        }
        self.value_len = control.stack_height();
        self.push_core_value(result)
    }

    fn core_branch(&mut self, depth: usize) -> Result<(), WasmError> {
        let frame_index = self.current_frame_index()?;
        let frame = self.frames[frame_index];
        let target_depth = depth
            .checked_add(1)
            .ok_or(invalid!("core branch target out of range"))?;
        let Some(target_index) = frame.control_len.checked_sub(target_depth) else {
            return Err(invalid!("core branch target out of range"));
        };
        let pool_index = frame
            .control_base
            .checked_add(target_index)
            .ok_or(invalid!("core branch target out of range"))?;
        let control = *self
            .controls
            .get(..self.control_len)
            .ok_or(invalid!("core control pool range out of bounds"))?
            .get(pool_index)
            .ok_or(invalid!("core branch target out of range"))?;
        if control.result_count() != 0 {
            let result = self.pop_core_value()?;
            if result.kind() != control.result_kind {
                return Err(invalid!("core branch result type mismatch"));
            }
            self.value_len = control.stack_height();
            self.push_core_value(result)?;
        } else {
            self.value_len = self.value_len.min(control.stack_height());
        }
        let next_local_len = match control.kind {
            ControlKind::Loop => target_index + 1,
            ControlKind::Block | ControlKind::If => target_index,
        };
        let next_pc = match control.kind {
            ControlKind::Loop => control.start_pos(),
            ControlKind::Block | ControlKind::If => control.end_next_pos(),
        };
        let control_base = self.frames[frame_index].control_base;
        {
            let frame = &mut self.frames[frame_index];
            frame.control_len = next_local_len;
            frame.pc = next_pc;
        }
        self.control_len = control_base + next_local_len;
        Ok(())
    }

    fn core_effective_addr(&mut self, offset: u32) -> Result<usize, WasmError> {
        let base = self.pop_core_i32()?;
        self.core_translate_addr(base.checked_add(offset).ok_or(WasmError::Truncated)?)
    }

    fn core_translate_addr(&self, addr: u32) -> Result<usize, WasmError> {
        Ok(self.core_memory_range(addr, 1)?.start)
    }

    fn core_memory_range(
        &self,
        addr: u32,
        len: usize,
    ) -> Result<core::ops::Range<usize>, WasmError> {
        let start = usize::try_from(addr).map_err(|_| WasmError::Truncated)?;
        let end = start.checked_add(len).ok_or(WasmError::Truncated)?;
        if end > self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        Ok(start..end)
    }

    fn require_memory_range(&self, addr: u32, len: usize) -> Result<(), WasmError> {
        self.core_memory_range(addr, len).map(drop)
    }

    fn core_memory_len(&self) -> Result<usize, WasmError> {
        self.require_memory()?;
        self.memory.committed_len()
    }

    fn require_memory(&self) -> Result<(), WasmError> {
        if !self.module.memory_present {
            return Err(invalid!("core memory instruction requires memory"));
        }
        Ok(())
    }

    fn require_table(&self) -> Result<(), WasmError> {
        if !self.module.table_present {
            return Err(invalid!("core table instruction requires table"));
        }
        Ok(())
    }

    fn require_data_count(&self) -> Result<(), WasmError> {
        if self.module.declared_data_count == CORE_WASM_DATA_COUNT_NONE {
            return Err(invalid!("bulk data instruction requires data count"));
        }
        Ok(())
    }

    fn core_read_u8(&self, offset: usize) -> Result<u8, WasmError> {
        if offset >= self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        self.memory.get(offset).copied().ok_or(WasmError::Truncated)
    }

    fn core_read_u16(&self, offset: usize) -> Result<u16, WasmError> {
        let end = offset.checked_add(2).ok_or(WasmError::Truncated)?;
        if end > self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        let bytes = self.memory.get(offset..end).ok_or(WasmError::Truncated)?;
        Ok(u16::from_le_bytes([bytes[0], bytes[1]]))
    }

    fn core_read_u32(&self, offset: usize) -> Result<u32, WasmError> {
        let end = offset.checked_add(4).ok_or(WasmError::Truncated)?;
        if end > self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        let bytes = self.memory.get(offset..end).ok_or(WasmError::Truncated)?;
        Ok(u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]))
    }

    fn core_read_u64(&self, offset: usize) -> Result<u64, WasmError> {
        let end = offset.checked_add(8).ok_or(WasmError::Truncated)?;
        if end > self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        let bytes = self.memory.get(offset..end).ok_or(WasmError::Truncated)?;
        Ok(u64::from_le_bytes([
            bytes[0], bytes[1], bytes[2], bytes[3], bytes[4], bytes[5], bytes[6], bytes[7],
        ]))
    }

    fn core_write_u8(&mut self, offset: usize, value: u8) -> Result<(), WasmError> {
        if offset >= self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        let byte = self.memory.get_mut(offset).ok_or(WasmError::Truncated)?;
        *byte = value;
        Ok(())
    }

    fn core_write_u16(&mut self, offset: usize, value: u16) -> Result<(), WasmError> {
        let end = offset.checked_add(2).ok_or(WasmError::Truncated)?;
        if end > self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        let bytes = self
            .memory
            .get_mut(offset..end)
            .ok_or(WasmError::Truncated)?;
        bytes.copy_from_slice(&value.to_le_bytes());
        Ok(())
    }

    fn core_write_u32(&mut self, offset: usize, value: u32) -> Result<(), WasmError> {
        let end = offset.checked_add(4).ok_or(WasmError::Truncated)?;
        if end > self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        let bytes = self
            .memory
            .get_mut(offset..end)
            .ok_or(WasmError::Truncated)?;
        bytes.copy_from_slice(&value.to_le_bytes());
        Ok(())
    }

    fn core_write_u64(&mut self, offset: usize, value: u64) -> Result<(), WasmError> {
        let end = offset.checked_add(8).ok_or(WasmError::Truncated)?;
        if end > self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        let bytes = self
            .memory
            .get_mut(offset..end)
            .ok_or(WasmError::Truncated)?;
        bytes.copy_from_slice(&value.to_le_bytes());
        Ok(())
    }

    fn core_memory_copy(&mut self, dst: usize, src: usize, len: usize) -> Result<(), WasmError> {
        let src_end = src.checked_add(len).ok_or(WasmError::Truncated)?;
        let dst_end = dst.checked_add(len).ok_or(WasmError::Truncated)?;
        let memory_len = self.core_memory_len()?;
        if src_end > memory_len || dst_end > memory_len {
            return Err(WasmError::Truncated);
        }
        self.memory.copy_within(src..src_end, dst);
        Ok(())
    }

    fn core_memory_fill(&mut self, dst: usize, value: u8, len: usize) -> Result<(), WasmError> {
        let end = dst.checked_add(len).ok_or(WasmError::Truncated)?;
        if end > self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        let bytes = self.memory.get_mut(dst..end).ok_or(WasmError::Truncated)?;
        bytes.fill(value);
        Ok(())
    }

    fn core_memory_init(
        &mut self,
        data_index: usize,
        dst: usize,
        src: usize,
        len: usize,
    ) -> Result<(), WasmError> {
        if data_index >= self.data_dropped.len() {
            return Err(invalid!("core memory.init data out of range"));
        }
        let segment = self
            .module
            .data_segments
            .get(data_index)
            .copied()
            .flatten()
            .ok_or(invalid!("core memory.init data out of range"))?;
        let src_end = src.checked_add(len).ok_or(WasmError::Truncated)?;
        let dst_end = dst.checked_add(len).ok_or(WasmError::Truncated)?;
        let source_len = if self.data_dropped[data_index] {
            0
        } else {
            segment.bytes.len()
        };
        if src_end > source_len || dst_end > self.core_memory_len()? {
            return Err(WasmError::Truncated);
        }
        let src_bytes = segment
            .bytes
            .get(src..src_end)
            .ok_or(WasmError::Truncated)?;
        let dst_bytes = self
            .memory
            .get_mut(dst..dst_end)
            .ok_or(WasmError::Truncated)?;
        dst_bytes.copy_from_slice(src_bytes);
        Ok(())
    }

    fn core_table_copy(&mut self, dst: usize, src: usize, len: usize) -> Result<(), WasmError> {
        let src_end = src.checked_add(len).ok_or(WasmError::Truncated)?;
        let dst_end = dst.checked_add(len).ok_or(WasmError::Truncated)?;
        if src_end > self.table_size || dst_end > self.table_size {
            return Err(invalid!("core table.copy out of range"));
        }
        self.table_functions.copy_within(src..src_end, dst);
        Ok(())
    }

    fn core_table_init(
        &mut self,
        elem_index: usize,
        dst: usize,
        src: usize,
        len: usize,
    ) -> Result<(), WasmError> {
        if elem_index >= self.element_dropped.len() {
            return Err(invalid!("core table.init element out of range"));
        }
        let segment = self
            .module
            .element_segments
            .get(elem_index)
            .copied()
            .flatten()
            .ok_or(invalid!("core table.init element out of range"))?;
        let src_end = src.checked_add(len).ok_or(WasmError::Truncated)?;
        let dst_end = dst.checked_add(len).ok_or(WasmError::Truncated)?;
        let source_len = if self.element_dropped[elem_index] {
            0
        } else {
            segment.function_count
        };
        if src_end > source_len || dst_end > self.table_size {
            return Err(invalid!("core table.init out of range"));
        }
        // Bounds and every encoded index were checked before mutation; the
        // module borrow keeps those source bytes immutable for this instance.
        let mut functions = Reader::new(segment.functions);
        for _ in 0..src {
            functions.read_var_u32()?;
        }
        for dst_slot in self.table_functions.iter_mut().skip(dst).take(len) {
            *dst_slot = functions.read_var_u32()?;
        }
        Ok(())
    }

    fn core_table_fill(&mut self, start: usize, value: u32, len: usize) -> Result<(), WasmError> {
        let end = start.checked_add(len).ok_or(WasmError::Truncated)?;
        if end > self.table_size {
            return Err(invalid!("core table.fill out of range"));
        }
        for slot in self.table_functions.iter_mut().take(end).skip(start) {
            *slot = value;
        }
        Ok(())
    }

    fn core_binary_i32(&mut self, op: impl FnOnce(u32, u32) -> u32) -> Result<(), WasmError> {
        let rhs = self.pop_core_i32()?;
        let lhs = self.pop_core_i32()?;
        self.push_core_value(Value::I32(op(lhs, rhs)))
    }

    fn core_binary_i64(&mut self, op: impl FnOnce(u64, u64) -> u64) -> Result<(), WasmError> {
        let rhs = self.pop_core_i64()?;
        let lhs = self.pop_core_i64()?;
        self.push_core_value(Value::I64(op(lhs, rhs)))
    }

    fn core_binary_i64_cmp(&mut self, op: impl FnOnce(u64, u64) -> bool) -> Result<(), WasmError> {
        let rhs = self.pop_core_i64()?;
        let lhs = self.pop_core_i64()?;
        self.push_core_value(Value::I32(op(lhs, rhs) as u32))
    }

    fn core_unary_f32(&mut self, op: impl FnOnce(f32) -> f32) -> Result<(), WasmError> {
        let value = self.pop_core_f32()?;
        self.push_core_value(Value::F32(op(value).to_bits()))
    }

    fn core_binary_f32(&mut self, op: impl FnOnce(f32, f32) -> f32) -> Result<(), WasmError> {
        let rhs = self.pop_core_f32()?;
        let lhs = self.pop_core_f32()?;
        self.push_core_value(Value::F32(op(lhs, rhs).to_bits()))
    }

    fn core_binary_f32_cmp(&mut self, op: impl FnOnce(f32, f32) -> bool) -> Result<(), WasmError> {
        let rhs = self.pop_core_f32()?;
        let lhs = self.pop_core_f32()?;
        self.push_core_value(Value::I32(op(lhs, rhs) as u32))
    }

    fn core_unary_f64(&mut self, op: impl FnOnce(f64) -> f64) -> Result<(), WasmError> {
        let value = self.pop_core_f64()?;
        self.push_core_value(Value::F64(op(value).to_bits()))
    }

    fn core_binary_f64(&mut self, op: impl FnOnce(f64, f64) -> f64) -> Result<(), WasmError> {
        let rhs = self.pop_core_f64()?;
        let lhs = self.pop_core_f64()?;
        self.push_core_value(Value::F64(op(lhs, rhs).to_bits()))
    }

    fn core_binary_f64_cmp(&mut self, op: impl FnOnce(f64, f64) -> bool) -> Result<(), WasmError> {
        let rhs = self.pop_core_f64()?;
        let lhs = self.pop_core_f64()?;
        self.push_core_value(Value::I32(op(lhs, rhs) as u32))
    }
}

fn wasm_f32_min(lhs: f32, rhs: f32) -> f32 {
    if lhs.is_nan() || rhs.is_nan() {
        f32::NAN
    } else {
        lhs.min(rhs)
    }
}

fn wasm_f32_abs(value: f32) -> f32 {
    f32::from_bits(value.to_bits() & 0x7fff_ffff)
}

fn wasm_f32_neg(value: f32) -> f32 {
    f32::from_bits(value.to_bits() ^ 0x8000_0000)
}

fn wasm_f32_trunc(value: f32) -> f32 {
    if !value.is_finite() || wasm_f32_abs(value) >= 9_223_372_036_854_775_808.0 {
        return value;
    }
    let truncated = (value as i64) as f32;
    if truncated == 0.0 {
        f32::from_bits(value.to_bits() & 0x8000_0000)
    } else {
        truncated
    }
}

fn wasm_f32_floor(value: f32) -> f32 {
    let truncated = wasm_f32_trunc(value);
    if truncated > value {
        truncated - 1.0
    } else {
        truncated
    }
}

fn wasm_f32_ceil(value: f32) -> f32 {
    let truncated = wasm_f32_trunc(value);
    if truncated < value {
        truncated + 1.0
    } else {
        truncated
    }
}

fn wasm_f32_nearest(value: f32) -> f32 {
    if !value.is_finite() {
        return value;
    }
    let floor = wasm_f32_floor(value);
    let ceil = wasm_f32_ceil(value);
    let floor_delta = value - floor;
    let ceil_delta = ceil - value;
    if floor_delta < ceil_delta {
        floor
    } else if ceil_delta < floor_delta {
        ceil
    } else if ((floor as i64) & 1) == 0 {
        floor
    } else {
        ceil
    }
}

fn wasm_f32_max(lhs: f32, rhs: f32) -> f32 {
    if lhs.is_nan() || rhs.is_nan() {
        f32::NAN
    } else {
        lhs.max(rhs)
    }
}

fn wasm_f32_copysign(lhs: f32, rhs: f32) -> f32 {
    f32::from_bits((lhs.to_bits() & 0x7fff_ffff) | (rhs.to_bits() & 0x8000_0000))
}

fn wasm_f64_min(lhs: f64, rhs: f64) -> f64 {
    if lhs.is_nan() || rhs.is_nan() {
        f64::NAN
    } else {
        lhs.min(rhs)
    }
}

fn wasm_f64_abs(value: f64) -> f64 {
    f64::from_bits(value.to_bits() & 0x7fff_ffff_ffff_ffff)
}

fn wasm_f64_neg(value: f64) -> f64 {
    f64::from_bits(value.to_bits() ^ 0x8000_0000_0000_0000)
}

fn wasm_f64_trunc(value: f64) -> f64 {
    if !value.is_finite() || wasm_f64_abs(value) >= 9_223_372_036_854_775_808.0 {
        return value;
    }
    let truncated = (value as i64) as f64;
    if truncated == 0.0 {
        f64::from_bits(value.to_bits() & 0x8000_0000_0000_0000)
    } else {
        truncated
    }
}

fn wasm_f64_floor(value: f64) -> f64 {
    let truncated = wasm_f64_trunc(value);
    if truncated > value {
        truncated - 1.0
    } else {
        truncated
    }
}

fn wasm_f64_ceil(value: f64) -> f64 {
    let truncated = wasm_f64_trunc(value);
    if truncated < value {
        truncated + 1.0
    } else {
        truncated
    }
}

fn wasm_f64_nearest(value: f64) -> f64 {
    if !value.is_finite() {
        return value;
    }
    let floor = wasm_f64_floor(value);
    let ceil = wasm_f64_ceil(value);
    let floor_delta = value - floor;
    let ceil_delta = ceil - value;
    if floor_delta < ceil_delta {
        floor
    } else if ceil_delta < floor_delta {
        ceil
    } else if ((floor as i64) & 1) == 0 {
        floor
    } else {
        ceil
    }
}

fn wasm_f64_max(lhs: f64, rhs: f64) -> f64 {
    if lhs.is_nan() || rhs.is_nan() {
        f64::NAN
    } else {
        lhs.max(rhs)
    }
}

fn wasm_f64_copysign(lhs: f64, rhs: f64) -> f64 {
    f64::from_bits(
        (lhs.to_bits() & 0x7fff_ffff_ffff_ffff) | (rhs.to_bits() & 0x8000_0000_0000_0000),
    )
}

fn trunc_f32_to_i32_s(value: f32) -> Result<u32, WasmError> {
    let truncated = wasm_f32_trunc(value);
    if !(i32::MIN as f32..2_147_483_648.0_f32).contains(&truncated) {
        return Err(WasmError::Trap);
    }
    Ok(truncated as i32 as u32)
}

fn trunc_f32_to_i32_u(value: f32) -> Result<u32, WasmError> {
    let truncated = wasm_f32_trunc(value);
    if !(0.0..4_294_967_296.0_f32).contains(&truncated) {
        return Err(WasmError::Trap);
    }
    Ok(truncated as u32)
}

fn trunc_f64_to_i32_s(value: f64) -> Result<u32, WasmError> {
    let truncated = wasm_f64_trunc(value);
    if !(i32::MIN as f64..2_147_483_648.0_f64).contains(&truncated) {
        return Err(WasmError::Trap);
    }
    Ok(truncated as i32 as u32)
}

fn trunc_f64_to_i32_u(value: f64) -> Result<u32, WasmError> {
    let truncated = wasm_f64_trunc(value);
    if !(0.0..4_294_967_296.0_f64).contains(&truncated) {
        return Err(WasmError::Trap);
    }
    Ok(truncated as u32)
}

fn trunc_f32_to_i64_s(value: f32) -> Result<u64, WasmError> {
    let truncated = wasm_f32_trunc(value);
    if !(i64::MIN as f32..9_223_372_036_854_775_808.0_f32).contains(&truncated) {
        return Err(WasmError::Trap);
    }
    Ok(truncated as i64 as u64)
}

fn trunc_f32_to_i64_u(value: f32) -> Result<u64, WasmError> {
    let truncated = wasm_f32_trunc(value);
    if !(0.0..18_446_744_073_709_551_616.0_f32).contains(&truncated) {
        return Err(WasmError::Trap);
    }
    Ok(truncated as u64)
}

fn trunc_f64_to_i64_s(value: f64) -> Result<u64, WasmError> {
    let truncated = wasm_f64_trunc(value);
    if !(i64::MIN as f64..9_223_372_036_854_775_808.0_f64).contains(&truncated) {
        return Err(WasmError::Trap);
    }
    Ok(truncated as i64 as u64)
}

fn trunc_f64_to_i64_u(value: f64) -> Result<u64, WasmError> {
    let truncated = wasm_f64_trunc(value);
    if !(0.0..18_446_744_073_709_551_616.0_f64).contains(&truncated) {
        return Err(WasmError::Trap);
    }
    Ok(truncated as u64)
}

impl<'a> Vm<'a> {
    /// # Safety
    ///
    /// `dst` must point to aligned writable storage for `Self` that is not read
    /// or dropped unless this function returns `Ok(())`.
    pub(super) unsafe fn init_in_place(
        dst: *mut Self,
        module: &'a [u8],
        memory: GuestMemory<'a>,
    ) -> Result<(), WasmError> {
        // SAFETY: the caller supplies exclusive unpublished storage. The core
        // module is initialized first, the remaining interpreter fields next,
        // and the three outer `Vm` fields last.
        unsafe {
            let core = core::ptr::addr_of_mut!((*dst).core);
            let core_module = core::ptr::addr_of_mut!((*core).module);
            Module::parse_in_place(core_module, module)?;
            Interpreter::init_from_parsed_module_in_place(core, memory)?;
            core::ptr::addr_of_mut!((*dst).args_layout).write(None);
            core::ptr::addr_of_mut!((*dst).environ_layout).write(None);
            core::ptr::addr_of_mut!((*dst).state).write(VmState::Running);
        }
        Ok(())
    }

    pub(super) fn resume(&mut self, budget: BudgetRun) -> Result<VmEvent, WasmError> {
        match self.state {
            VmState::Running => {}
            VmState::Exited(status) => return Ok(VmEvent::Exit(status)),
            VmState::Faulted(error) => return Err(error),
        }
        let run_result = self.core.run(budget.fuel());
        match run_result {
            Ok(ExecutionEvent::Done) => {
                self.state = VmState::Exited(0);
                Ok(VmEvent::Exit(0))
            }
            Ok(ExecutionEvent::MemoryGrow(event)) => Ok(VmEvent::MemoryGrow(event)),
            Ok(ExecutionEvent::Wasip1Call) => match self.translate_wasip1_import() {
                Ok(event) => Ok(event),
                Err(error) => {
                    self.state = VmState::Faulted(error);
                    Err(error)
                }
            },
            Err(WasmError::FuelExhausted) => Ok(VmEvent::BudgetExpired(BudgetExpired::new(
                budget.run_id(),
                budget.generation(),
            ))),
            Err(WasmError::PendingCall) => Err(WasmError::PendingCall),
            Err(error) => {
                self.state = VmState::Faulted(error);
                Err(error)
            }
        }
    }

    pub(super) const fn import_plan_diagnostics(&self) -> ImportPlanDiagnostics {
        self.core.module.import_plan.diagnostics()
    }

    pub(super) fn finish_memory_grow_event(
        &mut self,
        expected: MemoryGrowEvent,
        grant: bool,
    ) -> Result<(), WasmError> {
        self.core.finish_memory_grow_event(expected, grant)
    }

    pub(super) fn finish_fd_close(
        &mut self,
        call: FdRequestCall,
        errno: u32,
    ) -> Result<(), WasmError> {
        let completion = self.core.prepare_wasip1_completion(
            PendingWasip1Call::FdClose(call),
            Wasip1Result::I32(errno),
        )?;
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_fd_write(
        &mut self,
        call: FdWriteCall,
        written: u32,
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::FdWrite(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        let published = if errno == 0 {
            let requested = self.fd_write_total_len(call)?;
            if written > requested.min(WASIP1_IO_CHUNK_CAPACITY as u32) {
                return Err(unsupported!("fd_write reply exceeds requested bytes"));
            }
            written
        } else {
            0
        };
        self.core.require_memory_range(call.nwritten, 4)?;
        self.core.write_memory_u32(call.nwritten, published)?;
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_fd_read(
        &mut self,
        call: FdReadCall,
        bytes: &[u8],
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::FdRead(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            let (dst, max_len) = self.fd_read_iovec(call)?;
            if bytes.len() > max_len as usize {
                return Err(unsupported!("fd_read reply exceeds iovec"));
            }
            self.core.require_memory_range(dst, bytes.len())?;
            self.core.require_memory_range(call.nread, 4)?;
            self.core.write_memory(dst, bytes)?;
            self.core.write_memory_u32(call.nread, bytes.len() as u32)?;
        } else {
            self.core.require_memory_range(call.nread, 4)?;
            self.core.write_memory_u32(call.nread, 0)?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_fd_fdstat_get(
        &mut self,
        call: FdRequestCall,
        stat: FdStat,
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::FdFdstatGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            let mut bytes = [0u8; WASIP1_FDSTAT_SIZE];
            bytes[WASIP1_FDSTAT_FILETYPE_OFFSET as usize] = stat.filetype();
            bytes[WASIP1_FDSTAT_FLAGS_OFFSET as usize..WASIP1_FDSTAT_FLAGS_OFFSET as usize + 2]
                .copy_from_slice(&stat.flags().to_le_bytes());
            bytes[WASIP1_FDSTAT_RIGHTS_BASE_OFFSET as usize
                ..WASIP1_FDSTAT_RIGHTS_BASE_OFFSET as usize + 8]
                .copy_from_slice(&stat.rights_base().to_le_bytes());
            bytes[WASIP1_FDSTAT_RIGHTS_INHERITING_OFFSET as usize
                ..WASIP1_FDSTAT_RIGHTS_INHERITING_OFFSET as usize + 8]
                .copy_from_slice(&stat.rights_inheriting().to_le_bytes());
            self.core.write_memory(call.out_ptr, &bytes)?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_fd_filestat_get(
        &mut self,
        call: FdRequestCall,
        stat: FileStat,
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::FdFilestatGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            self.core.write_filestat(call.out_ptr, stat)?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_fd_prestat_get(
        &mut self,
        call: FdRequestCall,
        name_len: u32,
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::FdPrestatGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            let mut bytes = [0u8; WASIP1_PRESTAT_SIZE];
            bytes[0] = WASIP1_PRESTAT_TAG_DIR;
            bytes[WASIP1_PRESTAT_DIR_NAME_LEN_OFFSET..WASIP1_PRESTAT_DIR_NAME_LEN_OFFSET + 4]
                .copy_from_slice(&name_len.to_le_bytes());
            self.core.write_memory(call.out_ptr, &bytes)?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_fd_prestat_dir_name(
        &mut self,
        call: FdPrestatDirNameCall,
        bytes: &[u8],
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::FdPrestatDirName(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            if bytes.len() > call.path_len as usize {
                return Err(unsupported!("fd_prestat_dir_name reply exceeds buffer"));
            }
            self.core.write_memory(call.path_ptr, bytes)?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_clock_time_get(
        &mut self,
        call: ClockTimeGetCall,
        nanos: u64,
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::ClockTimeGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            self.core
                .write_memory(call.time_ptr, &nanos.to_le_bytes())?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_clock_res_get(
        &mut self,
        call: ClockResGetCall,
        resolution_nanos: u64,
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::ClockResGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            self.core
                .write_memory(call.resolution_ptr, &resolution_nanos.to_le_bytes())?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_poll_oneoff(
        &mut self,
        call: PollOneoffCall,
        ready: &[[u8; 32]],
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::PollOneoff(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            poll::PreparedWriteback::new(&mut self.core, call, ready)?.commit();
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_random_get(
        &mut self,
        call: RandomGetCall,
        bytes: &[u8],
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::RandomGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            if bytes.len() > call.buf_len as usize {
                return Err(unsupported!("random_get reply too large"));
            }
            self.core.write_memory(call.buf, bytes)?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn path_bytes(&self, call: PathOpenCall) -> Result<PathBytes, WasmError> {
        self.core.require_memory_range(call.opened_fd_ptr, 4)?;
        self.read_path_bytes(call.path_ptr, call.path_len)
    }

    pub(super) fn path_filestat_bytes(
        &self,
        call: PathFilestatGetCall,
    ) -> Result<PathBytes, WasmError> {
        self.read_path_bytes(call.path_ptr, call.path_len)
    }

    fn read_path_bytes(&self, ptr: u32, len: u32) -> Result<PathBytes, WasmError> {
        if len as usize > WASIP1_PATH_CHUNK_CAPACITY {
            return Err(WasmError::PathTooLong);
        }
        let mut bytes = [0u8; WASIP1_PATH_CHUNK_CAPACITY];
        self.core.read_memory(ptr, &mut bytes[..len as usize])?;
        Ok(PathBytes {
            bytes,
            len: len as usize,
        })
    }

    pub(super) fn finish_path_open(
        &mut self,
        call: PathOpenCall,
        opened_fd: u32,
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::PathOpen(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            self.core.write_memory_u32(call.opened_fd_ptr, opened_fd)?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_path_filestat_get(
        &mut self,
        call: PathFilestatGetCall,
        stat: FileStat,
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::PathFilestatGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            self.core.write_filestat(call.stat_ptr, stat)?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_fd_readdir(
        &mut self,
        call: FdReaddirCall,
        bytes: &[u8],
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::FdReaddir(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            if bytes.len() > call.buf_len as usize {
                return Err(unsupported!("fd_readdir reply exceeds buffer"));
            }
            self.core.require_memory_range(call.buf, bytes.len())?;
            self.core.require_memory_range(call.bufused, 4)?;
            self.core.write_memory(call.buf, bytes)?;
            self.core
                .write_memory_u32(call.bufused, bytes.len() as u32)?;
        } else {
            self.core.require_memory_range(call.bufused, 4)?;
            self.core.write_memory_u32(call.bufused, 0)?;
        }
        self.core.commit_wasip1_completion(completion);
        Ok(())
    }

    pub(super) fn finish_args_sizes_get(
        &mut self,
        call: ArgsSizesGetCall,
        argc: u32,
        argv_buf_size: u32,
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::ArgsSizesGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        let layout = if errno == 0 {
            Some(WasiVectorLayout::arguments(argc, argv_buf_size)?)
        } else {
            None
        };
        if errno == 0 {
            self.core.require_memory_range(call.argc_ptr, 4)?;
            self.core.require_memory_range(call.argv_buf_size_ptr, 4)?;
            self.core.write_memory_u32(call.argc_ptr, argc)?;
            self.core
                .write_memory_u32(call.argv_buf_size_ptr, argv_buf_size)?;
        }
        self.core.commit_wasip1_completion(completion);
        self.args_layout = layout;
        Ok(())
    }

    pub(super) fn finish_environ_sizes_get(
        &mut self,
        call: EnvironSizesGetCall,
        environ_count: u32,
        environ_buf_size: u32,
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::EnvironSizesGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        let layout = if errno == 0 {
            Some(WasiVectorLayout::environment(
                environ_count,
                environ_buf_size,
            )?)
        } else {
            None
        };
        if errno == 0 {
            self.core.require_memory_range(call.environ_count_ptr, 4)?;
            self.core
                .require_memory_range(call.environ_buf_size_ptr, 4)?;
            self.core
                .write_memory_u32(call.environ_count_ptr, environ_count)?;
            self.core
                .write_memory_u32(call.environ_buf_size_ptr, environ_buf_size)?;
        }
        self.core.commit_wasip1_completion(completion);
        self.environ_layout = layout;
        Ok(())
    }

    pub(super) fn finish_args_get(
        &mut self,
        call: ArgsGetCall,
        args: &[&[u8]],
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::ArgsGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            let layout = self.args_layout.ok_or(invalid!(
                "args_get completion requires successful args_sizes_get"
            ))?;
            self.write_cstr_vector(call.argv, call.argv_buf, args, layout)?;
        }
        self.core.commit_wasip1_completion(completion);
        self.args_layout = None;
        Ok(())
    }

    pub(super) fn finish_environ_get(
        &mut self,
        call: EnvironGetCall,
        environ: &[(&[u8], &[u8])],
        errno: u32,
    ) -> Result<(), WasmError> {
        let pending = PendingWasip1Call::EnvironGet(call);
        let completion = self
            .core
            .prepare_wasip1_completion(pending, Wasip1Result::I32(errno))?;
        if errno == 0 {
            let layout = self.environ_layout.ok_or(invalid!(
                "environ_get completion requires successful environ_sizes_get"
            ))?;
            self.write_env_vector(call.environ, call.environ_buf, environ, layout)?;
        }
        self.core.commit_wasip1_completion(completion);
        self.environ_layout = None;
        Ok(())
    }

    #[cfg(test)]
    fn read_memory(&self, addr: u32, out: &mut [u8]) -> Result<(), WasmError> {
        self.core.read_memory(addr, out)
    }

    #[cfg(test)]
    fn write_memory(&mut self, addr: u32, bytes: &[u8]) -> Result<(), WasmError> {
        self.core.write_memory(addr, bytes)
    }

    #[cfg(test)]
    fn read_memory_u32(&self, addr: u32) -> Result<u32, WasmError> {
        self.core.read_memory_u32(addr)
    }

    pub(super) fn fd_write_payload(&self, call: FdWriteCall) -> Result<InlinePayload, WasmError> {
        let mut bytes = [0u8; WASIP1_IO_CHUNK_CAPACITY];
        let payload_len = self.copy_fd_write_payload(call, &mut bytes)?;
        Ok(InlinePayload {
            bytes,
            len: payload_len as u8,
        })
    }

    pub(super) fn copy_fd_write_payload(
        &self,
        call: FdWriteCall,
        out: &mut [u8],
    ) -> Result<usize, WasmError> {
        // Validate every input region and the result counter before publishing
        // even a short write. A later invalid iovec cannot follow an external effect.
        self.core.require_memory_range(call.nwritten, 4)?;
        let payload_len = (self.fd_write_total_len(call)? as usize).min(out.len());
        let mut copied = 0usize;
        for index in 0..call.iovs_len {
            let offset = index.checked_mul(8).ok_or(WasmError::Truncated)?;
            let iov = call.iovs.checked_add(offset).ok_or(WasmError::Truncated)?;
            let ptr = self.core.read_memory_u32(iov)?;
            let len = self
                .core
                .read_memory_u32(iov.checked_add(4).ok_or(WasmError::Truncated)?)?
                as usize;
            self.core.require_memory_range(ptr, len)?;
            let take = len.min(payload_len - copied);
            if take != 0 {
                self.core
                    .read_memory(ptr, &mut out[copied..copied + take])?;
            }
            copied += take;
        }
        Ok(payload_len)
    }

    pub(super) fn fd_write_total_len(&self, call: FdWriteCall) -> Result<u32, WasmError> {
        let mut total = 0u32;
        for index in 0..call.iovs_len {
            let offset = index.checked_mul(8).ok_or(WasmError::Truncated)?;
            let iov = call.iovs.checked_add(offset).ok_or(WasmError::Truncated)?;
            let len = self
                .core
                .read_memory_u32(iov.checked_add(4).ok_or(WasmError::Truncated)?)?;
            total = total.checked_add(len).ok_or(WasmError::Truncated)?;
        }
        Ok(total)
    }

    pub(super) fn poll_oneoff_request(
        &self,
        call: PollOneoffCall,
    ) -> Result<crate::protocol::PollOneoff<'_>, WasmError> {
        poll::request(&self.core, call)
    }

    fn translate_wasip1_import(&mut self) -> Result<VmEvent, WasmError> {
        let call = self.core.pending_wasip1_call()?;
        match call {
            PendingWasip1Call::ProcExit(code) => {
                let completion = self.core.prepare_wasip1_completion(
                    PendingWasip1Call::ProcExit(code),
                    Wasip1Result::None,
                )?;
                self.core.commit_wasip1_completion(completion);
                self.state = VmState::Exited(code);
                Ok(VmEvent::Exit(code))
            }
            _ => Ok(call.into_event()),
        }
    }

    pub(super) fn fd_read_iovec(&self, call: FdReadCall) -> Result<(u32, u32), WasmError> {
        if call.iovs_len != 1 {
            return Err(unsupported!("only one fd_read iovec is supported"));
        }
        let len_addr = call.iovs.checked_add(4).ok_or(WasmError::Truncated)?;
        let pointer = self.core.read_memory_u32(call.iovs)?;
        let len = self.core.read_memory_u32(len_addr)?;
        self.core.require_memory_range(pointer, len as usize)?;
        self.core.require_memory_range(call.nread, 4)?;
        Ok((pointer, len))
    }

    fn write_cstr_vector(
        &mut self,
        ptrs: u32,
        mut buf: u32,
        items: &[&[u8]],
        expected: WasiVectorLayout,
    ) -> Result<(), WasmError> {
        let mut data_len = 0usize;
        for item in items {
            if item.contains(&0) {
                return Err(invalid!("argument contains an embedded nul byte"));
            }
            data_len = data_len
                .checked_add(item.len())
                .and_then(|len| len.checked_add(1))
                .ok_or(WasmError::Truncated)?;
        }
        if !expected.matches(items.len(), data_len) {
            return Err(invalid!("argument payload does not match advertised sizes"));
        }
        self.require_vector_ranges(ptrs, buf, items.len(), data_len)?;

        for (index, item) in items.iter().enumerate() {
            let ptr_offset = index.checked_mul(4).ok_or(WasmError::Truncated)?;
            let ptr_offset = u32::try_from(ptr_offset).map_err(|_| WasmError::Truncated)?;
            let ptr = ptrs.checked_add(ptr_offset).ok_or(WasmError::Truncated)?;
            self.core.write_memory_u32(ptr, buf)?;
            self.core.write_memory(buf, item)?;
            buf = buf
                .checked_add(u32::try_from(item.len()).map_err(|_| WasmError::Truncated)?)
                .ok_or(WasmError::Truncated)?;
            self.core.write_memory(buf, &[0])?;
            buf = buf.checked_add(1).ok_or(WasmError::Truncated)?;
        }
        Ok(())
    }

    fn write_env_vector(
        &mut self,
        ptrs: u32,
        mut buf: u32,
        items: &[(&[u8], &[u8])],
        expected: WasiVectorLayout,
    ) -> Result<(), WasmError> {
        let mut data_len = 0usize;
        for (key, value) in items {
            if key.is_empty() || key.contains(&0) || key.contains(&b'=') || value.contains(&0) {
                return Err(invalid!("environment entry is not canonical"));
            }
            data_len = data_len
                .checked_add(key.len())
                .and_then(|len| len.checked_add(value.len()))
                .and_then(|len| len.checked_add(2))
                .ok_or(WasmError::Truncated)?;
        }
        if !expected.matches(items.len(), data_len) {
            return Err(invalid!(
                "environment payload does not match advertised sizes"
            ));
        }
        self.require_vector_ranges(ptrs, buf, items.len(), data_len)?;

        for (index, (key, value)) in items.iter().enumerate() {
            let ptr_offset = index.checked_mul(4).ok_or(WasmError::Truncated)?;
            let ptr_offset = u32::try_from(ptr_offset).map_err(|_| WasmError::Truncated)?;
            let ptr = ptrs.checked_add(ptr_offset).ok_or(WasmError::Truncated)?;
            self.core.write_memory_u32(ptr, buf)?;
            self.core.write_memory(buf, key)?;
            buf = buf
                .checked_add(u32::try_from(key.len()).map_err(|_| WasmError::Truncated)?)
                .ok_or(WasmError::Truncated)?;
            self.core.write_memory(buf, b"=")?;
            buf = buf.checked_add(1).ok_or(WasmError::Truncated)?;
            self.core.write_memory(buf, value)?;
            buf = buf
                .checked_add(u32::try_from(value.len()).map_err(|_| WasmError::Truncated)?)
                .ok_or(WasmError::Truncated)?;
            self.core.write_memory(buf, &[0])?;
            buf = buf.checked_add(1).ok_or(WasmError::Truncated)?;
        }
        Ok(())
    }

    fn require_vector_ranges(
        &self,
        ptrs: u32,
        buf: u32,
        item_count: usize,
        data_len: usize,
    ) -> Result<(), WasmError> {
        let ptrs_len = item_count.checked_mul(4).ok_or(WasmError::Truncated)?;
        self.core.require_memory_range(ptrs, ptrs_len)?;
        self.core.require_memory_range(buf, data_len)?;

        let ptrs_len = u32::try_from(ptrs_len).map_err(|_| WasmError::Truncated)?;
        let data_len = u32::try_from(data_len).map_err(|_| WasmError::Truncated)?;
        ptrs.checked_add(ptrs_len).ok_or(WasmError::Truncated)?;
        buf.checked_add(data_len).ok_or(WasmError::Truncated)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CORE_WASM_BR_TABLE_CAPACITY, DEFAULT_GUEST_MEMORY_BYTES, EXTERNAL_KIND_FUNC,
        ExecutionEvent, GuestMemory, ImportPlan, Interpreter, Module, OPCODE_CALL, OPCODE_DROP,
        OPCODE_END, OPCODE_I32_CONST, OPCODE_I64_CONST, Reader, SECTION_CODE, SECTION_EXPORT,
        SECTION_FUNCTION, SECTION_IMPORT, SECTION_MEMORY, SECTION_TYPE, TEST_RESUME_FUEL,
        VALTYPE_I32, VALTYPE_I64, VM_OBJECT_BUDGET_BYTES, Vm, VmEvent, WASIP1_EVENT_SIZE,
        WASIP1_EVENTTYPE_CLOCK, WASIP1_FILETYPE_REGULAR_FILE, WasiVectorLayout, WasmError,
        decode_core_br_table, diagnostic_message_code,
    };
    use super::{
        FdStat, FileStat, WASIP1_FDSTAT_RIGHTS_BASE_OFFSET, WASIP1_FILESTAT_FILETYPE_OFFSET,
        WASIP1_FILESTAT_SIZE_OFFSET, WASIP1_PRESTAT_DIR_NAME_LEN_OFFSET, WASIP1_PRESTAT_TAG_DIR,
    };
    use crate::{
        protocol::{BudgetExpired, BudgetRun},
        wasip1::{WASIP1_PREVIEW1_MODULE, Wasip1ImportName},
    };
    use core::mem::MaybeUninit;
    use core::mem::size_of;
    use std::boxed::Box;
    use std::ops::{Deref, DerefMut};
    use std::vec;
    use std::vec::Vec;

    mod poll_tests {
        include!("tests/poll.rs");
    }

    struct TestInterpreter<'a> {
        storage: Option<Box<MaybeUninit<Interpreter<'a>>>>,
        memory: Option<*mut [u8; DEFAULT_GUEST_MEMORY_BYTES]>,
    }

    impl<'a> TestInterpreter<'a> {
        fn new(module: &'a [u8]) -> Result<Self, WasmError> {
            let mut storage = Box::new(MaybeUninit::<Interpreter<'a>>::uninit());
            // Keep ownership raw so moving the harness cannot retag the live memory borrow.
            let memory = Box::into_raw(Box::new([0u8; DEFAULT_GUEST_MEMORY_BYTES]));
            // SAFETY: both allocations are uniquely owned, aligned, and live
            // for the harness lifetime; storage remains unpublished until
            // initialization succeeds.
            let init = unsafe {
                Interpreter::init_in_place(
                    storage.as_mut_ptr(),
                    module,
                    GuestMemory::new(&mut *memory),
                )
            };
            if let Err(error) = init {
                // SAFETY: initialization did not publish a reference and this
                // is the unique pointer returned by `Box::into_raw`.
                unsafe {
                    drop(Box::from_raw(memory));
                }
                return Err(error);
            }
            Ok(Self {
                storage: Some(storage),
                memory: Some(memory),
            })
        }
    }

    impl<'a> Deref for TestInterpreter<'a> {
        type Target = Interpreter<'a>;

        fn deref(&self) -> &Self::Target {
            // SAFETY: construction stores this allocation only after complete
            // initialization, and it remains live until `Drop`.
            unsafe {
                self.storage
                    .as_ref()
                    .expect("test interpreter storage")
                    .assume_init_ref()
            }
        }
    }

    impl<'a> DerefMut for TestInterpreter<'a> {
        fn deref_mut(&mut self) -> &mut Self::Target {
            // SAFETY: construction completed initialization and `&mut self`
            // provides exclusive access to the live storage.
            unsafe {
                self.storage
                    .as_mut()
                    .expect("test interpreter storage")
                    .assume_init_mut()
            }
        }
    }

    impl Drop for TestInterpreter<'_> {
        fn drop(&mut self) {
            drop(self.storage.take());
            if let Some(memory) = self.memory.take() {
                // SAFETY: the interpreter storage, which held the only borrow
                // of this allocation, was discarded first; this pointer came
                // from `Box::into_raw` and is reconstructed exactly once.
                unsafe {
                    drop(Box::from_raw(memory));
                }
            }
        }
    }

    struct TestVm<'a> {
        storage: Option<Box<MaybeUninit<Vm<'a>>>>,
        memory: Option<*mut [u8; DEFAULT_GUEST_MEMORY_BYTES]>,
    }

    impl<'a> TestVm<'a> {
        fn new(module: &'a [u8]) -> Result<Self, WasmError> {
            let mut storage = Box::new(MaybeUninit::<Vm<'a>>::uninit());
            // Keep ownership raw so moving the harness cannot retag the live memory borrow.
            let memory = Box::into_raw(Box::new([0u8; DEFAULT_GUEST_MEMORY_BYTES]));
            // SAFETY: both allocations are uniquely owned, aligned, and live
            // for the harness lifetime; storage remains unpublished until
            // initialization succeeds.
            let init = unsafe {
                Vm::init_in_place(storage.as_mut_ptr(), module, GuestMemory::new(&mut *memory))
            };
            if let Err(error) = init {
                // SAFETY: initialization did not publish a reference and this
                // is the unique pointer returned by `Box::into_raw`.
                unsafe {
                    drop(Box::from_raw(memory));
                }
                return Err(error);
            }
            Ok(Self {
                storage: Some(storage),
                memory: Some(memory),
            })
        }
    }

    impl<'a> Deref for TestVm<'a> {
        type Target = Vm<'a>;

        fn deref(&self) -> &Self::Target {
            // SAFETY: construction stores this allocation only after complete
            // initialization, and it remains live until `Drop`.
            unsafe {
                self.storage
                    .as_ref()
                    .expect("test VM storage")
                    .assume_init_ref()
            }
        }
    }

    impl<'a> DerefMut for TestVm<'a> {
        fn deref_mut(&mut self) -> &mut Self::Target {
            // SAFETY: construction completed initialization and `&mut self`
            // provides exclusive access to the live storage.
            unsafe {
                self.storage
                    .as_mut()
                    .expect("test VM storage")
                    .assume_init_mut()
            }
        }
    }

    impl Drop for TestVm<'_> {
        fn drop(&mut self) {
            drop(self.storage.take());
            if let Some(memory) = self.memory.take() {
                // SAFETY: the VM storage, which held the only borrow of this
                // allocation, was discarded first; this pointer came from
                // `Box::into_raw` and is reconstructed exactly once.
                unsafe {
                    drop(Box::from_raw(memory));
                }
            }
        }
    }

    #[test]
    fn vm_object_stays_within_runtime_budget() {
        assert!(size_of::<super::CodeBody<'static>>() <= 4 * size_of::<usize>());
        std::println!(
            "Vm={} CodeBody={} Frame={}",
            size_of::<Vm<'static>>(),
            size_of::<super::CodeBody<'static>>(),
            size_of::<super::Frame<'static>>()
        );
        assert!(
            size_of::<Vm<'static>>() <= VM_OBJECT_BUDGET_BYTES,
            "Vm object uses {} bytes, budget is {} bytes",
            size_of::<Vm<'static>>(),
            VM_OBJECT_BUDGET_BYTES
        );
        assert!(
            size_of::<ImportPlan>() <= 128,
            "ImportPlan uses {} bytes",
            size_of::<ImportPlan>()
        );
    }

    #[test]
    fn br_table_capacity_accepts_the_boundary_and_rejects_one_more() {
        let mut encoded = vec![CORE_WASM_BR_TABLE_CAPACITY as u8];
        encoded.resize(CORE_WASM_BR_TABLE_CAPACITY + 1, 0);
        encoded.push(7);

        let mut reader = Reader::new(&encoded);
        let table = decode_core_br_table(&mut reader).expect("maximum br_table");
        assert_eq!(table.label_count as usize, CORE_WASM_BR_TABLE_CAPACITY);
        assert_eq!(table.default, 7);
        assert!(reader.is_empty());

        let mut reader = Reader::new(&[(CORE_WASM_BR_TABLE_CAPACITY + 1) as u8]);
        assert!(matches!(
            decode_core_br_table(&mut reader),
            Err(WasmError::Unsupported(_))
        ));
    }

    #[test]
    fn leb_decoders_reject_bits_outside_the_declared_integer_width() {
        let mut reader = Reader::new(&[0xff, 0xff, 0xff, 0xff, 0x0f]);
        assert_eq!(reader.read_var_u32(), Ok(u32::MAX));
        let mut reader = Reader::new(&[0xff, 0xff, 0xff, 0xff, 0x1f]);
        assert_eq!(
            reader.read_var_u32(),
            Err(invalid!("u32 leb exceeds value width"))
        );

        let mut reader = Reader::new(&[0x80, 0x80, 0x80, 0x80, 0x78]);
        assert_eq!(reader.read_var_i32(), Ok(i32::MIN));
        let mut reader = Reader::new(&[0x80, 0x80, 0x80, 0x80, 0x10]);
        assert_eq!(
            reader.read_var_i32(),
            Err(invalid!("i32 leb exceeds value width"))
        );

        let mut minimum_i64 = [0x80; 10];
        minimum_i64[9] = 0x7f;
        let mut reader = Reader::new(&minimum_i64);
        assert_eq!(reader.read_var_i64(), Ok(i64::MIN));
        let mut overflowing_i64 = [0x80; 10];
        overflowing_i64[9] = 0x01;
        let mut reader = Reader::new(&overflowing_i64);
        assert_eq!(
            reader.read_var_i64(),
            Err(invalid!("i64 leb exceeds value width"))
        );
    }

    #[derive(Clone, Copy)]
    enum TestWasmArg {
        I32(u32),
        I64(u64),
    }

    fn test_budget() -> BudgetRun {
        BudgetRun::new(1, 1, TEST_RESUME_FUEL)
    }

    fn push_test_u32(out: &mut Vec<u8>, mut value: u32) {
        loop {
            let mut byte = (value & 0x7f) as u8;
            value >>= 7;
            if value != 0 {
                byte |= 0x80;
            }
            out.push(byte);
            if value == 0 {
                break;
            }
        }
    }

    fn push_test_i32(out: &mut Vec<u8>, value: u32) {
        let mut value = value as i32;
        loop {
            let byte = (value as u8) & 0x7f;
            value >>= 7;
            let done = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
            out.push(if done { byte } else { byte | 0x80 });
            if done {
                break;
            }
        }
    }

    fn push_test_i64(out: &mut Vec<u8>, value: u64) {
        let mut value = value as i64;
        loop {
            let byte = (value as u8) & 0x7f;
            value >>= 7;
            let done = (value == 0 && (byte & 0x40) == 0) || (value == -1 && (byte & 0x40) != 0);
            out.push(if done { byte } else { byte | 0x80 });
            if done {
                break;
            }
        }
    }

    fn push_test_name(out: &mut Vec<u8>, name: &[u8]) {
        push_test_u32(out, name.len() as u32);
        out.extend_from_slice(name);
    }

    fn push_test_section(out: &mut Vec<u8>, id: u8, section: &[u8]) {
        out.push(id);
        push_test_u32(out, section.len() as u32);
        out.extend_from_slice(section);
    }

    fn core_wasip1_unknown_import_module(import_name: &[u8]) -> Vec<u8> {
        let mut module = Vec::new();
        module.extend_from_slice(&[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]);

        let mut types = Vec::new();
        push_test_u32(&mut types, 1);
        types.push(0x60);
        push_test_u32(&mut types, 1);
        types.push(VALTYPE_I32);
        push_test_u32(&mut types, 1);
        types.push(VALTYPE_I32);
        push_test_section(&mut module, SECTION_TYPE, &types);

        let mut imports = Vec::new();
        push_test_u32(&mut imports, 1);
        push_test_name(&mut imports, WASIP1_PREVIEW1_MODULE.as_bytes());
        push_test_name(&mut imports, import_name);
        imports.push(EXTERNAL_KIND_FUNC);
        push_test_u32(&mut imports, 0);
        push_test_section(&mut module, SECTION_IMPORT, &imports);
        module
    }

    fn core_wasip1_single_import_module(
        import_name: Wasip1ImportName,
        import_params: &[u8],
        import_results: &[u8],
        args: &[TestWasmArg],
        needs_memory: bool,
    ) -> Vec<u8> {
        let mut module = Vec::new();
        module.extend_from_slice(&[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]);

        let mut types = Vec::new();
        push_test_u32(&mut types, 2);
        types.push(0x60);
        push_test_u32(&mut types, import_params.len() as u32);
        types.extend_from_slice(import_params);
        push_test_u32(&mut types, import_results.len() as u32);
        types.extend_from_slice(import_results);
        types.push(0x60);
        push_test_u32(&mut types, 0);
        push_test_u32(&mut types, 0);
        push_test_section(&mut module, SECTION_TYPE, &types);

        let mut imports = Vec::new();
        push_test_u32(&mut imports, 1);
        push_test_name(&mut imports, WASIP1_PREVIEW1_MODULE.as_bytes());
        push_test_name(&mut imports, import_name.name().as_bytes());
        imports.push(EXTERNAL_KIND_FUNC);
        push_test_u32(&mut imports, 0);
        push_test_section(&mut module, SECTION_IMPORT, &imports);

        let mut functions = Vec::new();
        push_test_u32(&mut functions, 1);
        push_test_u32(&mut functions, 1);
        push_test_section(&mut module, SECTION_FUNCTION, &functions);

        if needs_memory {
            push_test_section(&mut module, SECTION_MEMORY, &[0x01, 0x00, 0x01]);
        }

        let mut exports = Vec::new();
        push_test_u32(&mut exports, 1);
        push_test_name(&mut exports, b"_start");
        exports.push(EXTERNAL_KIND_FUNC);
        push_test_u32(&mut exports, 1);
        push_test_section(&mut module, SECTION_EXPORT, &exports);

        let mut body = Vec::new();
        push_test_u32(&mut body, 0);
        for arg in args {
            match *arg {
                TestWasmArg::I32(value) => {
                    body.push(OPCODE_I32_CONST);
                    push_test_i32(&mut body, value);
                }
                TestWasmArg::I64(value) => {
                    body.push(OPCODE_I64_CONST);
                    push_test_i64(&mut body, value);
                }
            }
        }
        body.push(OPCODE_CALL);
        push_test_u32(&mut body, 0);
        if !import_results.is_empty() {
            body.push(OPCODE_DROP);
        }
        body.push(OPCODE_END);

        let mut code = Vec::new();
        push_test_u32(&mut code, 1);
        push_test_u32(&mut code, body.len() as u32);
        code.extend_from_slice(&body);
        push_test_section(&mut module, SECTION_CODE, &code);
        module
    }

    fn core_test_module(
        body_instrs: &[u8],
        memory: bool,
        table_limits: Option<(u32, Option<u32>)>,
        data_section: Option<&[u8]>,
        element_section: Option<&[u8]>,
    ) -> Vec<u8> {
        let mut module = Vec::new();
        module.extend_from_slice(&[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]);

        let mut types = Vec::new();
        push_test_u32(&mut types, 1);
        types.push(0x60);
        push_test_u32(&mut types, 0);
        push_test_u32(&mut types, 0);
        push_test_section(&mut module, SECTION_TYPE, &types);

        let mut functions = Vec::new();
        push_test_u32(&mut functions, 1);
        push_test_u32(&mut functions, 0);
        push_test_section(&mut module, SECTION_FUNCTION, &functions);

        if let Some((min, max)) = table_limits {
            let mut table = Vec::new();
            push_test_u32(&mut table, 1);
            table.push(super::VALTYPE_FUNCREF);
            table.push(u8::from(max.is_some()));
            push_test_u32(&mut table, min);
            if let Some(max) = max {
                push_test_u32(&mut table, max);
            }
            push_test_section(&mut module, super::SECTION_TABLE, &table);
        }

        if memory {
            push_test_section(&mut module, SECTION_MEMORY, &[0x01, 0x00, 0x01]);
        }

        let mut exports = Vec::new();
        push_test_u32(&mut exports, 1);
        push_test_name(&mut exports, b"_start");
        exports.push(EXTERNAL_KIND_FUNC);
        push_test_u32(&mut exports, 0);
        push_test_section(&mut module, SECTION_EXPORT, &exports);

        if let Some(elements) = element_section {
            push_test_section(&mut module, super::SECTION_ELEMENT, elements);
        }

        if let Some(data) = data_section {
            let mut data_reader = Reader::new(data);
            let data_count = data_reader.read_var_u32().expect("test data segment count");
            let mut count = Vec::new();
            push_test_u32(&mut count, data_count);
            push_test_section(&mut module, super::SECTION_DATA_COUNT, &count);
        }

        let mut code = Vec::new();
        let mut body = Vec::new();
        push_test_u32(&mut body, 0);
        body.extend_from_slice(body_instrs);
        body.push(OPCODE_END);
        push_test_u32(&mut code, 1);
        push_test_u32(&mut code, body.len() as u32);
        code.extend_from_slice(&body);
        push_test_section(&mut module, SECTION_CODE, &code);

        if let Some(data) = data_section {
            push_test_section(&mut module, super::SECTION_DATA, data);
        }

        module
    }

    #[test]
    fn core_wasm_prefers_wasi_start_over_incompatible_rust_main_export_in_any_order() {
        let mut types = Vec::new();
        push_test_u32(&mut types, 2);
        types.push(0x60);
        push_test_u32(&mut types, 0);
        push_test_u32(&mut types, 0);
        types.push(0x60);
        push_test_u32(&mut types, 0);
        push_test_u32(&mut types, 1);
        types.push(VALTYPE_I32);

        let mut functions = Vec::new();
        push_test_u32(&mut functions, 2);
        push_test_u32(&mut functions, 1);
        push_test_u32(&mut functions, 0);

        let mut code = Vec::new();
        push_test_u32(&mut code, 2);
        let main_body = [0, OPCODE_I32_CONST, 0, OPCODE_END];
        push_test_u32(&mut code, main_body.len() as u32);
        code.extend_from_slice(&main_body);
        let start_body = [0, OPCODE_END];
        push_test_u32(&mut code, start_body.len() as u32);
        code.extend_from_slice(&start_body);

        for start_first in [false, true] {
            let mut module = Vec::new();
            module.extend_from_slice(&[0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00]);
            push_test_section(&mut module, SECTION_TYPE, &types);
            push_test_section(&mut module, SECTION_FUNCTION, &functions);

            let mut exports = Vec::new();
            push_test_u32(&mut exports, 2);
            let ordered_exports = if start_first {
                [(b"_start".as_slice(), 1), (b"__main_void".as_slice(), 0)]
            } else {
                [(b"__main_void".as_slice(), 0), (b"_start".as_slice(), 1)]
            };
            for (name, index) in ordered_exports {
                push_test_name(&mut exports, name);
                exports.push(EXTERNAL_KIND_FUNC);
                push_test_u32(&mut exports, index);
            }
            push_test_section(&mut module, SECTION_EXPORT, &exports);
            push_test_section(&mut module, SECTION_CODE, &code);

            let mut storage = MaybeUninit::<Module<'_>>::uninit();
            // SAFETY: `storage` is aligned unpublished space for one `Module`;
            // successful parsing initializes it before the reference is formed.
            unsafe {
                Module::parse_in_place(storage.as_mut_ptr(), &module)
                    .expect("valid _start must supersede the incompatible fallback");
                assert_eq!(storage.assume_init_ref().start_function_index, 1);
            }
        }
    }

    #[test]
    fn wasm_vm_rejects_non_wasip1_import_module() {
        static HIBANA_IMPORT_GUEST: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x60, 0x01, 0x7f,
            0x00, 0x60, 0x00, 0x00, 0x02, 0x25, 0x02, 0x06, b'h', b'i', b'b', b'a', b'n', b'a',
            0x07, b'l', b'o', b'g', b'_', b'u', b'3', b'2', 0x00, 0x00, 0x06, b'h', b'i', b'b',
            b'a', b'n', b'a', 0x09, b'y', b'i', b'e', b'l', b'd', b'_', b'n', b'o', b'w', 0x00,
            0x01, 0x03, 0x02, 0x01, 0x01, 0x07, 0x0a, 0x01, 0x06, b'_', b's', b't', b'a', b'r',
            b't', 0x00, 0x02, 0x0a, 0x0e, 0x01, 0x0c, 0x00, 0x41, 0xc1, 0x84, 0xa5, 0xc2, 0x04,
            0x10, 0x00, 0x10, 0x01, 0x0b,
        ];
        match TestInterpreter::new(HIBANA_IMPORT_GUEST) {
            Err(error) => {
                assert_eq!(error, unsupported!("unsupported host import module"));
            }
            Ok(_) => panic!("non-WASI import module must be rejected"),
        }
    }

    #[test]
    fn wasm_vm_rejects_unknown_wasip1_import_name_at_load_time() {
        let module = core_wasip1_unknown_import_module(b"fd_future_unknown");
        match TestInterpreter::new(&module) {
            Err(error) => {
                assert_eq!(error, unsupported!("unsupported wasi p1 import"));
            }
            Ok(_) => panic!("unknown WASI P1 import name must be rejected"),
        }
    }

    #[test]
    fn core_wasm_rejects_duplicate_sections_before_state_overwrite() {
        static DUPLICATE_TYPE_SECTIONS: &[u8] = &[
            0x00,
            0x61,
            0x73,
            0x6d,
            0x01,
            0x00,
            0x00,
            0x00,
            SECTION_TYPE,
            0x01,
            0x00,
            SECTION_TYPE,
            0x01,
            0x00,
        ];
        match TestInterpreter::new(DUPLICATE_TYPE_SECTIONS) {
            Err(error) => {
                assert_eq!(
                    error,
                    invalid!("core wasm section order invalid or duplicated")
                );
            }
            Ok(_) => panic!("duplicate sections must be rejected"),
        }
    }

    #[test]
    fn core_wasm_rejects_start_with_parameters_at_load_time() {
        static PARAMETERIZED_START: &[u8] = &[
            0x00,
            0x61,
            0x73,
            0x6d,
            0x01,
            0x00,
            0x00,
            0x00, // header
            SECTION_TYPE,
            0x05,
            0x01,
            0x60,
            0x01,
            VALTYPE_I32,
            0x00, // (i32) -> ()
            SECTION_FUNCTION,
            0x02,
            0x01,
            0x00, // one local function
            SECTION_EXPORT,
            0x0a,
            0x01,
            0x06,
            b'_',
            b's',
            b't',
            b'a',
            b'r',
            b't',
            0x00,
            0x00, // _start = func 0
            SECTION_CODE,
            0x04,
            0x01,
            0x02,
            0x00,
            OPCODE_END,
        ];
        match TestInterpreter::new(PARAMETERIZED_START) {
            Err(error) => {
                assert_eq!(error, invalid!("start entry must have type () -> ()"));
            }
            Ok(_) => panic!("parameterized start must be rejected"),
        }
    }

    #[test]
    fn core_wasm_start_export_must_name_a_local_function() {
        let mut module = Module::empty();
        module.import_count = 1;
        assert_eq!(
            module.require_start_export(EXTERNAL_KIND_FUNC, 0),
            Err(invalid!("start entry must be a local function"))
        );
    }

    #[test]
    fn poll_oneoff_writes_ready_event_at_linear_memory_zero() {
        let module = core_wasip1_single_import_module(
            Wasip1ImportName::PollOneoff,
            &[VALTYPE_I32, VALTYPE_I32, VALTYPE_I32, VALTYPE_I32],
            &[VALTYPE_I32],
            &[
                TestWasmArg::I32(64),
                TestWasmArg::I32(0),
                TestWasmArg::I32(1),
                TestWasmArg::I32(128),
            ],
            true,
        );
        let mut guest = TestVm::new(&module).expect("poll_oneoff at address zero");
        let VmEvent::PollOneoff(poll) = guest.resume(test_budget()).expect("poll pending") else {
            panic!("expected poll_oneoff");
        };

        let userdata = 0x0102_0304_0506_0708u64.to_le_bytes();
        guest
            .write_memory(64, &userdata)
            .expect("subscription userdata");
        guest
            .write_memory(72, &[WASIP1_EVENTTYPE_CLOCK])
            .expect("subscription event type");
        guest
            .write_memory(88, &1u64.to_le_bytes())
            .expect("subscription timeout");
        guest
            .write_memory(0, &[0xa5; WASIP1_EVENT_SIZE])
            .expect("event sentinel");
        assert_eq!(
            guest
                .poll_oneoff_request(poll)
                .expect("supported clock subscription")
                .subscriptions()[0][24..32],
            1u64.to_le_bytes()
        );
        guest
            .write_memory(88, &0u64.to_le_bytes())
            .expect("immediate subscription timeout");
        assert_eq!(
            guest
                .poll_oneoff_request(poll)
                .expect("zero timeout is an immediate poll")
                .subscriptions()[0][24..32],
            0u64.to_le_bytes()
        );

        let mut event = [0u8; WASIP1_EVENT_SIZE];
        event[..8].copy_from_slice(&userdata);
        guest
            .finish_poll_oneoff(poll, &[event], 0)
            .expect("complete ready poll");

        let mut actual = [0u8; WASIP1_EVENT_SIZE];
        guest.read_memory(0, &mut actual).expect("event at zero");
        assert_eq!(actual, event);
        assert_eq!(guest.core.read_memory_u32(128).expect("event count"), 1);
    }

    #[test]
    fn core_wasm_memory_grow_is_generic_engine_event_not_lease_policy() {
        static CORE_MEMORY_GROW_GUEST: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
            0x03, 0x02, 0x01, 0x00, 0x05, 0x04, 0x01, 0x01, 0x00, 0x01, 0x07, 0x0a, 0x01, 0x06,
            b'_', b's', b't', b'a', b'r', b't', 0x00, 0x00, 0x0a, 0x09, 0x01, 0x07, 0x00, 0x41,
            0x01, 0x40, 0x00, 0x1a, 0x0b,
        ];
        let mut core = TestInterpreter::new(CORE_MEMORY_GROW_GUEST).expect("instantiate core wasm");
        assert_eq!(core.memory_pages(), 0);

        let ExecutionEvent::MemoryGrow(event) = core.resume().expect("resume to memory.grow event")
        else {
            panic!("expected memory.grow core event");
        };
        assert_eq!(event.previous_pages, 0);
        assert_eq!(event.requested_pages, 1);
        assert_eq!(event.max_pages, 1);
        assert_eq!(core.memory_pages(), 0);
        assert_eq!(core.finish_memory_grow_event(event, true), Ok(()));
        assert_eq!(core.memory_pages(), 1);
        assert_eq!(core.resume().expect("resume to done"), ExecutionEvent::Done);
    }

    #[test]
    fn core_wasm_memory_grow_reject_keeps_pages_unchanged() {
        static CORE_MEMORY_GROW_GUEST: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
            0x03, 0x02, 0x01, 0x00, 0x05, 0x04, 0x01, 0x01, 0x00, 0x01, 0x07, 0x0a, 0x01, 0x06,
            b'_', b's', b't', b'a', b'r', b't', 0x00, 0x00, 0x0a, 0x09, 0x01, 0x07, 0x00, 0x41,
            0x01, 0x40, 0x00, 0x1a, 0x0b,
        ];
        let mut core = TestInterpreter::new(CORE_MEMORY_GROW_GUEST).expect("instantiate core wasm");

        let ExecutionEvent::MemoryGrow(event) = core.resume().expect("resume to memory.grow event")
        else {
            panic!("expected memory.grow core event");
        };
        assert_eq!(event.previous_pages, 0);
        assert_eq!(event.requested_pages, 1);
        assert_eq!(core.memory_pages(), 0);
        assert_eq!(core.finish_memory_grow_event(event, false), Ok(()));
        assert_eq!(core.memory_pages(), 0);
        assert_eq!(core.resume().expect("resume to done"), ExecutionEvent::Done);
    }

    #[test]
    fn core_wasm_memory_grow_invalid_grant_keeps_pending_request() {
        static CORE_MEMORY_GROW_MAX_ZERO_GUEST: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
            0x03, 0x02, 0x01, 0x00, 0x05, 0x04, 0x01, 0x01, 0x00, 0x00, 0x07, 0x0a, 0x01, 0x06,
            b'_', b's', b't', b'a', b'r', b't', 0x00, 0x00, 0x0a, 0x09, 0x01, 0x07, 0x00, 0x41,
            0x01, 0x40, 0x00, 0x1a, 0x0b,
        ];
        let mut core =
            TestInterpreter::new(CORE_MEMORY_GROW_MAX_ZERO_GUEST).expect("instantiate core wasm");

        let ExecutionEvent::MemoryGrow(event) = core.resume().expect("resume to memory.grow event")
        else {
            panic!("expected memory.grow core event");
        };
        assert_eq!(event.max_pages, 0);
        assert_eq!(
            core.finish_memory_grow_event(event, true),
            Err(WasmError::PendingMismatch)
        );
        assert_eq!(
            core.resume(),
            Err(WasmError::PendingCall),
            "invalid grant must not drop the pending memory grow request"
        );
        assert_eq!(core.finish_memory_grow_event(event, false), Ok(()));
        assert_eq!(core.memory_pages(), 0);
        assert_eq!(core.resume().expect("resume to done"), ExecutionEvent::Done);
    }

    #[test]
    fn borrowed_local_declarations_initialize_each_wasm_value_kind() {
        let mut module = b"\0asm\x01\0\0\0".to_vec();
        push_test_section(&mut module, SECTION_TYPE, &[1, 0x60, 0, 0]);
        push_test_section(&mut module, SECTION_FUNCTION, &[1, 0]);
        push_test_section(&mut module, SECTION_MEMORY, &[1, 0, 1]);
        let mut exports = vec![1];
        push_test_name(&mut exports, b"_start");
        exports.extend_from_slice(&[0, 0]);
        push_test_section(&mut module, SECTION_EXPORT, &exports);
        let mut body = vec![
            5,
            1,
            VALTYPE_I32,
            1,
            VALTYPE_I64,
            1,
            super::VALTYPE_F32,
            1,
            super::VALTYPE_F64,
            1,
            super::VALTYPE_FUNCREF,
        ];
        for local in 0..5 {
            body.extend_from_slice(&[OPCODE_I32_CONST, local * 4, super::OPCODE_LOCAL_GET, local]);
            match local {
                0 => body.push(super::OPCODE_I32_EQZ),
                1 => body.push(super::OPCODE_I64_EQZ),
                2 => body.extend_from_slice(&[
                    super::OPCODE_F32_CONST,
                    0,
                    0,
                    0,
                    0,
                    super::OPCODE_F32_EQ,
                ]),
                3 => body.extend_from_slice(&[
                    super::OPCODE_F64_CONST,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    0,
                    super::OPCODE_F64_EQ,
                ]),
                4 => body.push(super::OPCODE_REF_IS_NULL),
                _ => unreachable!(),
            }
            body.extend_from_slice(&[super::OPCODE_I32_STORE, 2, 0]);
        }
        body.push(OPCODE_END);
        let mut code = vec![1];
        push_test_u32(&mut code, body.len() as u32);
        code.extend_from_slice(&body);
        push_test_section(&mut module, SECTION_CODE, &code);
        let mut core = TestInterpreter::new(&module).expect("instantiate mixed locals");
        assert_eq!(
            core.resume().expect("execute mixed locals"),
            ExecutionEvent::Done
        );
        for local in 0..5 {
            assert_eq!(core.read_memory_u32(local * 4), Ok(1));
        }
    }

    #[test]
    fn packed_locals_preserve_all_value_bits_and_kinds() {
        let values = [
            super::Value::I32(u32::MAX),
            super::Value::I64(u64::MAX),
            super::Value::F32(0x7fc0_1234),
            super::Value::F64(0x7ff8_0000_0000_1234),
            super::Value::FuncRef(u32::MAX),
        ];
        let mut locals = super::LocalValues::empty();
        for (index, value) in values.iter().copied().enumerate() {
            locals.initialize(index, value).unwrap();
            assert_eq!(locals.get(index), Some(value));
        }
        assert_eq!(locals.get(super::CORE_WASM_LOCAL_CAPACITY), None);
        let before = locals;
        assert_eq!(
            locals.initialize(super::CORE_WASM_LOCAL_CAPACITY, super::Value::I32(1)),
            Err(super::WasmError::StackOverflow)
        );
        assert_eq!(locals, before);
    }

    #[test]
    fn local_set_rejects_another_kind_without_changing_the_declared_kind() {
        let mut frame = super::Frame::empty();
        frame.local_count = 1;
        frame.locals.initialize(0, super::Value::I64(0)).unwrap();
        // Build a live VM through a real module before replacing its active
        // frame with this one-local fixture. Neither local write may change
        // the kind accepted by the next write.
        let module = core_test_module(&[], false, None, None, None);
        let mut core = TestInterpreter::new(&module).expect("instantiate local write test");
        core.frames[0] = frame;
        assert_eq!(core.set_core_local(0, super::Value::I64(17)), Ok(()));
        assert_eq!(core.frames[0].locals.get(0), Some(super::Value::I64(17)));
        assert_eq!(
            core.set_core_local(0, super::Value::I32(9)),
            Err(WasmError::Invalid(diagnostic_message_code(
                "core local type mismatch"
            )))
        );
        assert_eq!(core.frames[0].locals.get(0), Some(super::Value::I64(17)));
        assert_eq!(core.set_core_local(0, super::Value::I64(23)), Ok(()));
    }

    #[test]
    fn core_wasm_engine_runs_local_function_calls_without_wasi_imports() {
        static CORE_LOCAL_CALL_GUEST: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x60, 0x00, 0x01,
            0x7f, 0x60, 0x00, 0x00, 0x03, 0x03, 0x02, 0x00, 0x01, 0x07, 0x0a, 0x01, 0x06, b'_',
            b's', b't', b'a', b'r', b't', 0x00, 0x01, 0x0a, 0x0c, 0x02, 0x04, 0x00, 0x41, 0x2a,
            0x0b, 0x05, 0x00, 0x10, 0x00, 0x1a, 0x0b,
        ];
        let mut core =
            TestInterpreter::new(CORE_LOCAL_CALL_GUEST).expect("instantiate local-call core wasm");

        assert_eq!(
            core.resume().expect("local call reaches done"),
            ExecutionEvent::Done
        );
    }

    #[test]
    fn large_function_body_keeps_if_block_and_loop_targets_exact() {
        for condition in [0, 1] {
            let mut body = vec![OPCODE_I32_CONST, condition, super::OPCODE_IF, 0x40];
            body.extend_from_slice(&[super::OPCODE_BLOCK, 0x40, super::OPCODE_BR, 0]);
            body.resize(body.len() + 80_000, super::OPCODE_NOP);
            body.push(OPCODE_END);
            body.extend_from_slice(&[
                OPCODE_I32_CONST,
                0,
                OPCODE_I32_CONST,
                7,
                super::OPCODE_I32_STORE,
                2,
                0,
                super::OPCODE_ELSE,
                OPCODE_I32_CONST,
                0,
                OPCODE_I32_CONST,
                9,
                super::OPCODE_I32_STORE,
                2,
                0,
                OPCODE_END,
                OPCODE_I32_CONST,
                4,
                OPCODE_I32_CONST,
                2,
                super::OPCODE_I32_STORE,
                2,
                0,
                super::OPCODE_LOOP,
                0x40,
                OPCODE_I32_CONST,
                4,
                OPCODE_I32_CONST,
                4,
                super::OPCODE_I32_LOAD,
                2,
                0,
                OPCODE_I32_CONST,
                1,
                super::OPCODE_I32_SUB,
                super::OPCODE_I32_STORE,
                2,
                0,
                OPCODE_I32_CONST,
                4,
                super::OPCODE_I32_LOAD,
                2,
                0,
                super::OPCODE_BR_IF,
                0,
                OPCODE_END,
            ]);
            let module = core_test_module(&body, true, None, None, None);
            let mut core = TestInterpreter::new(&module).expect("instantiate large body");
            assert_eq!(core.run(256), Ok(ExecutionEvent::Done));
            assert_eq!(
                core.read_memory_u32(0),
                Ok(if condition == 0 { 9 } else { 7 })
            );
            assert_eq!(core.read_memory_u32(4), Ok(0));
        }
    }

    #[test]
    fn core_wasm_engine_executes_if_else_and_block_results() {
        let mut body = Vec::new();
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 1);
        body.push(super::OPCODE_IF);
        body.push(VALTYPE_I32);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 42);
        body.push(super::OPCODE_ELSE);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 7);
        body.push(OPCODE_END);
        body.push(super::OPCODE_I32_STORE);
        push_test_u32(&mut body, 2);
        push_test_u32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 4);
        body.push(super::OPCODE_BLOCK);
        body.push(VALTYPE_I32);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 9);
        body.push(OPCODE_END);
        body.push(super::OPCODE_I32_STORE);
        push_test_u32(&mut body, 2);
        push_test_u32(&mut body, 0);

        let module = core_test_module(&body, true, None, None, None);
        let mut core = TestInterpreter::new(&module).expect("instantiate if/block core wasm");
        assert_eq!(
            core.resume().expect("if/block reaches done"),
            ExecutionEvent::Done
        );
        assert_eq!(core.read_memory_u32(0).expect("if result"), 42);
        assert_eq!(core.read_memory_u32(4).expect("block result"), 9);
    }

    #[test]
    fn core_wasm_engine_executes_sign_extension_ops() {
        let mut body = Vec::new();
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0x80);
        body.push(super::OPCODE_I32_EXTEND8_S);
        body.push(super::OPCODE_I32_STORE);
        push_test_u32(&mut body, 2);
        push_test_u32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 8);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0x8000);
        body.push(super::OPCODE_I64_EXTEND_I32_U);
        body.push(super::OPCODE_I64_EXTEND16_S);
        body.push(super::OPCODE_I64_STORE);
        push_test_u32(&mut body, 3);
        push_test_u32(&mut body, 0);

        let module = core_test_module(&body, true, None, None, None);
        let mut core = TestInterpreter::new(&module).expect("instantiate sign-extension wasm");
        assert_eq!(
            core.resume().expect("sign-extension reaches done"),
            ExecutionEvent::Done
        );
        assert_eq!(core.read_memory_u32(0).expect("i32.extend8_s"), 0xffff_ff80);
        let mut out = [0u8; 8];
        core.read_memory(8, &mut out).expect("i64.extend16_s");
        assert_eq!(u64::from_le_bytes(out), 0xffff_ffff_ffff_8000);
    }

    #[test]
    fn core_wasm_engine_executes_passive_data_memory_init() {
        let mut data = Vec::new();
        push_test_u32(&mut data, 1);
        push_test_u32(&mut data, 1);
        push_test_u32(&mut data, 6);
        data.extend_from_slice(b"hibana");

        let mut body = Vec::new();
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 16);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 1);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 3);
        body.push(super::OPCODE_MISC);
        push_test_u32(&mut body, 8);
        push_test_u32(&mut body, 0);
        body.push(0x00);
        body.push(super::OPCODE_MISC);
        push_test_u32(&mut body, 9);
        push_test_u32(&mut body, 0);

        let module = core_test_module(&body, true, None, Some(&data), None);
        let mut core = TestInterpreter::new(&module).expect("instantiate passive data wasm");
        assert_eq!(
            core.resume().expect("passive data reaches done"),
            ExecutionEvent::Done
        );
        let mut out = [0u8; 3];
        core.read_memory(16, &mut out).expect("memory.init bytes");
        assert_eq!(&out, b"iba");
    }

    #[test]
    fn active_data_segment_is_consumed_by_initialization() {
        let mut data = Vec::new();
        push_test_u32(&mut data, 1);
        push_test_u32(&mut data, 0);
        data.push(OPCODE_I32_CONST);
        push_test_i32(&mut data, 0);
        data.push(OPCODE_END);
        push_test_u32(&mut data, 1);
        data.push(b'x');

        let mut body = Vec::new();
        for value in [1, 0, 1] {
            body.push(OPCODE_I32_CONST);
            push_test_i32(&mut body, value);
        }
        body.push(super::OPCODE_MISC);
        push_test_u32(&mut body, 8);
        push_test_u32(&mut body, 0);
        push_test_u32(&mut body, 0);

        let module = core_test_module(&body, true, None, Some(&data), None);
        let mut core = TestInterpreter::new(&module).expect("instantiate active data wasm");
        let mut initial = [0u8; 1];
        core.read_memory(0, &mut initial)
            .expect("read initialized active data");
        assert_eq!(initial, [b'x']);
        assert!(core.data_dropped[0]);
        assert_eq!(core.resume(), Err(WasmError::Truncated));
    }

    #[test]
    fn failed_active_data_preflight_preserves_guest_memory() {
        let mut data = Vec::new();
        push_test_u32(&mut data, 2);
        for (offset, byte) in [(0, b'x'), (super::CORE_WASM_PAGE_SIZE as u32, b'y')] {
            push_test_u32(&mut data, 0);
            data.push(OPCODE_I32_CONST);
            push_test_i32(&mut data, offset);
            data.push(OPCODE_END);
            push_test_u32(&mut data, 1);
            data.push(byte);
        }
        let module = core_test_module(&[], true, None, Some(&data), None);
        let mut storage = Box::new(MaybeUninit::<Interpreter<'_>>::uninit());
        let memory = Box::into_raw(Box::new([0xa5; DEFAULT_GUEST_MEMORY_BYTES]));
        // SAFETY: both allocations are exclusive and correctly aligned.
        // Failure leaves the interpreter unpublished; storage is discarded
        // before the backing allocation is inspected or reclaimed.
        let result = unsafe {
            Interpreter::init_in_place(
                storage.as_mut_ptr(),
                &module,
                GuestMemory::new(&mut *memory),
            )
        };
        assert_eq!(result, Err(WasmError::Truncated));
        drop(storage);
        // SAFETY: failed initialization published no reference, the storage
        // that could contain a borrow was discarded, and this is the unique
        // pointer returned by `Box::into_raw`.
        let memory = unsafe { Box::from_raw(memory) };
        assert!(memory.iter().all(|byte| *byte == 0xa5));
    }

    #[test]
    fn active_element_segment_is_consumed_without_growing_the_table() {
        let mut elements = Vec::new();
        push_test_u32(&mut elements, 1);
        push_test_u32(&mut elements, 0);
        elements.push(OPCODE_I32_CONST);
        push_test_i32(&mut elements, 0);
        elements.push(OPCODE_END);
        push_test_u32(&mut elements, 1);
        push_test_u32(&mut elements, 0);

        let module = core_test_module(&[], false, Some((1, None)), None, Some(&elements));
        let core = TestInterpreter::new(&module).expect("instantiate active element wasm");
        assert_eq!(core.table_size, 1);
        assert_eq!(core.table_functions[0], 0);
        assert!(core.element_dropped[0]);
    }

    #[test]
    fn passive_element_borrows_validated_indices_and_preserves_failed_init() {
        // Three references to function zero; the middle index uses a valid
        // two-byte encoding, so source offsets count indices rather than bytes.
        let elements = [1, 1, 0, 3, 0, 0x80, 0, 0];
        let module = core_test_module(&[], false, Some((3, None)), None, Some(&elements));
        let mut core = TestInterpreter::new(&module).expect("borrowed passive element");
        assert!(
            size_of::<super::ElementSegment<'_>>() <= 3 * size_of::<usize>(),
            "a source segment must not reserve another mutable table"
        );
        assert_eq!(
            core.module.element_segments[0].unwrap().functions,
            [0, 0x80, 0, 0]
        );
        core.core_table_init(0, 1, 1, 1).expect("middle index");
        assert_eq!(&core.table_functions[..3], &[u32::MAX, 0, u32::MAX]);
        let before = core.table_functions;
        assert!(core.core_table_init(0, 0, 2, 2).is_err());
        assert_eq!(core.table_functions, before);
        assert!(core.core_table_init(0, 3, 0, 1).is_err());
        assert_eq!(core.table_functions, before);
        core.element_dropped[0] = true;
        assert!(core.core_table_init(0, 0, 0, 1).is_err());
        assert_eq!(core.table_functions, before);
        core.core_table_init(0, 0, 0, 0)
            .expect("empty dropped segment");
    }

    #[test]
    fn active_element_segment_cannot_expand_the_initial_table() {
        let mut elements = Vec::new();
        push_test_u32(&mut elements, 1);
        push_test_u32(&mut elements, 0);
        elements.push(OPCODE_I32_CONST);
        push_test_i32(&mut elements, 0);
        elements.push(OPCODE_END);
        push_test_u32(&mut elements, 1);
        push_test_u32(&mut elements, 0);

        let module = core_test_module(&[], false, Some((0, None)), None, Some(&elements));
        match TestInterpreter::new(&module) {
            Err(error) => {
                assert_eq!(
                    error,
                    invalid!("active element segment exceeds initial table")
                );
            }
            Ok(_) => panic!("active element segment must fit the initial table"),
        }
    }

    #[test]
    fn table_grow_respects_the_module_declared_maximum() {
        let module = core_test_module(&[], false, Some((0, Some(0))), None, None);
        let mut core = TestInterpreter::new(&module).expect("instantiate bounded table wasm");
        core.push_core_value(super::Value::FuncRef(u32::MAX))
            .expect("table.grow initializer");
        core.push_core_value(super::Value::I32(1))
            .expect("table.grow delta");
        core.exec_misc(super::MiscInstr::TableGrow { table_index: 0 })
            .expect("table.grow reports allocation failure");
        assert_eq!(core.pop_core_i32().expect("table.grow result"), u32::MAX);
        assert_eq!(core.table_size, 0);
    }

    #[test]
    fn absent_memory_and_table_reject_even_zero_length_operations() {
        let module = core_test_module(&[], false, None, None, None);
        let mut core = TestInterpreter::new(&module).expect("instantiate resource-free wasm");
        assert_eq!(
            core.core_memory_fill(0, 0, 0),
            Err(invalid!("core memory instruction requires memory"))
        );
        assert_eq!(
            core.exec_misc(super::MiscInstr::TableSize { table_index: 0 }),
            Err(invalid!("core table instruction requires table"))
        );
        assert_eq!(
            core.require_data_count(),
            Err(invalid!("bulk data instruction requires data count"))
        );
    }

    #[test]
    fn untyped_select_rejects_mixed_operand_types() {
        let module = core_test_module(&[], false, None, None, None);
        let mut core = TestInterpreter::new(&module).expect("instantiate select test wasm");
        core.push_core_value(super::Value::I32(1))
            .expect("select consequent");
        core.push_core_value(super::Value::I64(2))
            .expect("select alternate");
        core.push_core_value(super::Value::I32(1))
            .expect("select condition");
        assert_eq!(
            core.exec_simple(super::OPCODE_SELECT),
            Err(invalid!("core select operand type mismatch"))
        );
    }

    #[test]
    fn zero_length_bulk_memory_ops_accept_one_past_end_and_dropped_data() {
        let mut data = Vec::new();
        push_test_u32(&mut data, 1);
        push_test_u32(&mut data, 1);
        push_test_u32(&mut data, 1);
        data.push(b'x');

        let mut body = Vec::new();
        for value in [super::CORE_WASM_PAGE_SIZE as u32; 2] {
            body.push(OPCODE_I32_CONST);
            push_test_i32(&mut body, value);
        }
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(super::OPCODE_MISC);
        push_test_u32(&mut body, 10);
        push_test_u32(&mut body, 0);
        push_test_u32(&mut body, 0);

        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, super::CORE_WASM_PAGE_SIZE as u32);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0xff);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(super::OPCODE_MISC);
        push_test_u32(&mut body, 11);
        push_test_u32(&mut body, 0);

        body.push(super::OPCODE_MISC);
        push_test_u32(&mut body, 9);
        push_test_u32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, super::CORE_WASM_PAGE_SIZE as u32);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(super::OPCODE_MISC);
        push_test_u32(&mut body, 8);
        push_test_u32(&mut body, 0);
        push_test_u32(&mut body, 0);

        let module = core_test_module(&body, true, None, Some(&data), None);
        let mut core = TestInterpreter::new(&module).expect("instantiate zero-length bulk ops");
        assert_eq!(
            core.resume().expect("zero-length bulk ops reach done"),
            ExecutionEvent::Done
        );
    }

    #[test]
    fn core_wasm_engine_executes_float_basics() {
        let mut body = Vec::new();
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(super::OPCODE_F32_CONST);
        body.extend_from_slice(&1.5f32.to_bits().to_le_bytes());
        body.push(super::OPCODE_F32_CONST);
        body.extend_from_slice(&2.25f32.to_bits().to_le_bytes());
        body.push(super::OPCODE_F32_ADD);
        body.push(super::OPCODE_I32_REINTERPRET_F32);
        body.push(super::OPCODE_I32_STORE);
        push_test_u32(&mut body, 2);
        push_test_u32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 8);
        body.push(super::OPCODE_F64_CONST);
        body.extend_from_slice(&4.0f64.to_bits().to_le_bytes());
        body.push(super::OPCODE_F64_CONST);
        body.extend_from_slice(&0.5f64.to_bits().to_le_bytes());
        body.push(super::OPCODE_F64_MUL);
        body.push(super::OPCODE_I64_REINTERPRET_F64);
        body.push(super::OPCODE_I64_STORE);
        push_test_u32(&mut body, 3);
        push_test_u32(&mut body, 0);

        let module = core_test_module(&body, true, None, None, None);
        let mut core = TestInterpreter::new(&module).expect("instantiate float wasm");
        assert_eq!(
            core.resume().expect("float reaches done"),
            ExecutionEvent::Done
        );
        assert_eq!(
            f32::from_bits(core.read_memory_u32(0).expect("f32 add")),
            3.75
        );
        let mut out = [0u8; 8];
        core.read_memory(8, &mut out).expect("f64 sqrt");
        assert_eq!(f64::from_bits(u64::from_le_bytes(out)), 2.0);
    }

    #[test]
    fn float_rounding_and_integer_conversion_boundaries_are_exact() {
        assert_eq!(super::wasm_f32_trunc(-0.5).to_bits(), (-0.0_f32).to_bits());
        assert_eq!(super::wasm_f32_ceil(-0.5).to_bits(), (-0.0_f32).to_bits());
        assert_eq!(
            super::wasm_f32_nearest(-0.5).to_bits(),
            (-0.0_f32).to_bits()
        );
        assert_eq!(super::wasm_f64_trunc(-0.5).to_bits(), (-0.0_f64).to_bits());
        assert_eq!(
            super::trunc_f32_to_i32_s(i32::MIN as f32),
            Ok(i32::MIN as u32)
        );
        assert_eq!(
            super::trunc_f32_to_i64_s(i64::MIN as f32),
            Ok(i64::MIN as u64)
        );
        assert_eq!(
            super::trunc_f64_to_i64_s(i64::MIN as f64),
            Ok(i64::MIN as u64)
        );
        assert_eq!(
            super::trunc_f32_to_i32_s(2_147_483_648.0),
            Err(WasmError::Trap)
        );
        assert_eq!(
            super::trunc_f64_to_i64_s(9_223_372_036_854_775_808.0),
            Err(WasmError::Trap)
        );
        assert_eq!(super::trunc_f32_to_i32_u(0.0), Ok(0));
        assert_eq!(super::trunc_f64_to_i32_u(0.0), Ok(0));
        assert_eq!(super::trunc_f32_to_i64_u(0.0), Ok(0));
        assert_eq!(super::trunc_f64_to_i64_u(0.0), Ok(0));
        assert_eq!(super::trunc_f32_to_i32_u(-1.0), Err(WasmError::Trap));
        assert_eq!(super::trunc_f64_to_i32_u(-1.0), Err(WasmError::Trap));
        assert_eq!(super::trunc_f32_to_i64_u(-1.0), Err(WasmError::Trap));
        assert_eq!(super::trunc_f64_to_i64_u(-1.0), Err(WasmError::Trap));
        assert_eq!(
            super::trunc_f32_to_i32_u(4_294_967_296.0),
            Err(WasmError::Trap)
        );
        assert_eq!(
            super::trunc_f64_to_i32_u(4_294_967_296.0),
            Err(WasmError::Trap)
        );
        assert_eq!(
            super::trunc_f32_to_i64_u(18_446_744_073_709_551_616.0),
            Err(WasmError::Trap)
        );
        assert_eq!(
            super::trunc_f64_to_i64_u(18_446_744_073_709_551_616.0),
            Err(WasmError::Trap)
        );
        assert_eq!(super::trunc_f32_to_i32_s(f32::NAN), Err(WasmError::Trap));
        assert_eq!(
            super::trunc_f64_to_i32_u(f64::INFINITY),
            Err(WasmError::Trap)
        );
        assert_eq!(
            super::trunc_f32_to_i64_s(f32::NEG_INFINITY),
            Err(WasmError::Trap)
        );
        assert_eq!(super::trunc_f64_to_i64_u(f64::NAN), Err(WasmError::Trap));
    }

    #[test]
    fn unsupported_sqrt_fault_is_sticky() {
        let mut body = Vec::new();
        body.push(super::OPCODE_F32_CONST);
        body.extend_from_slice(&4.0f32.to_bits().to_le_bytes());
        body.push(super::OPCODE_F32_SQRT);
        body.push(OPCODE_DROP);

        let module = core_test_module(&body, false, None, None, None);
        let mut guest = TestVm::new(&module).expect("instantiate sqrt module");
        let error = Err(WasmError::UnsupportedOpcode(super::OPCODE_F32_SQRT));
        assert_eq!(guest.resume(test_budget()), error);
        assert_eq!(
            guest.resume(test_budget()),
            error,
            "execution faults must not be bypassed by resuming past the opcode"
        );
    }

    #[test]
    fn core_wasm_engine_executes_table_ref_basics() {
        let mut body = Vec::new();
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(super::OPCODE_REF_FUNC);
        push_test_u32(&mut body, 0);
        body.push(super::OPCODE_TABLE_SET);
        push_test_u32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(super::OPCODE_TABLE_GET);
        push_test_u32(&mut body, 0);
        body.push(super::OPCODE_REF_IS_NULL);
        body.push(super::OPCODE_I32_STORE);
        push_test_u32(&mut body, 2);
        push_test_u32(&mut body, 0);
        body.push(super::OPCODE_REF_NULL);
        body.push(super::VALTYPE_FUNCREF);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 1);
        body.push(super::OPCODE_MISC);
        push_test_u32(&mut body, 15);
        push_test_u32(&mut body, 0);
        body.push(OPCODE_DROP);

        let module = core_test_module(&body, true, Some((1, None)), None, None);
        let mut core = TestInterpreter::new(&module).expect("instantiate table/ref wasm");
        assert_eq!(
            core.resume().expect("table/ref reaches done"),
            ExecutionEvent::Done
        );
        assert_eq!(core.read_memory_u32(0).expect("ref.is_null"), 0);
    }

    #[test]
    fn table_capacity_executes_the_last_slot_and_rejects_larger_limits() {
        let capacity = super::CORE_WASM_TABLE_CAPACITY as u32;
        let mut body = vec![OPCODE_I32_CONST];
        push_test_i32(&mut body, capacity - 1);
        body.push(super::OPCODE_REF_FUNC);
        push_test_u32(&mut body, 0);
        body.push(super::OPCODE_TABLE_SET);
        push_test_u32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, 0);
        body.push(OPCODE_I32_CONST);
        push_test_i32(&mut body, capacity - 1);
        body.push(super::OPCODE_TABLE_GET);
        push_test_u32(&mut body, 0);
        body.push(super::OPCODE_REF_IS_NULL);
        body.push(super::OPCODE_I32_STORE);
        push_test_u32(&mut body, 2);
        push_test_u32(&mut body, 0);
        let module = core_test_module(&body, true, Some((capacity, Some(capacity))), None, None);
        let mut core = TestInterpreter::new(&module).expect("full-capacity table");
        assert_eq!(
            core.resume().expect("last table slot"),
            ExecutionEvent::Done
        );
        assert_eq!(core.read_memory_u32(0).unwrap(), 0);

        for (limits, expected) in [
            ((capacity + 1, None), unsupported!("core table too large")),
            (
                (0, Some(capacity + 1)),
                unsupported!("core table limit too large"),
            ),
        ] {
            let module = core_test_module(&[], false, Some(limits), None, None);
            match TestInterpreter::new(&module) {
                Err(error) => assert_eq!(error, expected),
                Ok(_) => panic!("table above the physical capacity was accepted"),
            }
        }
    }

    #[test]
    fn core_wasip1_trampoline_maps_fd_write() {
        let module = core_wasip1_single_import_module(
            Wasip1ImportName::FdWrite,
            &[VALTYPE_I32; 4],
            &[VALTYPE_I32],
            &[
                TestWasmArg::I32(3),
                TestWasmArg::I32(0),
                TestWasmArg::I32(1),
                TestWasmArg::I32(196),
            ],
            true,
        );
        let mut guest = TestVm::new(&module).unwrap();
        guest.write_memory(0, &160u32.to_le_bytes()).unwrap();
        guest.write_memory(4, &1u32.to_le_bytes()).unwrap();
        guest.write_memory(160, b"1").unwrap();
        assert_eq!(guest.import_plan_diagnostics().import_count(), 1);
        let VmEvent::FdWrite(write) = guest
            .resume(test_budget())
            .expect("fd_write trampoline trap")
        else {
            panic!("expected fd_write trap");
        };
        assert_eq!(write.fd(), 3);
        assert_eq!(
            guest
                .fd_write_payload(write)
                .expect("payload comes from core memory")
                .as_bytes(),
            b"1"
        );
        let before = guest
            .core
            .read_memory_u32(write.nwritten)
            .expect("initial written count");
        assert!(matches!(
            guest.finish_fd_write(write, 2, 0),
            Err(WasmError::Unsupported(_))
        ));
        assert_eq!(
            guest
                .core
                .read_memory_u32(write.nwritten)
                .expect("unchanged written count"),
            before,
            "oversized completion must not publish a written count"
        );
        guest
            .finish_fd_write(write, 1, 0)
            .expect("complete fd_write errno");
        assert_eq!(
            guest
                .core
                .read_memory_u32(write.nwritten)
                .expect("written count"),
            1
        );
        assert_eq!(
            guest.resume(test_budget()).expect("done after fd_write"),
            VmEvent::Exit(0)
        );
    }

    #[test]
    fn typed_completion_rejects_mismatched_pending_import() {
        let fd_write = core_wasip1_single_import_module(
            Wasip1ImportName::FdWrite,
            &[VALTYPE_I32, VALTYPE_I32, VALTYPE_I32, VALTYPE_I32],
            &[VALTYPE_I32],
            &[
                TestWasmArg::I32(1),
                TestWasmArg::I32(0),
                TestWasmArg::I32(0),
                TestWasmArg::I32(0),
            ],
            true,
        );
        let mut write_guest = TestVm::new(&fd_write).expect("fd_write guest");
        let VmEvent::FdWrite(write) = write_guest.resume(test_budget()).expect("fd_write event")
        else {
            panic!("expected fd_write");
        };

        let fd_close = core_wasip1_single_import_module(
            Wasip1ImportName::FdClose,
            &[VALTYPE_I32],
            &[VALTYPE_I32],
            &[TestWasmArg::I32(7)],
            false,
        );
        let mut close_guest = TestVm::new(&fd_close).expect("fd_close guest");
        let VmEvent::FdClose(close) = close_guest.resume(test_budget()).expect("fd_close event")
        else {
            panic!("expected fd_close");
        };

        assert_eq!(
            close_guest.finish_fd_write(write, 0, 0),
            Err(WasmError::PendingMismatch)
        );
        close_guest
            .finish_fd_close(close, 0)
            .expect("pending call remains available for matching completion");
    }

    #[test]
    fn wasip1_import_signature_mismatch_is_a_domain_error() {
        let fd_write = core_wasip1_single_import_module(
            Wasip1ImportName::FdWrite,
            &[VALTYPE_I32],
            &[VALTYPE_I32],
            &[TestWasmArg::I32(3)],
            false,
        );
        match TestVm::new(&fd_write) {
            Err(error) => assert_eq!(
                error,
                WasmError::Invalid(diagnostic!("fd_write import signature mismatch"))
            ),
            Ok(_) => panic!("signature-mismatch import must be rejected at load time"),
        }
    }

    #[test]
    fn fd_write_prefix_preflights_all_iovecs_and_zero_vectors_are_empty() {
        for count in [0, 2] {
            let module = core_wasip1_single_import_module(
                Wasip1ImportName::FdWrite,
                &[VALTYPE_I32; 4],
                &[VALTYPE_I32],
                &[
                    TestWasmArg::I32(1),
                    TestWasmArg::I32(0),
                    TestWasmArg::I32(count),
                    TestWasmArg::I32(32),
                ],
                true,
            );
            let mut guest = TestVm::new(&module).unwrap();
            guest.write_memory(0, &128u32.to_le_bytes()).unwrap();
            guest.write_memory(4, &100u32.to_le_bytes()).unwrap();
            guest.write_memory(8, &228u32.to_le_bytes()).unwrap();
            guest.write_memory(12, &100u32.to_le_bytes()).unwrap();
            guest.write_memory(128, &[7; 200]).unwrap();
            let VmEvent::FdWrite(write) = guest.resume(test_budget()).unwrap() else {
                panic!("write");
            };
            let payload = guest.fd_write_payload(write).unwrap();
            assert_eq!(payload.as_bytes().len(), if count == 0 { 0 } else { 96 });
            if count == 2 {
                assert_eq!(payload.as_bytes(), &[7; 96]);
                assert!(guest.finish_fd_write(write, 97, 0).is_err());
                // The invalid tail is checked even though the exposed prefix ends in iovec 0.
                guest.write_memory(8, &65535u32.to_le_bytes()).unwrap();
                assert!(guest.fd_write_payload(write).is_err());
                guest.write_memory(8, &228u32.to_le_bytes()).unwrap();
            }
            guest
                .finish_fd_write(write, if count == 0 { 0 } else { 96 }, 0)
                .unwrap();
            assert_eq!(
                guest.read_memory_u32(32).unwrap(),
                if count == 0 { 0 } else { 96 }
            );
        }
    }

    #[test]
    fn guest_memory_read_bounds_are_checked_before_exposing_payloads() {
        let path_open = core_wasip1_single_import_module(
            Wasip1ImportName::PathOpen,
            &[
                VALTYPE_I32,
                VALTYPE_I32,
                VALTYPE_I32,
                VALTYPE_I32,
                VALTYPE_I32,
                VALTYPE_I64,
                VALTYPE_I64,
                VALTYPE_I32,
                VALTYPE_I32,
            ],
            &[VALTYPE_I32],
            &[
                TestWasmArg::I32(3),
                TestWasmArg::I32(0),
                TestWasmArg::I32(65_535),
                TestWasmArg::I32(2),
                TestWasmArg::I32(0),
                TestWasmArg::I64(1),
                TestWasmArg::I64(1),
                TestWasmArg::I32(0),
                TestWasmArg::I32(196),
            ],
            true,
        );
        let mut guest = TestVm::new(&path_open).expect("path_open guest");
        let VmEvent::PathOpen(path) = guest.resume(test_budget()).expect("path_open event") else {
            panic!("expected path_open");
        };

        assert_eq!(guest.path_bytes(path), Err(WasmError::Truncated));
        guest
            .finish_path_open(path, 0, 52)
            .expect("pending call remains completable after failed payload read");
    }

    #[test]
    fn completion_writeback_bounds_are_checked_before_finishing_import() {
        let fdstat = core_wasip1_single_import_module(
            Wasip1ImportName::FdFdstatGet,
            &[VALTYPE_I32, VALTYPE_I32],
            &[VALTYPE_I32],
            &[TestWasmArg::I32(1), TestWasmArg::I32(65_535)],
            true,
        );
        let mut guest = TestVm::new(&fdstat).expect("fdstat guest");
        let VmEvent::FdFdstatGet(stat) = guest.resume(test_budget()).expect("fdstat event") else {
            panic!("expected fd_fdstat_get");
        };

        assert_eq!(
            guest.finish_fd_fdstat_get(
                stat,
                FdStat::new(WASIP1_FILETYPE_REGULAR_FILE, 0, 0b11, 0),
                0,
            ),
            Err(WasmError::Truncated)
        );
        guest
            .finish_fd_fdstat_get(
                stat,
                FdStat::new(WASIP1_FILETYPE_REGULAR_FILE, 0, 0b11, 0),
                52,
            )
            .expect("failed writeback does not consume the pending import");
        assert_eq!(
            guest
                .resume(test_budget())
                .expect("done after errno completion"),
            VmEvent::Exit(0)
        );
    }

    #[test]
    fn fuel_budget_stops_before_import_and_pending_completion_boundaries() {
        let fd_close = core_wasip1_single_import_module(
            Wasip1ImportName::FdClose,
            &[VALTYPE_I32],
            &[VALTYPE_I32],
            &[TestWasmArg::I32(7)],
            false,
        );
        let mut guest = TestVm::new(&fd_close).expect("fd_close guest");

        assert_eq!(
            guest
                .resume(BudgetRun::new(0x0102, 0x0304, 1))
                .expect("budget expiration is visible"),
            VmEvent::BudgetExpired(BudgetExpired::new(0x0102, 0x0304))
        );

        let VmEvent::FdClose(close) = guest
            .resume(BudgetRun::new(0x0102, 0x0305, 1))
            .expect("next fuel tick reaches the import boundary")
        else {
            panic!("expected fd_close import boundary");
        };

        assert_eq!(
            guest.resume(test_budget()),
            Err(WasmError::PendingCall),
            "guest execution must not run past a pending import"
        );
        guest
            .finish_fd_close(close, 0)
            .expect("matching completion resumes the pending import");
        assert_eq!(
            guest.resume(test_budget()).expect("done after completion"),
            VmEvent::Exit(0)
        );
    }

    #[test]
    fn fuel_budget_stops_before_memory_grow_pending_and_waits_for_completion() {
        static CORE_MEMORY_GROW_GUEST: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x04, 0x01, 0x60, 0x00, 0x00,
            0x03, 0x02, 0x01, 0x00, 0x05, 0x04, 0x01, 0x01, 0x00, 0x01, 0x07, 0x0a, 0x01, 0x06,
            b'_', b's', b't', b'a', b'r', b't', 0x00, 0x00, 0x0a, 0x09, 0x01, 0x07, 0x00, 0x41,
            0x01, 0x40, 0x00, 0x1a, 0x0b,
        ];
        let mut guest = TestVm::new(CORE_MEMORY_GROW_GUEST).expect("memory.grow guest");

        assert_eq!(
            guest
                .resume(BudgetRun::new(0x0203, 0x0405, 1))
                .expect("budget expiration is visible"),
            VmEvent::BudgetExpired(BudgetExpired::new(0x0203, 0x0405))
        );

        let VmEvent::MemoryGrow(event) = guest
            .resume(BudgetRun::new(0x0203, 0x0406, 1))
            .expect("next fuel tick reaches memory.grow")
        else {
            panic!("expected memory.grow pending request");
        };
        assert_eq!(event.previous_pages, 0);
        assert_eq!(event.requested_pages, 1);
        assert_eq!(event.max_pages, 1);

        assert_eq!(
            guest.resume(test_budget()),
            Err(WasmError::PendingCall),
            "guest execution must not run past a pending memory grow request"
        );
        assert_eq!(guest.finish_memory_grow_event(event, true), Ok(()));
        assert_eq!(
            guest
                .resume(test_budget())
                .expect("done after memory grow request"),
            VmEvent::Exit(0)
        );
    }

    #[test]
    fn core_wasip1_trampoline_maps_syscall_surface() {
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(|| {
                {
                    let fd_read = core_wasip1_single_import_module(
                        Wasip1ImportName::FdRead,
                        &[VALTYPE_I32, VALTYPE_I32, VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[
                            TestWasmArg::I32(0),
                            TestWasmArg::I32(16),
                            TestWasmArg::I32(1),
                            TestWasmArg::I32(40),
                        ],
                        true,
                    );
                    let mut guest = TestVm::new(&fd_read).expect("fd_read");
                    let VmEvent::FdRead(read) = guest.resume(test_budget()).expect("fd_read trap")
                    else {
                        panic!("expected fd_read");
                    };
                    assert_eq!(read.fd(), 0);
                    assert_eq!(read.iovs(), 16);
                    assert_eq!(read.iovs_len(), 1);
                    assert_eq!(read.nread(), 40);
                    guest
                        .finish_fd_read(read, &[], 52)
                        .expect("complete fd_read errno");
                }

                {
                    let fdstat = core_wasip1_single_import_module(
                        Wasip1ImportName::FdFdstatGet,
                        &[VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(1), TestWasmArg::I32(80)],
                        true,
                    );
                    let mut guest = TestVm::new(&fdstat).expect("fdstat full");
                    let VmEvent::FdFdstatGet(stat) =
                        guest.resume(test_budget()).expect("fdstat trap")
                    else {
                        panic!("expected fd_fdstat_get");
                    };
                    assert_eq!(stat.fd(), 1);
                    assert_eq!(stat.out_ptr(), 80);
                    guest
                        .finish_fd_fdstat_get(
                            stat,
                            FdStat::new(WASIP1_FILETYPE_REGULAR_FILE, 0, 0b11, 0),
                            0,
                        )
                        .expect("complete fdstat");
                    let mut rights = [0u8; 8];
                    guest
                        .read_memory(80 + WASIP1_FDSTAT_RIGHTS_BASE_OFFSET, &mut rights)
                        .expect("fdstat rights memory");
                    assert_eq!(u64::from_le_bytes(rights), 0b11);
                }

                {
                    let fd_prestat = core_wasip1_single_import_module(
                        Wasip1ImportName::FdPrestatGet,
                        &[VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(3), TestWasmArg::I32(80)],
                        true,
                    );
                    let mut guest = TestVm::new(&fd_prestat).expect("fd_prestat_get");
                    let VmEvent::FdPrestatGet(prestat) =
                        guest.resume(test_budget()).expect("fd_prestat_get trap")
                    else {
                        panic!("expected fd_prestat_get");
                    };
                    assert_eq!(prestat.fd(), 3);
                    assert_eq!(prestat.out_ptr(), 80);
                    guest
                        .finish_fd_prestat_get(prestat, 1, 0)
                        .expect("complete fd_prestat_get");
                    let mut bytes = [0u8; 8];
                    guest
                        .read_memory(80, &mut bytes)
                        .expect("read prestat result");
                    assert_eq!(bytes[0], WASIP1_PRESTAT_TAG_DIR);
                    assert_eq!(
                        u32::from_le_bytes([
                            bytes[WASIP1_PRESTAT_DIR_NAME_LEN_OFFSET],
                            bytes[WASIP1_PRESTAT_DIR_NAME_LEN_OFFSET + 1],
                            bytes[WASIP1_PRESTAT_DIR_NAME_LEN_OFFSET + 2],
                            bytes[WASIP1_PRESTAT_DIR_NAME_LEN_OFFSET + 3],
                        ]),
                        1
                    );
                }

                {
                    let fd_prestat_name = core_wasip1_single_import_module(
                        Wasip1ImportName::FdPrestatDirName,
                        &[VALTYPE_I32, VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[
                            TestWasmArg::I32(3),
                            TestWasmArg::I32(88),
                            TestWasmArg::I32(1),
                        ],
                        true,
                    );
                    let mut guest = TestVm::new(&fd_prestat_name).expect("fd_prestat_dir_name");
                    let VmEvent::FdPrestatDirName(prestat_name) = guest
                        .resume(test_budget())
                        .expect("fd_prestat_dir_name trap")
                    else {
                        panic!("expected fd_prestat_dir_name");
                    };
                    assert_eq!(prestat_name.fd(), 3);
                    assert_eq!(prestat_name.max_len(), 1);
                    guest
                        .finish_fd_prestat_dir_name(prestat_name, b"/", 0)
                        .expect("complete fd_prestat_dir_name");
                    let mut name = [0u8; 1];
                    guest.read_memory(88, &mut name).expect("read prestat name");
                    assert_eq!(&name, b"/");
                }

                {
                    let fd_filestat = core_wasip1_single_import_module(
                        Wasip1ImportName::FdFilestatGet,
                        &[VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(4), TestWasmArg::I32(96)],
                        true,
                    );
                    let mut guest = TestVm::new(&fd_filestat).expect("fd_filestat_get");
                    let VmEvent::FdFilestatGet(stat) =
                        guest.resume(test_budget()).expect("fd_filestat_get trap")
                    else {
                        panic!("expected fd_filestat_get");
                    };
                    assert_eq!(stat.fd(), 4);
                    assert_eq!(stat.out_ptr(), 96);
                    guest
                        .finish_fd_filestat_get(
                            stat,
                            FileStat::new(WASIP1_FILETYPE_REGULAR_FILE, 17),
                            0,
                        )
                        .expect("complete fd_filestat_get");
                    let mut filetype = [0u8; 1];
                    guest
                        .read_memory(96 + WASIP1_FILESTAT_FILETYPE_OFFSET as u32, &mut filetype)
                        .expect("read fd filestat filetype");
                    assert_eq!(filetype[0], WASIP1_FILETYPE_REGULAR_FILE);
                    let mut size = [0u8; 8];
                    guest
                        .read_memory(96 + WASIP1_FILESTAT_SIZE_OFFSET as u32, &mut size)
                        .expect("read fd filestat size");
                    assert_eq!(u64::from_le_bytes(size), 17);
                }

                {
                    let fd_close = core_wasip1_single_import_module(
                        Wasip1ImportName::FdClose,
                        &[VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(7)],
                        false,
                    );
                    let mut guest = TestVm::new(&fd_close).expect("fd_close full");
                    let VmEvent::FdClose(close) =
                        guest.resume(test_budget()).expect("fd_close trap")
                    else {
                        panic!("expected fd_close");
                    };
                    assert_eq!(close.fd(), 7);
                    guest.finish_fd_close(close, 0).expect("complete fd_close");
                }

                {
                    let path_open = core_wasip1_single_import_module(
                        Wasip1ImportName::PathOpen,
                        &[
                            VALTYPE_I32,
                            VALTYPE_I32,
                            VALTYPE_I32,
                            VALTYPE_I32,
                            VALTYPE_I32,
                            VALTYPE_I64,
                            VALTYPE_I64,
                            VALTYPE_I32,
                            VALTYPE_I32,
                        ],
                        &[VALTYPE_I32],
                        &[
                            TestWasmArg::I32(3),
                            TestWasmArg::I32(0),
                            TestWasmArg::I32(160),
                            TestWasmArg::I32(4),
                            TestWasmArg::I32(0),
                            TestWasmArg::I64(1),
                            TestWasmArg::I64(1),
                            TestWasmArg::I32(0),
                            TestWasmArg::I32(196),
                        ],
                        true,
                    );
                    let mut guest = TestVm::new(&path_open).expect("path_open full");
                    let VmEvent::PathOpen(path) =
                        guest.resume(test_budget()).expect("path_open trap")
                    else {
                        panic!("expected path_open trap");
                    };
                    assert_eq!(path.fd(), 3);
                    assert_eq!(path.rights_base(), 1);
                    guest
                        .finish_path_open(path, 0, 52)
                        .expect("complete path_open as ENOSYS");
                    assert_eq!(
                        guest.resume(test_budget()).expect("done after path_open"),
                        VmEvent::Exit(0)
                    );
                }

                {
                    let path_filestat = core_wasip1_single_import_module(
                        Wasip1ImportName::PathFilestatGet,
                        &[
                            VALTYPE_I32,
                            VALTYPE_I32,
                            VALTYPE_I32,
                            VALTYPE_I32,
                            VALTYPE_I32,
                        ],
                        &[VALTYPE_I32],
                        &[
                            TestWasmArg::I32(3),
                            TestWasmArg::I32(0),
                            TestWasmArg::I32(208),
                            TestWasmArg::I32(9),
                            TestWasmArg::I32(224),
                        ],
                        true,
                    );
                    let mut guest = TestVm::new(&path_filestat).expect("path_filestat_get");
                    guest
                        .write_memory(208, b"app/state")
                        .expect("write path filestat path");
                    let VmEvent::PathFilestatGet(stat) =
                        guest.resume(test_budget()).expect("path_filestat_get trap")
                    else {
                        panic!("expected path_filestat_get");
                    };
                    assert_eq!(stat.fd(), 3);
                    assert_eq!(stat.flags(), 0);
                    assert_eq!(
                        guest
                            .path_filestat_bytes(stat)
                            .expect("path filestat bytes")
                            .as_bytes(),
                        b"app/state"
                    );
                    guest
                        .finish_path_filestat_get(
                            stat,
                            FileStat::new(WASIP1_FILETYPE_REGULAR_FILE, 23),
                            0,
                        )
                        .expect("complete path_filestat_get");
                    let mut size = [0u8; 8];
                    guest
                        .read_memory(224 + WASIP1_FILESTAT_SIZE_OFFSET as u32, &mut size)
                        .expect("read path filestat size");
                    assert_eq!(u64::from_le_bytes(size), 23);
                }

                for unsupported in [
                    Wasip1ImportName::FdSeek,
                    Wasip1ImportName::FdFdstatSetRights,
                    Wasip1ImportName::PathLink,
                    Wasip1ImportName::SockSend,
                    Wasip1ImportName::SockRecv,
                    Wasip1ImportName::SockAccept,
                    Wasip1ImportName::SockShutdown,
                    Wasip1ImportName::SchedYield,
                    Wasip1ImportName::ProcRaise,
                ] {
                    let module = core_wasip1_single_import_module(
                        unsupported,
                        &[VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(3)],
                        false,
                    );
                    assert!(
                        matches!(TestVm::new(&module), Err(WasmError::Unsupported(_))),
                        "{} should be rejected while building the WASI P1 import plan",
                        unsupported.name()
                    );
                }

                {
                    let clock_res = core_wasip1_single_import_module(
                        Wasip1ImportName::ClockResGet,
                        &[VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(1), TestWasmArg::I32(88)],
                        true,
                    );
                    let mut guest = TestVm::new(&clock_res).expect("clock_res_get");
                    let VmEvent::ClockResGet(clock) =
                        guest.resume(test_budget()).expect("clock_res_get trap")
                    else {
                        panic!("expected clock_res_get");
                    };
                    assert_eq!(clock.clock_id(), 1);
                    assert_eq!(clock.resolution_ptr(), 88);
                    guest
                        .finish_clock_res_get(clock, 1_000_000, 0)
                        .expect("complete clock_res_get");
                    let mut resolution = [0u8; 8];
                    guest
                        .read_memory(88, &mut resolution)
                        .expect("read clock resolution result");
                    assert_eq!(u64::from_le_bytes(resolution), 1_000_000);
                }

                {
                    let clock = core_wasip1_single_import_module(
                        Wasip1ImportName::ClockTimeGet,
                        &[VALTYPE_I32, VALTYPE_I64, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[
                            TestWasmArg::I32(1),
                            TestWasmArg::I64(1_000),
                            TestWasmArg::I32(96),
                        ],
                        true,
                    );
                    let mut guest = TestVm::new(&clock).expect("clock full");
                    let VmEvent::ClockTimeGet(clock) =
                        guest.resume(test_budget()).expect("clock trap")
                    else {
                        panic!("expected clock_time_get");
                    };
                    assert_eq!(clock.clock_id(), 1);
                    assert_eq!(clock.precision(), 1_000);
                    assert_eq!(clock.time_ptr(), 96);
                    guest
                        .finish_clock_time_get(clock, 123_456_789, 0)
                        .expect("complete clock");
                    let mut nanos = [0u8; 8];
                    guest
                        .read_memory(96, &mut nanos)
                        .expect("read clock result");
                    assert_eq!(u64::from_le_bytes(nanos), 123_456_789);
                }

                {
                    let random = core_wasip1_single_import_module(
                        Wasip1ImportName::RandomGet,
                        &[VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(112), TestWasmArg::I32(4)],
                        true,
                    );
                    let mut guest = TestVm::new(&random).expect("random full");
                    let VmEvent::RandomGet(random) =
                        guest.resume(test_budget()).expect("random trap")
                    else {
                        panic!("expected random_get");
                    };
                    assert_eq!(random.buf(), 112);
                    assert_eq!(random.buf_len(), 4);
                    guest
                        .finish_random_get(random, b"RAND", 0)
                        .expect("complete random");
                    let mut random_out = [0u8; 4];
                    guest
                        .read_memory(112, &mut random_out)
                        .expect("read random result");
                    assert_eq!(&random_out, b"RAND");
                }

                {
                    let poll = core_wasip1_single_import_module(
                        Wasip1ImportName::PollOneoff,
                        &[VALTYPE_I32, VALTYPE_I32, VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[
                            TestWasmArg::I32(120),
                            TestWasmArg::I32(136),
                            TestWasmArg::I32(1),
                            TestWasmArg::I32(152),
                        ],
                        true,
                    );
                    let mut guest = TestVm::new(&poll).expect("poll_oneoff");
                    let VmEvent::PollOneoff(poll) =
                        guest.resume(test_budget()).expect("poll_oneoff trap")
                    else {
                        panic!("expected poll_oneoff");
                    };
                    assert_eq!(poll.in_ptr, 120);
                    assert_eq!(poll.out_ptr, 136);
                    assert_eq!(poll.nsubscriptions, 1);
                    assert_eq!(poll.nevents, 152);
                    guest
                        .finish_poll_oneoff(poll, &[], 52)
                        .expect("complete poll_oneoff errno");
                }
            })
            .expect("spawn wasm test")
            .join()
            .expect("wasm test joins");
    }

    #[test]
    fn path_open_inheriting_rights_never_become_base_io_rights() {
        for (base, inheriting) in [(2, 64), (64, 2), (1 << 14, 66), (0, 66), (2, u64::MAX)] {
            let module = core_wasip1_single_import_module(
                Wasip1ImportName::PathOpen,
                &[
                    VALTYPE_I32,
                    VALTYPE_I32,
                    VALTYPE_I32,
                    VALTYPE_I32,
                    VALTYPE_I32,
                    VALTYPE_I64,
                    VALTYPE_I64,
                    VALTYPE_I32,
                    VALTYPE_I32,
                ],
                &[VALTYPE_I32],
                &[
                    TestWasmArg::I32(3),
                    TestWasmArg::I32(0),
                    TestWasmArg::I32(160),
                    TestWasmArg::I32(10),
                    TestWasmArg::I32(8),
                    TestWasmArg::I64(base),
                    TestWasmArg::I64(inheriting),
                    TestWasmArg::I32(1),
                    TestWasmArg::I32(196),
                ],
                true,
            );
            let mut guest = TestVm::new(&module).unwrap();
            let VmEvent::PathOpen(path) = guest.resume(test_budget()).unwrap() else {
                panic!("path_open expected");
            };
            assert_eq!(path.rights_base(), base);
            assert_eq!(path.open_flags(), 8);
            assert_eq!(path.fd_flags(), 1);
            guest.write_memory(196, &[0xa5; 4]).unwrap();
            guest.finish_path_open(path, 0, 2).unwrap();
            assert_eq!(guest.read_memory_u32(196).unwrap(), 0xa5a5a5a5);
            assert_eq!(guest.resume(test_budget()).unwrap(), VmEvent::Exit(0));
        }
    }

    #[test]
    fn core_wasip1_path_helpers_write_meaningful_choreofs_results() {
        let path_open = core_wasip1_single_import_module(
            Wasip1ImportName::PathOpen,
            &[
                VALTYPE_I32,
                VALTYPE_I32,
                VALTYPE_I32,
                VALTYPE_I32,
                VALTYPE_I32,
                VALTYPE_I64,
                VALTYPE_I64,
                VALTYPE_I32,
                VALTYPE_I32,
            ],
            &[VALTYPE_I32],
            &[
                TestWasmArg::I32(3),
                TestWasmArg::I32(0),
                TestWasmArg::I32(160),
                TestWasmArg::I32(10),
                TestWasmArg::I32(0),
                TestWasmArg::I64(1),
                TestWasmArg::I64(1),
                TestWasmArg::I32(0),
                TestWasmArg::I32(196),
            ],
            true,
        );
        let mut guest = TestVm::new(&path_open).expect("path_open full");
        guest
            .write_memory(160, b"app/config")
            .expect("write path bytes into guest memory");
        let VmEvent::PathOpen(path) = guest.resume(test_budget()).expect("path_open trap") else {
            panic!("expected path_open trap");
        };
        assert_eq!(path.fd(), 3);
        assert_eq!(
            guest.path_bytes(path).expect("read path bytes").as_bytes(),
            b"app/config"
        );
        guest
            .finish_path_open(path, 44, 0)
            .expect("complete path_open with minted fd");
        assert_eq!(guest.read_memory_u32(196).expect("opened fd"), 44);
        assert_eq!(
            guest.resume(test_budget()).expect("done after path_open"),
            VmEvent::Exit(0)
        );

        let fd_readdir = core_wasip1_single_import_module(
            Wasip1ImportName::FdReaddir,
            &[
                VALTYPE_I32,
                VALTYPE_I32,
                VALTYPE_I32,
                VALTYPE_I64,
                VALTYPE_I32,
            ],
            &[VALTYPE_I32],
            &[
                TestWasmArg::I32(44),
                TestWasmArg::I32(224),
                TestWasmArg::I32(32),
                TestWasmArg::I64(0),
                TestWasmArg::I32(260),
            ],
            true,
        );
        let mut guest = TestVm::new(&fd_readdir).expect("readdir full");
        let VmEvent::FdReaddir(path) = guest.resume(test_budget()).expect("fd_readdir trap") else {
            panic!("expected fd_readdir trap");
        };
        assert_eq!(path.fd(), 44);
        assert_eq!(path.cookie(), 0);
        assert_eq!(path.max_len(), 32);
        guest
            .finish_fd_readdir(path, b"config\nstate\n", 0)
            .expect("complete fd_readdir with manifest bytes");
        let mut bytes = [0u8; 13];
        guest
            .read_memory(224, &mut bytes)
            .expect("read fd_readdir bytes");
        assert_eq!(&bytes, b"config\nstate\n");
        assert_eq!(guest.read_memory_u32(260).expect("bufused"), 13);
        assert_eq!(
            guest.resume(test_budget()).expect("done after fd_readdir"),
            VmEvent::Exit(0)
        );
    }

    #[test]
    fn core_wasip1_trampoline_maps_args_and_environment_imports() {
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(|| {
                {
                    let args_sizes = core_wasip1_single_import_module(
                        Wasip1ImportName::ArgsSizesGet,
                        &[VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(16), TestWasmArg::I32(20)],
                        true,
                    );
                    let mut guest = TestVm::new(&args_sizes).expect("args sizes full");
                    let VmEvent::ArgsSizesGet(call) =
                        guest.resume(test_budget()).expect("args sizes trap")
                    else {
                        panic!("expected args_sizes_get");
                    };
                    guest
                        .finish_args_sizes_get(call, 2, 14, 0)
                        .expect("complete args sizes");
                    assert_eq!(guest.read_memory_u32(16).expect("argc"), 2);
                    assert_eq!(guest.read_memory_u32(20).expect("argv size"), 14);
                    assert_eq!(
                        guest.args_layout,
                        Some(WasiVectorLayout::arguments(2, 14).expect("args layout"))
                    );
                }

                {
                    let args_get = core_wasip1_single_import_module(
                        Wasip1ImportName::ArgsGet,
                        &[VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(32), TestWasmArg::I32(64)],
                        true,
                    );
                    let mut guest = TestVm::new(&args_get).expect("args get full");
                    let VmEvent::ArgsGet(call) =
                        guest.resume(test_budget()).expect("args get trap")
                    else {
                        panic!("expected args_get");
                    };
                    guest.args_layout =
                        Some(WasiVectorLayout::arguments(2, 14).expect("args layout"));
                    guest
                        .finish_args_get(call, &[b"hibana", b"wasip1"], 0)
                        .expect("complete args get");
                    assert_eq!(guest.read_memory_u32(32).expect("argv0 ptr"), 64);
                    assert_eq!(guest.read_memory_u32(36).expect("argv1 ptr"), 71);
                    let mut arg_bytes = [0u8; 14];
                    guest
                        .read_memory(64, &mut arg_bytes)
                        .expect("read args bytes");
                    assert_eq!(&arg_bytes, b"hibana\0wasip1\0");
                }

                {
                    let env_sizes = core_wasip1_single_import_module(
                        Wasip1ImportName::EnvironSizesGet,
                        &[VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(128), TestWasmArg::I32(132)],
                        true,
                    );
                    let mut guest = TestVm::new(&env_sizes).expect("env sizes full");
                    let VmEvent::EnvironSizesGet(call) =
                        guest.resume(test_budget()).expect("env sizes trap")
                    else {
                        panic!("expected environ_sizes_get");
                    };
                    guest
                        .finish_environ_sizes_get(call, 1, 10, 0)
                        .expect("complete env sizes");
                    assert_eq!(guest.read_memory_u32(128).expect("env count"), 1);
                    assert_eq!(guest.read_memory_u32(132).expect("env size"), 10);
                    assert_eq!(
                        guest.environ_layout,
                        Some(WasiVectorLayout::environment(1, 10).expect("environment layout"))
                    );
                }

                {
                    let env_get = core_wasip1_single_import_module(
                        Wasip1ImportName::EnvironGet,
                        &[VALTYPE_I32, VALTYPE_I32],
                        &[VALTYPE_I32],
                        &[TestWasmArg::I32(140), TestWasmArg::I32(160)],
                        true,
                    );
                    let mut guest = TestVm::new(&env_get).expect("env get full");
                    let VmEvent::EnvironGet(call) =
                        guest.resume(test_budget()).expect("env get trap")
                    else {
                        panic!("expected environ_get");
                    };
                    guest.environ_layout =
                        Some(WasiVectorLayout::environment(1, 10).expect("environment layout"));
                    guest
                        .finish_environ_get(call, &[(b"MODE", b"test")], 0)
                        .expect("complete env get");
                    assert_eq!(guest.read_memory_u32(140).expect("env ptr"), 160);
                    let mut env_bytes = [0u8; 10];
                    guest
                        .read_memory(160, &mut env_bytes)
                        .expect("read env bytes");
                    assert_eq!(&env_bytes, b"MODE=test\0");
                }
            })
            .expect("spawn args/env wasm test")
            .join()
            .expect("args/env wasm test joins");
    }

    #[test]
    fn multiregion_wasi_completion_preflights_before_publication() {
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(|| {
                let memory_end = DEFAULT_GUEST_MEMORY_BYTES as u32;
                let args_sizes = core_wasip1_single_import_module(
                    Wasip1ImportName::ArgsSizesGet,
                    &[VALTYPE_I32, VALTYPE_I32],
                    &[VALTYPE_I32],
                    &[TestWasmArg::I32(16), TestWasmArg::I32(memory_end - 2)],
                    true,
                );
                let mut guest = TestVm::new(&args_sizes).expect("args sizes module");
                guest
                    .write_memory(16, &[0xa5; 4])
                    .expect("write argc sentinel");
                let VmEvent::ArgsSizesGet(call) =
                    guest.resume(test_budget()).expect("args sizes trap")
                else {
                    panic!("expected args_sizes_get");
                };
                assert_eq!(
                    guest.finish_args_sizes_get(call, 2, 14, 0),
                    Err(WasmError::Truncated)
                );
                let mut argc = [0u8; 4];
                guest
                    .read_memory(16, &mut argc)
                    .expect("read argc sentinel");
                assert_eq!(argc, [0xa5; 4]);
                guest
                    .finish_args_sizes_get(call, 0, 0, 8)
                    .expect("retry pending call without output");
                assert_eq!(
                    guest.resume(test_budget()).expect("args sizes done"),
                    VmEvent::Exit(0)
                );

                let args_get = core_wasip1_single_import_module(
                    Wasip1ImportName::ArgsGet,
                    &[VALTYPE_I32, VALTYPE_I32],
                    &[VALTYPE_I32],
                    &[TestWasmArg::I32(32), TestWasmArg::I32(memory_end - 1)],
                    true,
                );
                let mut guest = TestVm::new(&args_get).expect("args get module");
                guest
                    .write_memory(32, &[0x5a; 8])
                    .expect("write argv sentinel");
                let VmEvent::ArgsGet(call) = guest.resume(test_budget()).expect("args get trap")
                else {
                    panic!("expected args_get");
                };
                guest.args_layout = Some(WasiVectorLayout::arguments(2, 14).expect("args layout"));
                assert!(matches!(
                    guest.finish_args_get(call, &[b"wrong"], 0),
                    Err(WasmError::Invalid(_))
                ));
                assert_eq!(
                    guest.finish_args_get(call, &[b"hibana", b"wasip1"], 0),
                    Err(WasmError::Truncated)
                );
                let mut argv = [0u8; 8];
                guest
                    .read_memory(32, &mut argv)
                    .expect("read argv sentinel");
                assert_eq!(argv, [0x5a; 8]);
                guest
                    .finish_args_get(call, &[], 8)
                    .expect("retry pending args call without output");
                assert_eq!(
                    guest.resume(test_budget()).expect("args get done"),
                    VmEvent::Exit(0)
                );
            })
            .expect("spawn atomic completion test")
            .join()
            .expect("atomic completion test joins");
    }

    #[test]
    fn core_wasip1_trampoline_maps_proc_exit_as_app_termination() {
        static CORE_WASIP1_PROC_EXIT_GUEST: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x60, 0x01, 0x7f,
            0x00, 0x60, 0x00, 0x00, 0x02, 0x24, 0x01, 0x16, b'w', b'a', b's', b'i', b'_', b's',
            b'n', b'a', b'p', b's', b'h', b'o', b't', b'_', b'p', b'r', b'e', b'v', b'i', b'e',
            b'w', b'1', 0x09, b'p', b'r', b'o', b'c', b'_', b'e', b'x', b'i', b't', 0x00, 0x00,
            0x03, 0x02, 0x01, 0x01, 0x07, 0x0a, 0x01, 0x06, b'_', b's', b't', b'a', b'r', b't',
            0x00, 0x01, 0x0a, 0x08, 0x01, 0x06, 0x00, 0x41, 0x07, 0x10, 0x00, 0x0b,
        ];
        let mut guest = TestVm::new(CORE_WASIP1_PROC_EXIT_GUEST)
            .expect("instantiate core wasip1 proc_exit guest");

        assert_eq!(
            guest
                .resume(test_budget())
                .expect("proc_exit trampoline trap"),
            VmEvent::Exit(7)
        );
        assert_eq!(
            guest
                .resume(test_budget())
                .expect("proc_exit terminates app"),
            VmEvent::Exit(7)
        );
    }
}
