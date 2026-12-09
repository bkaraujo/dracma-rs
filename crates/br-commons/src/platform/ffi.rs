//! Único módulo com `unsafe` e `extern "C"` da plataforma.

#![allow(unsafe_code)]

#[cfg(target_os = "linux")]
mod linux {
    use std::ffi::{c_int, c_ulong, c_ushort};

    /// `struct winsize` de `<sys/ioctl.h>`.
    #[repr(C)]
    #[derive(Default)]
    struct WinSize {
        rows: c_ushort,
        cols: c_ushort,
        x_pixel: c_ushort,
        y_pixel: c_ushort,
    }

    /// `TIOCGWINSZ` (x86, ARM e RISC-V; MIPS e PowerPC usam outro valor).
    const TIOCGWINSZ: c_ulong = 0x5413;

    unsafe extern "C" {
        fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    }

    /// `(colunas, linhas)` do terminal em `fd`, ou `None` se não for um terminal.
    pub fn window_size(fd: i32) -> Option<(u16, u16)> {
        let mut size = WinSize::default();
        // SAFETY: `TIOCGWINSZ` escreve só uma `winsize` no ponteiro, válido e exclusivo durante a chamada;
        // um `fd` inválido só faz `ioctl` falhar.
        let status = unsafe { ioctl(fd, TIOCGWINSZ, &raw mut size) };
        (status == 0).then_some((size.cols, size.rows))
    }
}

#[cfg(target_os = "linux")]
pub use linux::window_size;
