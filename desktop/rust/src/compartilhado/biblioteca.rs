//! Abre bibliotecas do sistema em tempo de execução (GStreamer): `dlopen` no Unix e
//! `LoadLibraryExW` no Windows. No Windows, só por caminho completo: um nome solto procuraria a
//! DLL na pasta atual e no PATH, onde outro programa pode pôr uma com o mesmo nome.

use std::ffi::{CStr, c_void};

type Ptr = *mut c_void;

// #region Unix
#[cfg(unix)]
mod sistema {
    use super::{CStr, Ptr};
    use std::ffi::{c_char, c_int};

    unsafe extern "C" {
        fn dlopen(nome: *const c_char, modo: c_int) -> Ptr;
        fn dlsym(biblioteca: Ptr, nome: *const c_char) -> Ptr;
    }
    const RTLD_NOW: c_int = 2;
    const RTLD_GLOBAL: c_int = 0x100;

    // Abre pelo nome (o ld.so acha no sistema)
    pub fn abrir(nome: &CStr) -> Option<Ptr> {
        // SAFETY: nome terminado em NUL; só carrega a biblioteca
        let b = unsafe { dlopen(nome.as_ptr(), RTLD_NOW | RTLD_GLOBAL) };
        (!b.is_null()).then_some(b)
    }

    // O endereço de uma função
    pub fn simbolo(biblioteca: Ptr, nome: &CStr) -> Option<Ptr> {
        // SAFETY: biblioteca aberta por `abrir` e nunca fechada
        let p = unsafe { dlsym(biblioteca, nome.as_ptr()) };
        (!p.is_null()).then_some(p)
    }
}
// #endregion

// #region Windows
#[cfg(windows)]
mod sistema {
    use super::{CStr, Ptr};
    use std::os::windows::ffi::OsStrExt;
    use std::path::Path;
    use windows_sys::Win32::System::LibraryLoader::{
        GetProcAddress, SetDllDirectoryW, LOAD_LIBRARY_SEARCH_DEFAULT_DIRS, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR,
        LoadLibraryExW,
    };

    // Abre pelo caminho completo; as dependências saem da mesma pasta ou do sistema
    pub fn abrir(caminho: &Path) -> Option<Ptr> {
        if !caminho.is_absolute() || !caminho.is_file() {
            return None;
        }
        let largo: Vec<u16> = caminho.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: caminho terminado em NUL; só carrega a biblioteca
        let b = unsafe {
            LoadLibraryExW(
                largo.as_ptr(),
                std::ptr::null_mut(),
                LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_DEFAULT_DIRS,
            )
        };
        (!b.is_null()).then_some(b)
    }

    // Põe a pasta na busca de DLLs do processo (os plugins do GStreamer dependem das DLLs dela) e
    // tira a pasta atual da busca
    pub fn procurar_em(pasta: &Path) -> bool {
        let largo: Vec<u16> = pasta.as_os_str().encode_wide().chain([0]).collect();
        // SAFETY: caminho terminado em NUL, copiado pelo sistema
        pasta.is_absolute() && unsafe { SetDllDirectoryW(largo.as_ptr()) } != 0
    }

    // O endereço de uma função
    pub fn simbolo(biblioteca: Ptr, nome: &CStr) -> Option<Ptr> {
        // SAFETY: biblioteca aberta por `abrir` e nunca fechada
        unsafe { GetProcAddress(biblioteca, nome.as_ptr().cast()) }.map(|f| f as Ptr)
    }
}
// #endregion

#[cfg(windows)]
pub use sistema::procurar_em;
pub use sistema::{abrir, simbolo};
