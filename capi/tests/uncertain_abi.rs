//! Optional uncertainty header: plain header unchanged, C99 and C++ include orders, notes, errors.
use ricemath_finite_math_capi::*;
use std::ffi::CStr;
use std::fs;
use std::path::Path;
use std::process::Command;

#[allow(dead_code)]
#[path = "tool_present/mod.rs"]
mod tool_present;
#[cfg(unix)]
use tool_present::tool_present;

const ROOT: &str = env!("CARGO_MANIFEST_DIR");

fn read(path: &str) -> String {
    fs::read_to_string(Path::new(ROOT).join(path)).unwrap_or_default()
}

#[test]
fn plain_header_has_no_uncertainty_types() {
    let plain = read("include/ricemath_finite_math.h");
    assert!(!plain.contains("rm_measured") && !plain.contains("uncertain"));
    let optional = read("include/ricemath_finite_math_uncertain.h");
    assert!(optional.contains("#include \"ricemath_finite_math.h\""));
    for guard in [
        "RM_MEASURED_DEFINED",
        "RM_MEASURED_OUT_DEFINED",
        "RM_MEASURED_F32_DEFINED",
        "RM_MEASURED_OUT_F32_DEFINED",
    ] {
        assert!(optional.contains(&format!("#ifndef {guard}\n#define {guard}\n")));
    }
}

#[test]
fn layouts_match_c() {
    assert_eq!(size_of::<RmMeasured>(), 16);
    assert_eq!(size_of::<RmMeasuredOut>(), 24);
    assert_eq!(size_of::<RmMeasuredF32>(), 8);
    assert_eq!(size_of::<RmMeasuredOutF32>(), 12);
    assert_eq!(core::mem::offset_of!(RmMeasuredOut, note), 16);
    assert_eq!(core::mem::offset_of!(RmMeasuredOutF32, note), 8);
}

#[test]
fn notes_and_text() {
    assert_eq!(make_note(RM_FINITE_NOTE_NEAR_LIMIT, None), 1);
    assert_eq!(make_note(RM_FINITE_NOTE_UNAVAILABLE, Some(0)), 258);
    assert_eq!(make_note(RM_FINITE_NOTE_NEAR_LIMIT, Some(2)), 769);
    let text = |n| {
        // SAFETY: the function returns a static, nul-terminated string.
        unsafe { CStr::from_ptr(rm_finite_math_note_text(n)) }
            .to_str()
            .unwrap()
    };
    assert_eq!(text(0), "no note");
    assert_eq!(text(769), "near_limit");
    assert_eq!(text(258), "unavailable");
    assert_eq!(rm_finite_math_note_text(1), rm_finite_math_note_text(257));
}

#[test]
fn invalid_std_dev_writes_nothing() {
    let zero = RmMeasuredOut {
        value: 0.0,
        std_dev: 0.0,
        note: 0,
    };
    let sentinel = RmMeasuredOut {
        value: 7.0,
        std_dev: 8.0,
        note: 9,
    };
    for bad in [-1.0, f64::INFINITY, f64::NEG_INFINITY, f64::NAN] {
        let err = check_std_dev(bad, 1).unwrap_err();
        assert_eq!(err & 255, RM_FINITE_INVALID_STD_DEV);
        assert_eq!((err >> 8) - 1, 1);
        let mut out = sentinel;
        // SAFETY: out is a valid local.
        let status = unsafe { commit_measured(&raw mut out, check_std_dev(bad, 1).map(|()| zero)) };
        assert_eq!(status, err);
        assert_eq!(out, sentinel);
    }
    assert!(check_std_dev(0.0, 0).is_ok());
    for old in 1..=8 {
        assert_ne!(old, RM_FINITE_INVALID_STD_DEV);
    }
    let mut out = zero;
    let ok = RmMeasuredOut {
        value: 1.0,
        std_dev: 2.0,
        note: 3,
    };
    // SAFETY: out is a valid local.
    assert_eq!(unsafe { commit_measured(&raw mut out, Ok(ok)) }, 0);
    assert_eq!(out, ok);
    // SAFETY: a null pointer is allowed and is reported.
    let null = unsafe { commit_measured::<RmMeasuredOut>(core::ptr::null_mut(), Ok(ok)) };
    assert_eq!(null, RM_FINITE_NULL_POINTER);
}

#[test]
#[cfg(unix)]
fn c99_and_cpp_clients_compile_in_both_orders() {
    if !tool_present("cc", "--version") || !tool_present("c++", "--version") {
        return;
    }
    let inc = Path::new(ROOT).join("include");
    let dir = std::env::temp_dir().join(format!("rm_unc_{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let other = "#ifndef RM_MEASURED_DEFINED\n#define RM_MEASURED_DEFINED\ntypedef struct { double value, std_dev; } rm_measured;\n#endif\n";
    fs::write(dir.join("other.h"), other).unwrap();
    let uncertain = "#include \"ricemath_finite_math_uncertain.h\"\n";
    for (lang, std, ext) in [("cc", "-std=c99", "c"), ("c++", "-std=c++11", "cpp")] {
        for order in [
            format!("#include \"other.h\"\n{uncertain}"),
            format!("{uncertain}#include \"other.h\"\n"),
        ] {
            let file = dir.join(format!("t.{ext}"));
            let body = format!(
                "{order}rm_measured m;\nrm_measured_out_f32 o;\nint main(void) {{ return (int)(sizeof m + sizeof o) == 0; }}\n"
            );
            fs::write(&file, body).unwrap();
            let status = Command::new(lang)
                .args([std, "-Wall", "-Wextra", "-Werror", "-fsyntax-only", "-I"])
                .arg(&inc)
                .arg("-I")
                .arg(&dir)
                .arg(&file)
                .status()
                .unwrap();
            assert!(status.success(), "{lang} failed for {order}");
        }
    }
    let _ = fs::remove_dir_all(&dir);
}
