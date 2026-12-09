use std::net::TcpListener;

/// Se a porta TCP já está em uso: tenta `bind` e a falha indica uso. Portável, sem consultar o SO.
#[must_use]
pub fn is_port_in_use(port: u16) -> bool {
    TcpListener::bind(("0.0.0.0", port)).is_err()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_a_bound_port_and_a_released_one() {
        let listener = TcpListener::bind(("0.0.0.0", 0)).unwrap();
        let port = listener.local_addr().unwrap().port();
        assert!(is_port_in_use(port));

        drop(listener);
        assert!(!is_port_in_use(port));
    }
}
