//! Devolve ao sistema a memória que o vídeo usou: o glibc guarda as arenas dos quadros
//! (1920×2160 RGBA, ~16 MB cada) mesmo depois de o player soltar tudo, e o processo ficava
//! com ~550 MB depois de Parar.

// #region Memória
#[cfg(all(target_os = "linux", target_env = "gnu"))]
unsafe extern "C" {
    fn malloc_trim(pad: usize) -> i32;
}

// Pede ao glibc para devolver ao sistema as páginas livres (sem efeito fora do Linux/glibc)
pub fn devolver_ao_sistema() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: malloc_trim só olha as arenas do próprio processo; seguro a qualquer momento
    unsafe {
        malloc_trim(0);
    }
}

// RSS do processo em MB (Linux), para o log e os testes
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
