"""Source-only experiments for x86-64 runtime-validated BMI2."""
from pathlib import Path
import sys
p=Path("src/attacks.rs")
s=p.read_text()
arm=sys.argv[1]
if arm=="lookup":
    # Perform the entire lookup inside the correctly annotated target-feature
    # function rather than crossing the boundary for the instruction alone.
    a="""        if pext_available() {
            let (mask, _, _, base) = static_sliders::ROOK_PEXT_DESC[sq as usize];
            let idx = base + unsafe { pext(occ, mask) } as usize;
            return static_sliders::ROOK_PEXT_DATA[idx];
        }"""
    for kind in ("ROOK","BISHOP"):
        old=a.replace("ROOK",kind)
        assert s.count(old)==1
        new="        if pext_available() {\n            // SAFETY: runtime BMI2 detection succeeded.\n            return unsafe { "+kind.lower()+"_pext_lookup(sq, occ) };\n        }"
        s=s.replace(old,new,1)
        helper="""
#[cfg(all(target_arch = "x86_64", not(target_feature = "bmi2"), feature = "pext"))]
#[target_feature(enable = "bmi2")]
unsafe fn KIND_pext_lookup(sq: u8, occ: u64) -> u64 {
    let (mask, _, _, base) = static_sliders::UPPER_PEXT_DESC[sq as usize];
    let idx = base + std::arch::x86_64::_pext_u64(occ, mask) as usize;
    static_sliders::UPPER_PEXT_DATA[idx]
}

""".replace("KIND",kind.lower()).replace("UPPER",kind)
        s=s.replace("#[inline(always)]\npub fn "+kind.lower()+"_attacks",helper+"#[inline(always)]\npub fn "+kind.lower()+"_attacks",1)
elif arm=="guarded-instruction":
    # No unguarded target-feature intrinsic call. Runtime dispatch remains
    # explicit. The instruction has no memory accesses or flag effects.
    # Keep the annotated intrinsic for compile-time BMI2 builds.
    a="""#[cfg(target_arch = "x86_64")]
#[inline]
#[target_feature(enable = "bmi2")]
unsafe fn pext(x: u64, mask: u64) -> u64 {
    std::arch::x86_64::_pext_u64(x, mask)
}"""
    assert s.count(a)==1
    s=s.replace(a, """#[cfg(all(target_arch = "x86_64", target_feature = "bmi2", feature = "pext"))]
#[inline]
#[target_feature(enable = "bmi2")]
unsafe fn pext(x: u64, mask: u64) -> u64 {
    std::arch::x86_64::_pext_u64(x, mask)
}

// Contract: caller must establish BMI2 support. This helper is private,
// and both runtime callers check pext_available immediately beforehand.
#[cfg(all(target_arch = "x86_64", not(target_feature = "bmi2"), feature = "pext"))]
#[inline(always)]
unsafe fn pext(x: u64, mask: u64) -> u64 {
    let result: u64;
    // SAFETY: the caller has checked BMI2. PEXT touches only registers
    // and does not change flags. No memory or stack is accessed.
    unsafe {
        core::arch::asm!(
            "pext {result}, {x}, {mask}",
            result = lateout(reg) result,
            x = in(reg) x,
            mask = in(reg) mask,
            options(pure, nomem, nostack, preserves_flags),
        );
    }
    result
}""",1)
else:
    raise ValueError(arm)
p.write_text(s)
