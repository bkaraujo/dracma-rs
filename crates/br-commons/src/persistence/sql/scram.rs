//! SCRAM-SHA-256 (RFC 5802 e RFC 7677), o lado do cliente, como o PostgreSQL o usa (canal sem vínculo, `n,,`).

use super::error::{SqlError, SqlResult};
use crate::crypto;

/// O mecanismo anunciado pelo servidor.
pub const MECHANISM: &str = "SCRAM-SHA-256";

/// Estado de uma troca SCRAM no cliente.
pub struct Scram {
    password: Vec<u8>,
    nonce: String,
    first_bare: String,
    server_signature: Vec<u8>,
}

impl Scram {
    /// Começa a troca com um nonce aleatório. O PostgreSQL ignora o usuário do SCRAM (usa o do startup).
    ///
    /// # Errors
    /// Falha ao obter bytes aleatórios do sistema.
    pub fn new(password: &str) -> SqlResult<Self> {
        let nonce = crypto::base64_encode(&crypto::random_bytes(18)?);
        Ok(Self::with_nonce(password, "", nonce))
    }

    /// Como [`Scram::new`], com usuário e nonce dados (vetores de teste).
    pub fn with_nonce(password: &str, user: &str, nonce: String) -> Self {
        let first_bare = format!(
            "n={},r={nonce}",
            user.replace('=', "=3D").replace(',', "=2C")
        );
        Self {
            password: password.as_bytes().to_vec(),
            nonce,
            first_bare,
            server_signature: Vec::new(),
        }
    }

    /// A primeira mensagem do cliente.
    pub fn client_first(&self) -> String {
        format!("n,,{}", self.first_bare)
    }

    /// Processa a primeira mensagem do servidor e devolve a final do cliente (com a prova).
    ///
    /// # Errors
    /// Mensagem malformada ou nonce que não estende o do cliente.
    pub fn client_final(&mut self, server_first: &str) -> SqlResult<String> {
        let (mut nonce, mut salt, mut iterations) = (None, None, None);
        for part in server_first.split(',') {
            match part.split_once('=') {
                Some(("r", value)) => nonce = Some(value),
                Some(("s", value)) => salt = crypto::base64_decode(value),
                Some(("i", value)) => iterations = value.parse::<u32>().ok(),
                _ => {}
            }
        }
        let (Some(nonce), Some(salt), Some(iterations)) = (nonce, salt, iterations) else {
            return Err(SqlError::new("SCRAM: malformed server-first-message"));
        };
        if !nonce.starts_with(&self.nonce) || iterations == 0 {
            return Err(SqlError::new("SCRAM: invalid server nonce"));
        }

        let salted = crypto::pbkdf2_hmac_sha256(&self.password, &salt, iterations, 32);
        let client_key = crypto::hmac_sha256(&salted, b"Client Key");
        let stored_key = crypto::sha256(&client_key);
        let without_proof = format!("c=biws,r={nonce}");
        let auth_message = format!("{},{server_first},{without_proof}", self.first_bare);
        let signature = crypto::hmac_sha256(&stored_key, auth_message.as_bytes());
        let proof: Vec<u8> = client_key
            .iter()
            .zip(signature)
            .map(|(a, b)| a ^ b)
            .collect();

        let server_key = crypto::hmac_sha256(&salted, b"Server Key");
        self.server_signature = crypto::hmac_sha256(&server_key, auth_message.as_bytes()).to_vec();
        Ok(format!(
            "{without_proof},p={}",
            crypto::base64_encode(&proof)
        ))
    }

    /// Confere a mensagem final do servidor (`v=<assinatura>`).
    ///
    /// # Errors
    /// Assinatura do servidor ausente ou diferente.
    pub fn verify(&self, server_final: &str) -> SqlResult<()> {
        if let Some(error) = server_final.strip_prefix("e=") {
            return Err(SqlError::new(format!("SCRAM: {error}")));
        }
        let signature = server_final
            .strip_prefix("v=")
            .and_then(crypto::base64_decode)
            .ok_or_else(|| SqlError::new("SCRAM: malformed server-final-message"))?;
        if crypto::constant_time_eq(&signature, &self.server_signature) {
            Ok(())
        } else {
            Err(SqlError::new("SCRAM: server signature mismatch"))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Scram;

    /// RFC 7677 §3.
    #[test]
    fn follows_the_rfc_7677_exchange() {
        let mut scram = Scram::with_nonce("pencil", "user", "rOprNGfwEbeRWgbNEkqO".to_owned());
        assert_eq!(scram.client_first(), "n,,n=user,r=rOprNGfwEbeRWgbNEkqO");
        let server_first = "r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,s=W22ZaJ0SNY7soEsUEjb6gQ==,i=4096";
        assert_eq!(
            scram.client_final(server_first).unwrap(),
            "c=biws,r=rOprNGfwEbeRWgbNEkqO%hvYDpWUa2RaTCAfuxFIlj)hNlF$k0,p=dHzbZapWIk4jUhN+Ute9ytag9zjfMHgsqmmiz7AndVQ="
        );
        scram
            .verify("v=6rriTRBi23WpRR/wtup+mMhUZUn/dB5nLTJRsjl95G4=")
            .unwrap();
        assert!(scram.verify("v=AAAA").is_err());
        assert!(scram.verify("e=invalid-proof").is_err());
    }

    #[test]
    fn refuses_a_nonce_that_does_not_extend_ours() {
        let mut scram = Scram::with_nonce("pencil", "user", "abc".to_owned());
        assert!(
            scram
                .client_final("r=xyz,s=W22ZaJ0SNY7soEsUEjb6gQ==,i=4096")
                .is_err()
        );
        assert!(scram.client_final("garbage").is_err());
    }
}
