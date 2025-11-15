#[derive(Clone, PartialEq, Hash)] // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:426
/// Flags group `x86`.
pub struct Flags {
    bytes: [u8; 5], // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:429
}
impl Flags {
    /// Create flags x86 settings group.
    #[allow(unused_variables, reason = "generated code")] // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:26
    pub fn new(shared: &settings::Flags, builder: &Builder) -> Self {
        let bvec = builder.state_for("x86"); // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:31
        let mut x86 = Self { bytes: [0; 5] }; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:32
        debug_assert_eq!(bvec.len(), 3); // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:38
        x86.bytes[0..3].copy_from_slice(&bvec); // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:43
        // Precompute #17.
        if x86.has_avx() {
            x86.bytes[2] |= 1 << 1; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #18.
        if x86.has_avx() && x86.has_avx2() {
            x86.bytes[2] |= 1 << 2; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #19.
        if x86.has_avx512bitalg() {
            x86.bytes[2] |= 1 << 3; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #20.
        if x86.has_avx512dq() {
            x86.bytes[2] |= 1 << 4; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #21.
        if x86.has_avx512f() {
            x86.bytes[2] |= 1 << 5; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #22.
        if x86.has_avx512vbmi() {
            x86.bytes[2] |= 1 << 6; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #23.
        if x86.has_avx512vl() {
            x86.bytes[2] |= 1 << 7; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #24.
        if x86.has_bmi1() {
            x86.bytes[3] |= 1 << 0; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #25.
        if x86.has_bmi2() {
            x86.bytes[3] |= 1 << 1; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #26.
        if x86.has_cmpxchg16b() {
            x86.bytes[3] |= 1 << 2; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #27.
        if x86.has_avx() && x86.has_fma() {
            x86.bytes[3] |= 1 << 3; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #28.
        if x86.has_lzcnt() {
            x86.bytes[3] |= 1 << 4; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #29.
        if x86.has_popcnt() && x86.has_sse42() {
            x86.bytes[3] |= 1 << 5; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #30.
        if x86.has_sse3() {
            x86.bytes[3] |= 1 << 6; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #31.
        if x86.has_sse41() {
            x86.bytes[3] |= 1 << 7; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #32.
        if x86.has_sse41() && x86.has_sse42() {
            x86.bytes[4] |= 1 << 0; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        // Precompute #33.
        if x86.has_ssse3() {
            x86.bytes[4] |= 1 << 1; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:54
        }
        x86 // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:64
    }
}
impl Flags {
    /// Iterates the setting values.
    pub fn iter(&self) -> impl Iterator<Item = Value> + use<> {
        let mut bytes = [0; 3]; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:74
        bytes.copy_from_slice(&self.bytes[0..3]); // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:75
        DESCRIPTORS.iter().filter_map(move |d| {
            let values = match &d.detail {
                detail::Detail::Preset => return None, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:78
                detail::Detail::Enum { last, enumerators } => Some(TEMPLATE.enums(*last, *enumerators)), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:79
                _ => None // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:80
            }
            ; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:82
            Some(Value { name: d.name, detail: d.detail, values, value: bytes[d.offset as usize] }) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:83
        }
        ) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:85
    }
}
/// User-defined settings.
#[allow(dead_code, reason = "generated code")] // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:209
impl Flags {
    /// Dynamic numbered predicate getter.
    fn numbered_predicate(&self, p: usize) -> bool {
        self.bytes[0 + p / 8] & (1 << (p % 8)) != 0 // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:214
    }
    /// Has support for SSE3.
    /// SSE3: CPUID.01H:ECX.SSE3[bit 0]
    pub fn has_sse3(&self) -> bool {
        self.numbered_predicate(0) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for SSSE3.
    /// SSSE3: CPUID.01H:ECX.SSSE3[bit 9]
    pub fn has_ssse3(&self) -> bool {
        self.numbered_predicate(1) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for CMPXCHG16b.
    /// CMPXCHG16b: CPUID.01H:ECX.CMPXCHG16B[bit 13]
    pub fn has_cmpxchg16b(&self) -> bool {
        self.numbered_predicate(2) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for SSE4.1.
    /// SSE4.1: CPUID.01H:ECX.SSE4_1[bit 19]
    pub fn has_sse41(&self) -> bool {
        self.numbered_predicate(3) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for SSE4.2.
    /// SSE4.2: CPUID.01H:ECX.SSE4_2[bit 20]
    pub fn has_sse42(&self) -> bool {
        self.numbered_predicate(4) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for AVX.
    /// AVX: CPUID.01H:ECX.AVX[bit 28]
    pub fn has_avx(&self) -> bool {
        self.numbered_predicate(5) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for AVX2.
    /// AVX2: CPUID.07H:EBX.AVX2[bit 5]
    pub fn has_avx2(&self) -> bool {
        self.numbered_predicate(6) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for FMA.
    /// FMA: CPUID.01H:ECX.FMA[bit 12]
    pub fn has_fma(&self) -> bool {
        self.numbered_predicate(7) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for AVX512BITALG.
    /// AVX512BITALG: CPUID.07H:ECX.AVX512BITALG[bit 12]
    pub fn has_avx512bitalg(&self) -> bool {
        self.numbered_predicate(8) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for AVX512DQ.
    /// AVX512DQ: CPUID.07H:EBX.AVX512DQ[bit 17]
    pub fn has_avx512dq(&self) -> bool {
        self.numbered_predicate(9) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for AVX512VL.
    /// AVX512VL: CPUID.07H:EBX.AVX512VL[bit 31]
    pub fn has_avx512vl(&self) -> bool {
        self.numbered_predicate(10) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for AVX512VMBI.
    /// AVX512VBMI: CPUID.07H:ECX.AVX512VBMI[bit 1]
    pub fn has_avx512vbmi(&self) -> bool {
        self.numbered_predicate(11) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for AVX512F.
    /// AVX512F: CPUID.07H:EBX.AVX512F[bit 16]
    pub fn has_avx512f(&self) -> bool {
        self.numbered_predicate(12) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for POPCNT.
    /// POPCNT: CPUID.01H:ECX.POPCNT[bit 23]
    pub fn has_popcnt(&self) -> bool {
        self.numbered_predicate(13) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for BMI1.
    /// BMI1: CPUID.(EAX=07H, ECX=0H):EBX.BMI1[bit 3]
    pub fn has_bmi1(&self) -> bool {
        self.numbered_predicate(14) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for BMI2.
    /// BMI2: CPUID.(EAX=07H, ECX=0H):EBX.BMI2[bit 8]
    pub fn has_bmi2(&self) -> bool {
        self.numbered_predicate(15) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Has support for LZCNT.
    /// LZCNT: CPUID.EAX=80000001H:ECX.LZCNT[bit 5]
    pub fn has_lzcnt(&self) -> bool {
        self.numbered_predicate(16) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:171
    }
    /// Computed predicate `x86.has_avx()`.
    pub fn use_avx(&self) -> bool {
        self.numbered_predicate(17) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_avx() && x86.has_avx2()`.
    pub fn use_avx2(&self) -> bool {
        self.numbered_predicate(18) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_avx512bitalg()`.
    pub fn use_avx512bitalg(&self) -> bool {
        self.numbered_predicate(19) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_avx512dq()`.
    pub fn use_avx512dq(&self) -> bool {
        self.numbered_predicate(20) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_avx512f()`.
    pub fn use_avx512f(&self) -> bool {
        self.numbered_predicate(21) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_avx512vbmi()`.
    pub fn use_avx512vbmi(&self) -> bool {
        self.numbered_predicate(22) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_avx512vl()`.
    pub fn use_avx512vl(&self) -> bool {
        self.numbered_predicate(23) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_bmi1()`.
    pub fn use_bmi1(&self) -> bool {
        self.numbered_predicate(24) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_bmi2()`.
    pub fn use_bmi2(&self) -> bool {
        self.numbered_predicate(25) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_cmpxchg16b()`.
    pub fn use_cmpxchg16b(&self) -> bool {
        self.numbered_predicate(26) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_avx() && x86.has_fma()`.
    pub fn use_fma(&self) -> bool {
        self.numbered_predicate(27) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_lzcnt()`.
    pub fn use_lzcnt(&self) -> bool {
        self.numbered_predicate(28) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_popcnt() && x86.has_sse42()`.
    pub fn use_popcnt(&self) -> bool {
        self.numbered_predicate(29) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_sse3()`.
    pub fn use_sse3(&self) -> bool {
        self.numbered_predicate(30) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_sse41()`.
    pub fn use_sse41(&self) -> bool {
        self.numbered_predicate(31) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_sse41() && x86.has_sse42()`.
    pub fn use_sse42(&self) -> bool {
        self.numbered_predicate(32) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
    /// Computed predicate `x86.has_ssse3()`.
    pub fn use_ssse3(&self) -> bool {
        self.numbered_predicate(33) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:201
    }
}
static DESCRIPTORS: [detail::Descriptor; 84] = [ // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:253
    detail::Descriptor {
        name: "has_sse3", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for SSE3.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 0, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 0 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_ssse3", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for SSSE3.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 0, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 1 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_cmpxchg16b", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for CMPXCHG16b.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 0, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 2 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_sse41", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for SSE4.1.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 0, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 3 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_sse42", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for SSE4.2.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 0, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 4 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_avx", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for AVX.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 0, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 5 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_avx2", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for AVX2.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 0, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 6 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_fma", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for FMA.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 0, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 7 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_avx512bitalg", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for AVX512BITALG.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 1, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 0 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_avx512dq", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for AVX512DQ.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 1, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 1 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_avx512vl", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for AVX512VL.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 1, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 2 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_avx512vbmi", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for AVX512VMBI.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 1, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 3 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_avx512f", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for AVX512F.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 1, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 4 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_popcnt", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for POPCNT.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 1, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 5 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_bmi1", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for BMI1.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 1, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 6 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_bmi2", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for BMI2.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 1, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 7 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "has_lzcnt", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:261
        description: "Has support for LZCNT.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:262
        offset: 2, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:263
        detail: detail::Detail::Bool { bit: 0 }, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:266
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:288
    detail::Descriptor {
        name: "sse3", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "SSE3 and earlier.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 0, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "ssse3", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "SSSE3 and earlier.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 3, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "sse41", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "SSE4.1 and earlier.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 6, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "sse42", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "SSE4.2 and earlier.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 9, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "baseline", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "A baseline preset with no extensions enabled.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 12, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "nocona", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Nocona microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 15, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "core2", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Core 2 microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 18, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "penryn", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Penryn microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 21, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "atom", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Atom microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 24, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "bonnell", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Bonnell microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 27, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "silvermont", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Silvermont microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 30, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "slm", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Silvermont microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 33, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "goldmont", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Goldmont microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 36, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "goldmont-plus", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Goldmont Plus microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 39, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "tremont", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Tremont microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 42, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "alderlake", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Alderlake microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 45, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "sierraforest", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Sierra Forest microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 48, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "grandridge", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Grandridge microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 51, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "nehalem", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Nehalem microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 54, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "corei7", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Core i7 microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 57, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "westmere", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Westmere microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 60, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "sandybridge", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Sandy Bridge microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 63, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "corei7-avx", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Core i7 AVX microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 66, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "ivybridge", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Ivy Bridge microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 69, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "core-avx-i", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Intel Core CPU with 64-bit extensions.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 72, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "haswell", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Haswell microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 75, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "core-avx2", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Intel Core CPU with AVX2 extensions.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 78, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "broadwell", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Broadwell microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 81, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "skylake", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Skylake microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 84, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "knl", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Knights Landing microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 87, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "knm", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Knights Mill microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 90, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "skylake-avx512", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Skylake AVX512 microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 93, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "skx", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Skylake AVX512 microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 96, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "cascadelake", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Cascade Lake microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 99, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "cooperlake", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Cooper Lake microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 102, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "cannonlake", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Canon Lake microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 105, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "icelake-client", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Ice Lake microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 108, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "icelake", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Ice Lake microarchitecture", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 111, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "icelake-server", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Ice Lake (server) microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 114, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "tigerlake", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Tiger Lake microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 117, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "sapphirerapids", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Sapphire Rapids microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 120, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "raptorlake", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Raptor Lake microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 123, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "meteorlake", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Meteor Lake microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 126, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "graniterapids", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Granite Rapids microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 129, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "opteron", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Opteron microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 132, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "k8", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "K8 Hammer microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 135, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "athlon64", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Athlon64 microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 138, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "athlon-fx", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Athlon FX microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 141, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "opteron-sse3", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Opteron microarchitecture with support for SSE3 instructions.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 144, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "k8-sse3", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "K8 Hammer microarchitecture with support for SSE3 instructions.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 147, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "athlon64-sse3", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Athlon 64 microarchitecture with support for SSE3 instructions.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 150, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "barcelona", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Barcelona microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 153, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "amdfam10", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "AMD Family 10h microarchitecture", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 156, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "btver1", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Bobcat microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 159, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "btver2", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Jaguar microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 162, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "bdver1", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Bulldozer microarchitecture", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 165, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "bdver2", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Piledriver microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 168, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "bdver3", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Steamroller microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 171, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "bdver4", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Excavator microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 174, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "znver1", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Zen (first generation) microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 177, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "znver2", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Zen (second generation) microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 180, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "znver3", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Zen (third generation) microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 183, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "znver4", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Zen (fourth generation) microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 186, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "x86-64", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Generic x86-64 microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 189, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "x86-64-v2", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Generic x86-64 (V2) microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 192, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "x84_64_v3", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Generic x86_64 (V3) microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 195, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
    detail::Descriptor {
        name: "x86_64_v4", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:293
        description: "Generic x86_64 (V4) microarchitecture.", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:294
        offset: 198, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:295
        detail: detail::Detail::Preset, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:296
    }
    , // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:298
]; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:304
static ENUMERATORS: [&str; 0] = [ // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:307
]; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:313
static HASH_TABLE: [u16; 128] = [ // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:323
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    78, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    77, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    76, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    24, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    79, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    67, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    81, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    23, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    51, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    60, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    15, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    14, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    30, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    1, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    42, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    71, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    68, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    5, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    36, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    66, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    6, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    45, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    22, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    65, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    16, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    7, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    48, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    50, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    25, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    63, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    12, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    44, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    39, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    53, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    70, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    4, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    32, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    3, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    59, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    11, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    13, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    31, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    80, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    74, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    40, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    29, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    47, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    46, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    9, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    55, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    72, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    10, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    75, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    73, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    2, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    62, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    82, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    34, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    8, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    19, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    20, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    49, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    17, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    54, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    61, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    21, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    64, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    69, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    57, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    83, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    27, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    28, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    35, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    37, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    41, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    43, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    33, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    58, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    52, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    18, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    56, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    0xffff, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:335
    26, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
    38, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:327
]; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:339
static PRESETS: [(u8, u8); 201] = [ // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:342
    // sse3: has_sse3
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // ssse3: has_sse3, has_ssse3
    (0b00000011, 0b00000011), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // sse41: has_sse3, has_ssse3, has_sse41
    (0b00001011, 0b00001011), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // sse42: has_sse3, has_ssse3, has_sse41, has_sse42
    (0b00011011, 0b00011011), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // baseline: 
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // nocona: has_sse3, has_cmpxchg16b
    (0b00000101, 0b00000101), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // core2: has_sse3, has_cmpxchg16b
    (0b00000101, 0b00000101), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // penryn: has_sse3, has_ssse3, has_sse41, has_cmpxchg16b
    (0b00001111, 0b00001111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // atom: has_sse3, has_ssse3, has_cmpxchg16b
    (0b00000111, 0b00000111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // bonnell: has_sse3, has_ssse3, has_cmpxchg16b
    (0b00000111, 0b00000111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // silvermont: has_sse3, has_ssse3, has_cmpxchg16b, has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt
    (0b00011111, 0b00011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // slm: has_sse3, has_ssse3, has_cmpxchg16b, has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt
    (0b00011111, 0b00011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // goldmont: has_sse3, has_ssse3, has_cmpxchg16b, has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt
    (0b00011111, 0b00011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // goldmont-plus: has_sse3, has_ssse3, has_cmpxchg16b, has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt
    (0b00011111, 0b00011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // tremont: has_sse3, has_ssse3, has_cmpxchg16b, has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt
    (0b00011111, 0b00011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // alderlake: has_sse3, has_ssse3, has_cmpxchg16b, has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_bmi1, has_bmi2, has_lzcnt, has_fma
    (0b10011111, 0b10011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // sierraforest: has_sse3, has_ssse3, has_cmpxchg16b, has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_bmi1, has_bmi2, has_lzcnt, has_fma
    (0b10011111, 0b10011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // grandridge: has_sse3, has_ssse3, has_cmpxchg16b, has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_bmi1, has_bmi2, has_lzcnt, has_fma
    (0b10011111, 0b10011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // nehalem: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b
    (0b00011111, 0b00011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // corei7: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b
    (0b00011111, 0b00011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // westmere: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b
    (0b00011111, 0b00011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // sandybridge: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx
    (0b00111111, 0b00111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // corei7-avx: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx
    (0b00111111, 0b00111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // ivybridge: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx
    (0b00111111, 0b00111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // core-avx-i: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx
    (0b00111111, 0b00111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // haswell: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // core-avx2: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // broadwell: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // skylake: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // knl: has_popcnt, has_avx512f, has_fma, has_bmi1, has_bmi2, has_lzcnt, has_cmpxchg16b
    (0b10000100, 0b10000100), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11110000, 0b11110000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // knm: has_popcnt, has_avx512f, has_fma, has_bmi1, has_bmi2, has_lzcnt, has_cmpxchg16b
    (0b10000100, 0b10000100), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11110000, 0b11110000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // skylake-avx512: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11110110, 0b11110110), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // skx: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11110110, 0b11110110), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // cascadelake: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11110110, 0b11110110), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // cooperlake: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11110110, 0b11110110), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // cannonlake: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl, has_avx512vbmi
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11111110, 0b11111110), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // icelake-client: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl, has_avx512vbmi, has_avx512bitalg
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // icelake: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl, has_avx512vbmi, has_avx512bitalg
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // icelake-server: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl, has_avx512vbmi, has_avx512bitalg
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // tigerlake: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl, has_avx512vbmi, has_avx512bitalg
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // sapphirerapids: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl, has_avx512vbmi, has_avx512bitalg
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // raptorlake: has_sse3, has_ssse3, has_cmpxchg16b, has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_bmi1, has_bmi2, has_lzcnt, has_fma
    (0b10011111, 0b10011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // meteorlake: has_sse3, has_ssse3, has_cmpxchg16b, has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_bmi1, has_bmi2, has_lzcnt, has_fma
    (0b10011111, 0b10011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // graniterapids: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_avx, has_avx2, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx512f, has_avx512dq, has_avx512vl, has_avx512vbmi, has_avx512bitalg
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // opteron: 
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // k8: 
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // athlon64: 
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // athlon-fx: 
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // opteron-sse3: has_sse3, has_cmpxchg16b
    (0b00000101, 0b00000101), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // k8-sse3: has_sse3, has_cmpxchg16b
    (0b00000101, 0b00000101), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // athlon64-sse3: has_sse3, has_cmpxchg16b
    (0b00000101, 0b00000101), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // barcelona: has_popcnt, has_lzcnt, has_cmpxchg16b
    (0b00000100, 0b00000100), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // amdfam10: has_popcnt, has_lzcnt, has_cmpxchg16b
    (0b00000100, 0b00000100), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // btver1: has_sse3, has_ssse3, has_lzcnt, has_popcnt, has_cmpxchg16b
    (0b00000111, 0b00000111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // btver2: has_sse3, has_ssse3, has_lzcnt, has_popcnt, has_cmpxchg16b, has_avx, has_bmi1
    (0b00100111, 0b00100111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b01100000, 0b01100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // bdver1: has_lzcnt, has_popcnt, has_sse3, has_ssse3, has_cmpxchg16b
    (0b00000111, 0b00000111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // bdver2: has_lzcnt, has_popcnt, has_sse3, has_ssse3, has_cmpxchg16b, has_bmi1
    (0b00000111, 0b00000111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b01100000, 0b01100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // bdver3: has_lzcnt, has_popcnt, has_sse3, has_ssse3, has_cmpxchg16b, has_bmi1
    (0b00000111, 0b00000111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b01100000, 0b01100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // bdver4: has_lzcnt, has_popcnt, has_sse3, has_ssse3, has_cmpxchg16b, has_bmi1, has_avx2, has_bmi2
    (0b01000111, 0b01000111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // znver1: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_bmi1, has_bmi2, has_lzcnt, has_fma, has_cmpxchg16b
    (0b10011111, 0b10011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // znver2: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_bmi1, has_bmi2, has_lzcnt, has_fma, has_cmpxchg16b
    (0b10011111, 0b10011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // znver3: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_bmi1, has_bmi2, has_lzcnt, has_fma, has_cmpxchg16b
    (0b10011111, 0b10011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // znver4: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_bmi1, has_bmi2, has_lzcnt, has_fma, has_cmpxchg16b, has_avx512bitalg, has_avx512dq, has_avx512f, has_avx512vbmi, has_avx512vl
    (0b10011111, 0b10011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11111111, 0b11111111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // x86-64: 
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // x86-64-v2: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b
    (0b00011111, 0b00011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00100000, 0b00100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000000, 0b00000000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // x84_64_v3: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx2
    (0b11011111, 0b11011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100000, 0b11100000), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    // x86_64_v4: has_sse3, has_ssse3, has_sse41, has_sse42, has_popcnt, has_cmpxchg16b, has_bmi1, has_bmi2, has_fma, has_lzcnt, has_avx2, has_avx512dq, has_avx512vl
    (0b11011111, 0b11011111), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b11100110, 0b11100110), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
    (0b00000001, 0b00000001), // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:355
]; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:359
static TEMPLATE: detail::Template = detail::Template {
    name: "x86", // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:374
    descriptors: &DESCRIPTORS, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:375
    enumerators: &ENUMERATORS, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:376
    hash_table: &HASH_TABLE, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:377
    defaults: &[0x00, 0x00, 0x00], // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:378
    presets: &PRESETS, // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:379
}
; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:382
/// Create a `settings::Builder` for the x86 settings group.
pub fn builder() -> Builder {
    Builder::new(&TEMPLATE) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:389
}
impl fmt::Display for Flags {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        writeln!(f, "[x86]")?; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:398
        for d in &DESCRIPTORS {
            if !d.detail.is_preset() {
                write!(f, "{} = ", d.name)?; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:401
                TEMPLATE.format_toml_value(d.detail, self.bytes[d.offset as usize], f)?; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:402
                writeln!(f)?; // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:406
            }
        }
        Ok(()) // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:409
    }
}
impl Flags {
    /// Get the flag values as raw bytes for hashing.
    pub fn hash_key(&self) -> &[u8] {
        &self.bytes // /home/gabeg/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/cranelift-codegen-meta-0.124.3/src/gen_settings.rs:419
    }
}
