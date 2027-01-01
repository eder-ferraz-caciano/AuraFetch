//! Devolve ao sistema a memória que o vídeo usou: o glibc guarda as arenas dos quadros
//! (1920×2160 RGBA, ~16 MB cada) mesmo depois de o player soltar tudo, e o processo ficava
//! com ~550 MB depois de Parar.

// #region Memória
#[cfg(all(target_os = "linux", target_env = "gnu"))]
unsafe extern "C" {
    fn malloc_trim(pad: usize) -> i32;
    fn mallopt(param: i32, value: i32) -> i32;
}

/// O `M_ARENA_MAX` do `mallopt` no glibc (malloc.h).
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const M_ARENA_MAX: i32 = -8;
/// O `M_MMAP_THRESHOLD` do `mallopt` no glibc (malloc.h).
#[cfg(all(target_os = "linux", target_env = "gnu"))]
const M_MMAP_THRESHOLD: i32 = -3;

// Limita o malloc a 2 arenas e manda os blocos grandes para o mmap: o ONNX Runtime da detecção e o vídeo alocam em várias threads
// e cada uma ganhava uma arena de até 64 MB que não volta (o QA r3 mediu ~530 MB presos;
// com 2 arenas o mesmo roteiro parou em ~504 MB no total). Chamar no começo do main
pub fn limitar_arenas() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: mallopt só ajusta um parâmetro do alocador do próprio processo
    unsafe {
        mallopt(M_ARENA_MAX, 2);
        // Blocos de 1 MB para cima (os quadros RGBA, 8 MB em 1080p) sempre por mmap: voltam
        // ao sistema ao serem soltos. Sem isso o glibc sobe o limite sozinho depois dos
        // primeiros, e os quadros seguintes fragmentavam o heap (+100 MB em 20 min)
        mallopt(M_MMAP_THRESHOLD, 1024 * 1024);
    }
}

// Pede ao glibc para devolver ao sistema as páginas livres (sem efeito fora do Linux/glibc)
pub fn devolver_ao_sistema() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: malloc_trim só olha as arenas do próprio processo; seguro a qualquer momento
    unsafe {
        malloc_trim(0);
    }
}

// A memória física do processo em MB (Windows), para o log e os testes
#[cfg(windows)]
pub fn rss_mb() -> Option<u64> {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    // SAFETY: a estrutura só tem números e o tamanho passado é o dela
    unsafe {
        let mut m: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        let tamanho = std::mem::size_of_val(&m) as u32;
        m.cb = tamanho;
        (K32GetProcessMemoryInfo(GetCurrentProcess(), &mut m, tamanho) != 0).then(|| m.WorkingSetSize as u64 / (1024 * 1024))
    }
}

// RSS do processo em MB (Linux), para o log e os testes
#[cfg(not(windows))]
pub fn rss_mb() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let linha = status.lines().find(|l| l.starts_with("VmRSS:"))?;
    let kb: u64 = linha.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb / 1024)
}
// #endregion

#[cfg(test)]
mod testes {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    use super::*;

    // Depois de soltar muitos blocos grandes, o RSS volta perto do começo
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    #[test]
    fn rss_volta_depois_de_soltar_os_quadros() {
        let antes = rss_mb().unwrap();
        // Como os quadros do vídeo: muitos blocos médios, de threads diferentes (arenas)
        let threads: Vec<_> = (0..4)
            .map(|_| {
                std::thread::spawn(|| {
                    let blocos: Vec<Vec<u8>> =
                        (0..12).map(|_| vec![7u8; 4 * 1024 * 1024]).collect();
                    blocos.iter().map(|b| b[0] as u64).sum::<u64>()
                })
            })
            .collect();
        for t in threads {
            t.join().unwrap();
        }
        devolver_ao_sistema();
        let depois = rss_mb().unwrap();
        assert!(depois < antes + 64, "antes {antes} MB, depois {depois} MB");
    }
}
