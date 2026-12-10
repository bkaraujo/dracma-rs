//! Apoio aos testes: banco novo no PostgreSQL em contêiner de `br_commons`, com a V1 e a V2 aplicadas (ou vazio), e o
//! servidor com um `Browser` que fala do loopback. Sem contêiner, o teste é pulado.

use crate::context::Dracma;
use br_commons::persistence::sql::{
    Connection, DataSource, Migrator, PoolConfig, testing::new_database,
};

/// Um banco vazio (sem esquema), ou `None` sem contêiner.
pub(crate) fn empty_database() -> Option<DataSource> {
    let config = new_database()?;
    Some(DataSource::new(config, PoolConfig::new("test", 1, 4)).expect("datasource"))
}

/// Um banco com a V1 e a V2, ou `None` sem contêiner.
pub(crate) fn database() -> Option<DataSource> {
    let config = new_database()?;
    let connect = {
        let config = config.clone();
        move || Connection::connect(&config)
    };
    Migrator::new(connect, crate::schema::known())
        .migrate()
        .expect("migrations");
    Some(DataSource::new(config, PoolConfig::new("test", 1, 4)).expect("datasource"))
}

/// A aplicação sobre um banco migrado.
pub(crate) fn dracma(database: DataSource) -> Dracma {
    crate::l10n::register();
    Dracma::over(database).expect("dracma")
}

/// Um PDF de `page` (o texto de `PdfPage::parse`): cada célula na sua posição, uma linha sob a outra, Helvetica 9.
pub(crate) fn pdf(page: &str) -> Vec<u8> {
    let mut content = b"BT /F1 9 Tf\n".to_vec();
    let mut y = 800;
    for line in br_commons::pdf::PdfPage::parse(page).lines {
        for cell in line.cells {
            content.extend_from_slice(format!("1 0 0 1 {} {y} Tm (", cell.left).as_bytes());
            for c in cell.text.chars() {
                let byte = u8::try_from(u32::from(c)).unwrap_or(b'?');
                if matches!(byte, b'(' | b')' | b'\\') {
                    content.push(b'\\');
                }
                content.push(byte);
            }
            content.extend_from_slice(b") Tj\n");
        }
        y -= 14;
    }
    content.extend_from_slice(b"ET\n");
    let mut stream = format!("<< /Length {} >>\nstream\n", content.len()).into_bytes();
    stream.extend_from_slice(&content);
    stream.extend_from_slice(b"\nendstream");
    let objects: Vec<Vec<u8>> = vec![
        b"<< /Type /Catalog /Pages 2 0 R >>".to_vec(),
        b"<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_vec(),
        b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>".to_vec(),
        b"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R >> >> /Contents 5 0 R >>"
            .to_vec(),
        stream,
    ];
    let mut file = b"%PDF-1.4\n".to_vec();
    let mut offsets = Vec::new();
    for (index, object) in objects.iter().enumerate() {
        offsets.push(file.len());
        file.extend_from_slice(format!("{} 0 obj\n", index + 1).as_bytes());
        file.extend_from_slice(object);
        file.extend_from_slice(b"\nendobj\n");
    }
    let xref = file.len();
    file.extend_from_slice(
        format!("xref\n0 {}\n0000000000 65535 f \n", objects.len() + 1).as_bytes(),
    );
    for offset in offsets {
        file.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    file.extend_from_slice(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            objects.len() + 1
        )
        .as_bytes(),
    );
    file
}

macro_rules! database_or_skip {
    () => {
        match $crate::testing::database() {
            Some(database) => database,
            None => return,
        }
    };
}
pub(crate) use database_or_skip;

macro_rules! empty_database_or_skip {
    () => {
        match $crate::testing::empty_database() {
            Some(database) => database,
            None => return,
        }
    };
}
pub(crate) use empty_database_or_skip;
