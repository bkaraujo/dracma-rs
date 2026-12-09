//! Leitor de arquivos OLE2 / Compound File Binary (MS-CFB): o contêiner do `XLS`. Somente leitura.
//!
//! Lê o cabeçalho, a FAT (com DIFAT), a mini-FAT, o diretório e os fluxos (normais e mini).

/// Os 8 primeiros bytes de todo arquivo CFB.
pub(super) const SIGNATURE: [u8; 8] = [0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1];

const FREE: u32 = 0xffff_ffff;
const END_OF_CHAIN: u32 = 0xffff_fffe;
const MAX_REGULAR: u32 = 0xffff_fffa;

#[derive(Debug)]
struct DirEntry {
    name: String,
    kind: u8,
    start: u32,
    size: u64,
}

/// Um CFB aberto.
#[derive(Debug)]
pub(super) struct Cfb<'a> {
    data: &'a [u8],
    sector_size: usize,
    mini_sector_size: usize,
    mini_cutoff: u64,
    fat: Vec<u32>,
    mini_fat: Vec<u32>,
    entries: Vec<DirEntry>,
    mini_stream: Vec<u8>,
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(data.get(at..at + 2)?.try_into().ok()?))
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    Some(u32::from_le_bytes(data.get(at..at + 4)?.try_into().ok()?))
}

impl<'a> Cfb<'a> {
    pub(super) fn open(data: &'a [u8]) -> Result<Self, &'static str> {
        const BAD: &str = "bad compound file header";
        if !data.starts_with(&SIGNATURE) || data.len() < 512 {
            return Err(BAD);
        }
        let sector_shift = u16_at(data, 30).ok_or(BAD)?;
        let mini_shift = u16_at(data, 32).ok_or(BAD)?;
        if !(sector_shift == 9 || sector_shift == 12) || mini_shift != 6 {
            return Err("unsupported sector size");
        }
        let sector_size = 1usize << sector_shift;
        let mut cfb = Self {
            data,
            sector_size,
            mini_sector_size: 1 << mini_shift,
            mini_cutoff: u64::from(u32_at(data, 56).ok_or(BAD)?),
            fat: Vec::new(),
            mini_fat: Vec::new(),
            entries: Vec::new(),
            mini_stream: Vec::new(),
        };
        let fat_sectors = u32_at(data, 44).ok_or(BAD)? as usize;
        let first_dir = u32_at(data, 48).ok_or(BAD)?;
        let first_mini_fat = u32_at(data, 60).ok_or(BAD)?;
        let mut difat_next = u32_at(data, 68).ok_or(BAD)?;
        let max_sectors = data.len() / sector_size + 1;
        if fat_sectors > max_sectors {
            return Err(BAD);
        }

        let mut fat_ids: Vec<u32> = (0..109)
            .filter_map(|i| u32_at(data, 76 + i * 4))
            .filter(|&id| id <= MAX_REGULAR)
            .collect();
        let mut guard = 0;
        while difat_next <= MAX_REGULAR && guard < max_sectors {
            let sector = cfb.sector(difat_next).ok_or("bad DIFAT sector")?;
            let per_sector = sector_size / 4 - 1;
            for i in 0..per_sector {
                let id = u32_at(sector, i * 4).ok_or(BAD)?;
                if id <= MAX_REGULAR {
                    fat_ids.push(id);
                }
            }
            difat_next = u32_at(sector, per_sector * 4).ok_or(BAD)?;
            guard += 1;
        }
        fat_ids.truncate(fat_sectors);
        for id in fat_ids {
            let sector = cfb.sector(id).ok_or("FAT sector out of range")?;
            cfb.fat.extend(super::le32(sector));
        }

        let directory = cfb.chain(first_dir, None)?;
        for raw in directory.chunks(128).filter(|raw| raw.len() == 128) {
            let name_len = usize::from(u16_at(raw, 64).ok_or(BAD)?).min(64);
            let units: Vec<u16> = super::le16(&raw[..name_len.saturating_sub(2)]).collect();
            let mut size = u64::from(u32_at(raw, 120).ok_or(BAD)?);
            if sector_size == 4096 {
                size |= u64::from(u32_at(raw, 124).ok_or(BAD)?) << 32;
            }
            cfb.entries.push(DirEntry {
                name: String::from_utf16_lossy(&units),
                kind: raw[66],
                start: u32_at(raw, 116).ok_or(BAD)?,
                size,
            });
        }
        let root = cfb
            .entries
            .first()
            .filter(|entry| entry.kind == 5)
            .ok_or("no root entry")?;
        let (root_start, root_size) = (root.start, root.size);
        if first_mini_fat <= MAX_REGULAR {
            let raw = cfb.chain(first_mini_fat, None)?;
            cfb.mini_fat = super::le32(&raw).collect();
            cfb.mini_stream = cfb.chain(root_start, Some(root_size))?;
        }
        Ok(cfb)
    }

    fn sector(&self, id: u32) -> Option<&'a [u8]> {
        let start = (id as usize)
            .checked_add(1)?
            .checked_mul(self.sector_size)?;
        self.data.get(start..start.checked_add(self.sector_size)?)
    }

    /// Segue a cadeia de setores da FAT a partir de `start`; corta em `limit` bytes, se houver.
    fn chain(&self, start: u32, limit: Option<u64>) -> Result<Vec<u8>, &'static str> {
        let mut out = Vec::new();
        let mut id = start;
        let mut hops = 0usize;
        while id <= MAX_REGULAR {
            if hops > self.fat.len() {
                return Err("sector chain loops");
            }
            hops += 1;
            out.extend_from_slice(self.sector(id).ok_or("sector out of range")?);
            id = *self.fat.get(id as usize).ok_or("sector not in FAT")?;
            if limit.is_some_and(|limit| out.len() as u64 >= limit) {
                break;
            }
        }
        if id != END_OF_CHAIN && id != FREE && id <= MAX_REGULAR {
            return Err("bad sector chain");
        }
        if let Some(limit) = limit {
            out.truncate(usize::try_from(limit).map_err(|_| "stream too large")?);
        }
        Ok(out)
    }

    fn mini_chain(&self, start: u32, size: u64) -> Result<Vec<u8>, &'static str> {
        let mut out = Vec::new();
        let mut id = start;
        let mut hops = 0usize;
        while id <= MAX_REGULAR {
            if hops > self.mini_fat.len() {
                return Err("mini sector chain loops");
            }
            hops += 1;
            let at = (id as usize) * self.mini_sector_size;
            out.extend_from_slice(
                self.mini_stream
                    .get(at..at + self.mini_sector_size)
                    .ok_or("mini sector out of range")?,
            );
            id = *self
                .mini_fat
                .get(id as usize)
                .ok_or("sector not in mini FAT")?;
        }
        out.truncate(usize::try_from(size).map_err(|_| "stream too large")?);
        Ok(out)
    }

    /// Verdadeiro se há um fluxo de nome `name` (sem diferenciar maiúsculas).
    pub(super) fn has_stream(&self, name: &str) -> bool {
        self.find(name).is_some()
    }

    fn find(&self, name: &str) -> Option<&DirEntry> {
        self.entries
            .iter()
            .find(|entry| entry.kind == 2 && entry.name.eq_ignore_ascii_case(name))
    }

    /// O conteúdo do fluxo `name`; `None` se não existir.
    pub(super) fn stream(&self, name: &str) -> Option<Result<Vec<u8>, &'static str>> {
        let entry = self.find(name)?;
        Some(if entry.size < self.mini_cutoff {
            self.mini_chain(entry.start, entry.size)
        } else {
            self.chain(entry.start, Some(entry.size))
        })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    fn put32(out: &mut [u8], at: usize, value: u32) {
        out[at..at + 4].copy_from_slice(&value.to_le_bytes());
    }

    /// CFB de sectores de 512 bytes com `small` (mini, < 4096) e `big` (>= 4096), escrito à mão.
    ///
    /// Setores: 0 FAT, 1 diretório, 2 mini-FAT, 3 mini-stream (raiz), 4.. `big`.
    pub(crate) fn build(small: &[u8], big: &[u8]) -> Vec<u8> {
        assert!(small.len() <= 512 && big.len() >= 4096);
        let big_sectors = big.len().div_ceil(512);
        let total = 4 + big_sectors;
        let mut file = vec![0u8; 512 * (1 + total)];
        file[..8].copy_from_slice(&SIGNATURE);
        file[26..28].copy_from_slice(&3u16.to_le_bytes());
        file[28..30].copy_from_slice(&0xfffeu16.to_le_bytes());
        file[30..32].copy_from_slice(&9u16.to_le_bytes());
        file[32..34].copy_from_slice(&6u16.to_le_bytes());
        put32(&mut file, 44, 1);
        put32(&mut file, 48, 1);
        put32(&mut file, 56, 4096);
        put32(&mut file, 60, 2);
        put32(&mut file, 64, 1);
        put32(&mut file, 68, END_OF_CHAIN);
        put32(&mut file, 76, 0);
        for i in 1..109 {
            put32(&mut file, 76 + i * 4, FREE);
        }
        // FAT
        let fat = 512;
        for sector in 0..128 {
            put32(&mut file, fat + sector * 4, FREE);
        }
        put32(&mut file, fat, 0xffff_fffd);
        for sector in 1..=3 {
            put32(&mut file, fat + sector * 4, END_OF_CHAIN);
        }
        for i in 0..big_sectors {
            let next = if i + 1 == big_sectors {
                END_OF_CHAIN
            } else {
                (5 + i) as u32
            };
            put32(&mut file, fat + (4 + i) * 4, next);
        }
        // diretório: raiz, "Small" (mini), "Big"
        let dir = 512 * 2;
        let mut entry = |index: usize, name: &str, kind: u8, start: u32, size: u32| {
            let at = dir + index * 128;
            for (i, unit) in name.encode_utf16().enumerate() {
                file[at + i * 2..at + i * 2 + 2].copy_from_slice(&unit.to_le_bytes());
            }
            file[at + 64..at + 66].copy_from_slice(&(((name.len() + 1) * 2) as u16).to_le_bytes());
            file[at + 66] = kind;
            put32(&mut file, at + 116, start);
            put32(&mut file, at + 120, size);
        };
        entry(
            0,
            "Root Entry",
            5,
            3,
            64 * ((small.len() as u32).div_ceil(64)),
        );
        entry(1, "Small", 2, 0, small.len() as u32);
        entry(2, "Big", 2, 4, big.len() as u32);
        // mini-FAT: setores mini 0.. em cadeia
        let mini_fat = 512 * 3;
        for i in 0..128 {
            put32(&mut file, mini_fat + i * 4, FREE);
        }
        let minis = small.len().div_ceil(64).max(1);
        for i in 0..minis {
            put32(
                &mut file,
                mini_fat + i * 4,
                if i + 1 == minis {
                    END_OF_CHAIN
                } else {
                    (i + 1) as u32
                },
            );
        }
        file[512 * 4..512 * 4 + small.len()].copy_from_slice(small);
        file[512 * 5..512 * 5 + big.len()].copy_from_slice(big);
        file
    }

    #[test]
    fn reads_mini_and_regular_streams() {
        let small: Vec<u8> = (0..200u32).map(|i| i as u8).collect();
        let big: Vec<u8> = (0..5000u32).map(|i| (i * 7) as u8).collect();
        let file = build(&small, &big);
        let cfb = Cfb::open(&file).unwrap_or_else(|error| panic!("{error}"));
        assert_eq!(cfb.stream("Small"), Some(Ok(small)));
        assert_eq!(cfb.stream("big"), Some(Ok(big)));
        assert!(cfb.stream("Nope").is_none() && !cfb.has_stream("Nope"));
    }

    #[test]
    fn rejects_garbage() {
        assert!(Cfb::open(b"nothing").is_err());
        let mut file = build(&[1, 2, 3], &[0u8; 4096]);
        file.truncate(600);
        assert!(Cfb::open(&file).is_err());
    }
}
