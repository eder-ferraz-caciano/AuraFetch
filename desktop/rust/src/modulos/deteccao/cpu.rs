//! O uso de CPU do app (o processo inteiro: vídeo, tela e detecção), pelo /proc, para a
//! tela mostrar junto do FPS da detecção.

use std::time::Instant;

// #region Medida
/// A medida anterior: o tempo de CPU do processo e o relógio.
pub struct Medidor {
    cpu_anterior: f64,
    quando: Instant,
}

// Os segundos de CPU (usuário + sistema) do processo até agora
#[cfg(windows)]
fn segundos_de_cpu() -> Option<f64> {
    use windows_sys::Win32::Foundation::FILETIME;
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};
    let zero = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut criado, mut fim, mut nucleo, mut usuario) = (zero, zero, zero, zero);
    // SAFETY: os quatro ponteiros são de variáveis locais
    let ok = unsafe { GetProcessTimes(GetCurrentProcess(), &mut criado, &mut fim, &mut nucleo, &mut usuario) };
    // Em unidades de 100 ns
    let s = |t: FILETIME| ((u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)) as f64 / 1e7;
    (ok != 0).then(|| s(nucleo) + s(usuario))
}

// Os segundos de CPU (usuário + sistema) do processo até agora
#[cfg(not(windows))]
fn segundos_de_cpu() -> Option<f64> {
    let texto = std::fs::read_to_string("/proc/self/stat").ok()?;
    // Depois do nome entre parênteses: os campos 14 e 15 (utime, stime) em tiques
    let resto = texto.rsplit_once(')')?.1;
    let campos: Vec<&str> = resto.split_whitespace().collect();
    let (u, s): (f64, f64) = (campos.get(11)?.parse().ok()?, campos.get(12)?.parse().ok()?);
    Some((u + s) / 100.0)
}

impl Medidor {
    // Começa a medir agora
    pub fn novo() -> Self {
        Self {
            cpu_anterior: segundos_de_cpu().unwrap_or(0.0),
            quando: Instant::now(),
        }
    }

    // O uso desde a última leitura, em % da máquina inteira (todos os núcleos)
    pub fn ler(&mut self) -> f64 {
        let agora = segundos_de_cpu().unwrap_or(self.cpu_anterior);
        let passou = self.quando.elapsed().as_secs_f64();
        let nucleos = std::thread::available_parallelism().map_or(1, |n| n.get()) as f64;
        let uso = if passou > 0.0 {
            (agora - self.cpu_anterior) / passou / nucleos * 100.0
        } else {
            0.0
        };
        self.cpu_anterior = agora;
        self.quando = Instant::now();
        uso.clamp(0.0, 100.0)
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;

    // Gastar CPU por um tempo dá uso maior que zero
    #[test]
    fn mede_o_uso() {
        let mut m = Medidor::novo();
        let inicio = Instant::now();
        let mut x = 0u64;
        while inicio.elapsed().as_millis() < 120 {
            x = x.wrapping_mul(31).wrapping_add(7);
        }
        std::hint::black_box(x);
        assert!(m.ler() > 0.0);
    }
}
// #endregion
