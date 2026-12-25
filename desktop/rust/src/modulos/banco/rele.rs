//! Um repasse TCP local entre o driver do banco e o servidor. O driver não deixa fechar o
//! socket por fora; com o repasse, o Cancelar e o limite da leitura fecham os dois lados na
//! hora (o socket do driver recebe o fim e a thread presa termina). Só para servidores na
//! própria máquina, sem TLS: com TLS o certificado não confere com o endereço do repasse.

use std::io;
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

// #region Repasse
/// O repasse aberto: a porta local para o driver e os sockets para fechar.
pub struct Rele {
    pub porta: u16,
    parar: Arc<AtomicBool>,
    sockets: Arc<Mutex<Vec<TcpStream>>>,
}

impl Rele {
    // Escuta numa porta local livre e repassa cada conexão para o servidor
    pub fn abrir(host: &str, porta: u16) -> io::Result<Rele> {
        let destino: SocketAddr = (host.trim_matches(['[', ']']), porta)
            .to_socket_addrs()?
            .next()
            .ok_or_else(|| io::Error::other("endereço sem IP"))?;
        // Conecta ao servidor já: se ele recusa, o erro verdadeiro sai aqui (e a leitura vai direta)
        let mut primeiro = Some(TcpStream::connect_timeout(
            &destino,
            Duration::from_secs(8),
        )?);
        let ouvinte = TcpListener::bind("127.0.0.1:0")?;
        ouvinte.set_nonblocking(true)?;
        let local = ouvinte.local_addr()?.port();
        let parar = Arc::new(AtomicBool::new(false));
        let sockets: Arc<Mutex<Vec<TcpStream>>> = Arc::new(Mutex::new(Vec::new()));
        let (p, lista) = (parar.clone(), sockets.clone());
        std::thread::spawn(move || {
            while !p.load(Ordering::Relaxed) {
                match ouvinte.accept() {
                    Ok((cliente, _)) => {
                        let _ = cliente.set_nonblocking(false);
                        let conectado = match primeiro.take() {
                            Some(s) => Ok(s),
                            None => TcpStream::connect_timeout(&destino, Duration::from_secs(8)),
                        };
                        let Ok(servidor) = conectado else {
                            let _ = cliente.shutdown(Shutdown::Both);
                            continue;
                        };
                        let _ = servidor.set_nodelay(true);
                        let _ = cliente.set_nodelay(true);
                        if let (Ok(c2), Ok(s2), Ok(mut guarda)) =
                            (cliente.try_clone(), servidor.try_clone(), lista.lock())
                        {
                            guarda.push(c2);
                            guarda.push(s2);
                        }
                        copiar(cliente.try_clone(), servidor.try_clone());
                        copiar(servidor.try_clone(), cliente.try_clone());
                        // Se parou enquanto conectava, fecha já
                        if p.load(Ordering::Relaxed) {
                            fechar_todos(&lista);
                        }
                    }
                    Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(20))
                    }
                    Err(_) => break,
                }
            }
        });
        Ok(Rele {
            porta: local,
            parar,
            sockets,
        })
    }

    // Fecha o repasse e todos os sockets (o driver recebe o fim da conexão)
    pub fn fechar(&self) {
        self.parar.store(true, Ordering::Relaxed);
        fechar_todos(&self.sockets);
    }

    // Quantas conexões ainda estão abertas (para os testes)
    pub fn abertos(&self) -> usize {
        self.sockets.lock().map(|l| l.len() / 2).unwrap_or(0)
    }
}

impl Drop for Rele {
    fn drop(&mut self) {
        self.fechar();
    }
}

// Copia de um lado para o outro numa thread; o fim de um lado fecha o outro
fn copiar(de: io::Result<TcpStream>, para: io::Result<TcpStream>) {
    let (Ok(mut de), Ok(mut para)) = (de, para) else {
        return;
    };
    std::thread::spawn(move || {
        let _ = io::copy(&mut de, &mut para);
        let _ = para.shutdown(Shutdown::Both);
        let _ = de.shutdown(Shutdown::Both);
    });
}

fn fechar_todos(lista: &Mutex<Vec<TcpStream>>) {
    if let Ok(mut l) = lista.lock() {
        for s in l.drain(..) {
            let _ = s.shutdown(Shutdown::Both);
        }
    }
}
// #endregion

// #region Testes
#[cfg(test)]
mod testes {
    use super::*;
    use std::io::{Read, Write};

    #[test]
    fn repassa_e_fecha_os_dois_lados() {
        // Um "servidor" que ecoa e depois para de responder
        let servidor = TcpListener::bind("127.0.0.1:0").unwrap();
        let porta = servidor.local_addr().unwrap().port();
        let lado_servidor = std::thread::spawn(move || {
            let (mut s, _) = servidor.accept().unwrap();
            let mut b = [0u8; 4];
            s.read_exact(&mut b).unwrap();
            s.write_all(&b).unwrap();
            // Fica preso lendo até o repasse fechar: read devolve 0 (fim)
            let mut resto = [0u8; 1];
            s.read(&mut resto).unwrap_or(0)
        });
        let rele = Rele::abrir("127.0.0.1", porta).unwrap();
        let mut cliente = TcpStream::connect(("127.0.0.1", rele.porta)).unwrap();
        cliente.write_all(b"ping").unwrap();
        let mut b = [0u8; 4];
        cliente.read_exact(&mut b).unwrap();
        assert_eq!(&b, b"ping");
        std::thread::sleep(Duration::from_millis(50));
        assert_eq!(rele.abertos(), 1);
        rele.fechar();
        // O cliente (o driver) recebe o fim na hora, e o servidor também
        cliente
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        assert_eq!(cliente.read(&mut b).unwrap_or(0), 0);
        assert_eq!(lado_servidor.join().unwrap(), 0);
        assert_eq!(rele.abertos(), 0);
    }
}
// #endregion
