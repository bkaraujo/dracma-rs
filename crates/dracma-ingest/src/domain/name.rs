//! O nome de uma linha como o histórico o compara (`NameKey`): sem acentos, em maiúsculas, só as suas palavras de letras
//! (de mais de uma), sem o prefixo da maquininha (`IFD*`, `PAG*`, `PG *`). `"IFD*ARCOS DOURADOS 03/10"` e
//! `"Arcos Dourados"` são o mesmo nome.

/// Os prefixos de maquininha deixados de fora.
const MACHINES: [&str; 5] = ["IFD", "PAG", "PG", "EC", "MP"];

/// A chave de `name`; vazia quando ele não tem palavra.
pub fn name_key(name: &str) -> String {
    let plain = br_commons::text::normalize(name);
    let words: Vec<&str> = plain
        .split(|c: char| !c.is_ascii_uppercase())
        .filter(|word| word.len() > 1)
        .collect();
    let start = usize::from(words.first().is_some_and(|first| MACHINES.contains(first)));
    words[start..].join(" ")
}

#[cfg(test)]
mod tests {
    use super::name_key;

    #[test]
    fn the_key_has_only_the_words_without_the_machine() {
        assert_eq!(name_key("IFD*ARCOS DOURADOS 03/10"), "ARCOS DOURADOS");
        assert_eq!(name_key("Arcos Dourados"), "ARCOS DOURADOS");
        assert_eq!(name_key("PG *Padaria São João"), "PADARIA SAO JOAO");
        assert_eq!(name_key("12/10 x"), "");
    }
}
