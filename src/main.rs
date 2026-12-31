//! Build pinned WordNet editions, the historical Webster transcription and
//! the bilingual dictionary downloads.
use rusqlite::{Connection, params};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    error::Error,
    fs::{self, File},
    io::{Cursor, Read, Write},
    path::Path,
    process::Command,
};
use zip::{ZipArchive, ZipWriter, write::SimpleFileOptions};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Entries = BTreeMap<String, String>;
const REPO: &str = "https://github.com/yankoqiu/light-dict-data";

struct Edition {
    id: &'static str,
    title: &'static str,
    url: &'static str,
    digest: &'static str,
    license: &'static str,
    count: usize,
    example: &'static str,
}

const BOOKS: [Edition; 3] = [
    Edition {
        id: "oewn-2026",
        title: "Open English Wordnet 2026",
        url: "https://en-word.net/downloads/english-wordnet-2026.zip",
        digest: "8a53511788bc8c93192bb4abb27a9a0bc257cebe09bfece2a1f6b364d350fb20",
        license: "https://creativecommons.org/licenses/by/4.0/",
        count: 128063,
        example: "rizz",
    },
    Edition {
        id: "wordnet",
        title: "WordNet 3.1",
        url: "https://wordnetcode.princeton.edu/wn3.1.dict.tar.gz",
        digest: "3f7d8be8ef6ecc7167d39b10d66954ec734280b5bdcd57f7d9eafe429d11c22a",
        license: "https://wordnet.princeton.edu/license-and-commercial-use",
        count: 148897,
        example: "light",
    },
    Edition {
        id: "webster",
        title: "Webster's Unabridged Dictionary (historical English edition)",
        url: "https://raw.githubusercontent.com/matthewreagan/WebstersEnglishDictionary/6fb9c92420c3a323e74ffb9d577409f4431cc42a/dictionary_compact.json",
        digest: "16b12847a47cc1202e5e40a3a44b9ed2f749d23c0a5f0ad11fcbd4e8c6c3e33d",
        license: "https://github.com/matthewreagan/WebstersEnglishDictionary/tree/6fb9c92420c3a323e74ffb9d577409f4431cc42a#license",
        count: 102217,
        example: "rain",
    },
];

struct Raw {
    name: &'static str,
    url: &'static str,
    bytes: u64,
    digest: &'static str,
}

struct Bilingual {
    id: &'static str,
    edition: &'static str,
    format: &'static str,
    file: Raw,
    images: Option<Raw>,
}

const BILINGUAL: [Bilingual; 3] = [
    Bilingual {
        id: "oxford",
        edition: "第 9 版 · 含配套插图",
        format: "zip",
        file: Raw {
            name: "oxford.zip",
            url: "https://downloads.freemdict.com/Recommend/%E7%89%9B%E6%B4%A5%E9%AB%98%E9%98%B6%E8%8B%B1%E6%B1%89%E5%8F%8C%E8%A7%A3%E8%AF%8D%E5%85%B8%EF%BC%88%E7%AC%AC9%E7%89%88%EF%BC%89-%20%E5%B8%A6%E9%AB%98%E6%B8%85%E7%89%88%E5%9B%BE%E7%89%87.zip",
            bytes: 197676070,
            digest: "5c690a35839d21d8c28a99cbce7980314d49400a04d2ddc67de0d1200d194c56",
        },
        images: None,
    },
    Bilingual {
        id: "merriam-webster",
        edition: "高阶双解 · 含配套插图",
        format: "mdx",
        file: Raw {
            name: "merriam-webster.mdx",
            url: "https://downloads.freemdict.com/%E5%B0%9A%E6%9C%AA%E6%95%B4%E7%90%86/%E9%9F%A6%E6%B0%8F%E5%8F%8C%E8%A7%A3/%E9%9F%A6%E6%B0%8F%E9%AB%98%E9%98%B6%E8%8B%B1%E6%B1%89%E5%8F%8C%E8%A7%A3%E8%AF%8D%E5%85%B8.mdx",
            bytes: 23808176,
            digest: "92d94db9cf7255bd4e639a77a0cc23c7b90a3eaecc41fb8bf0319243d0659cc0",
        },
        images: Some(Raw {
            name: "merriam-webster.mdd",
            url: "https://downloads.freemdict.com/%E5%B0%9A%E6%9C%AA%E6%95%B4%E7%90%86/%E9%9F%A6%E6%B0%8F%E5%8F%8C%E8%A7%A3/%E9%9F%A6%E6%B0%8F%E9%AB%98%E9%98%B6%E8%8B%B1%E6%B1%89%E5%8F%8C%E8%A7%A3%E8%AF%8D%E5%85%B8.mdd",
            bytes: 180459542,
            digest: "0a60c6e0623db740157697a9445d819484d2acc0d071fbc8a50586ddfe9170d4",
        }),
    },
    Bilingual {
        id: "cambridge",
        edition: "高阶第 3 版 · 简体",
        format: "mdx",
        file: Raw {
            name: "cambridge.mdx",
            url: "https://downloads.freemdict.com/100G_Super_Big_Collection/%E8%8B%B1%E8%AF%AD/%E6%99%AE%E9%80%9A%E8%AF%8D%E5%85%B8/%5B%E8%8B%B1-%E6%B1%89%5D/%5B%E8%8B%B1-%E6%B1%89%5D%20%E5%89%91%E6%A1%A5%E9%AB%98%E9%98%B6%E8%8B%B1%E6%B1%89%E5%8F%8C%E8%A7%A3%E8%AF%8D%E5%85%B8%EF%BC%88%E7%AC%AC3%E7%89%88%EF%BC%897.3%E6%9C%80%E5%90%8E%E6%9B%B4%E6%96%B0/%5B%E8%8B%B1-%E6%B1%89%5D%20%E5%89%91%E6%A1%A5%E9%AB%98%E9%98%B6%E8%8B%B1%E6%B1%89%E5%8F%8C%E8%A7%A3%E8%AF%8D%E5%85%B8%EF%BC%88%E7%AC%AC3%E7%89%88%E7%AE%80%E4%BD%93%E7%89%88%EF%BC%897.3%E6%9C%80%E5%90%8E%E6%9B%B4%E6%96%B0.mdx",
            bytes: 10033411,
            digest: "240917c7e54b78aa47b8735f5f676125769d34345716099fd864b7ecbf0e253e",
        },
        images: None,
    },
];

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(output, "{byte:02x}").unwrap();
    }
    output
}

fn sha(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn sha_file(path: &str) -> Result<String> {
    let mut file = File::open(path)?;
    let mut sha = Sha256::new();
    let mut buf = [0u8; 128 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        sha.update(&buf[..n]);
    }
    Ok(hex(&sha.finalize()))
}

fn prepare_raw(raw: &Raw) -> Result<()> {
    let path = format!("sources/{}", raw.name);
    if !Path::new(&path).exists() {
        let status = Command::new("curl")
            .args([
                "--fail", "--proto", "=https", "--retry", "2", "-o", &path, raw.url,
            ])
            .status()?;
        if !status.success() {
            return Err(format!("Download failed for {}", raw.url).into());
        }
    }
    if fs::metadata(&path)?.len() != raw.bytes || sha_file(&path)? != raw.digest {
        return Err(format!("Wrong size or SHA-256 for {path}").into());
    }
    fs::copy(&path, format!("dist/{}", raw.name))?;
    Ok(())
}

fn source(book: &Edition) -> Result<String> {
    let path = format!("sources/{}", book.url.rsplit('/').next().unwrap());
    if !Path::new(&path).exists() {
        let output = Command::new("curl")
            .args(["--fail", "--proto", "=https", "--retry", "2", book.url])
            .output()?;
        if !output.status.success() || sha(&output.stdout) != book.digest {
            return Err(format!("Download or SHA-256 verification failed for {}", book.url).into());
        }
        fs::write(&path, output.stdout)?;
    }
    if sha(&fs::read(&path)?) != book.digest {
        return Err(format!("Wrong SHA-256 for {path}").into());
    }
    Ok(path)
}

fn read_part(path: &str, part: &str) -> Result<String> {
    if path.ends_with(".zip") {
        let mut archive = ZipArchive::new(File::open(path)?)?;
        let mut text = String::new();
        archive
            .by_name(&format!("oewn2026/data.{part}"))?
            .read_to_string(&mut text)?;
        Ok(text)
    } else {
        let result = Command::new("tar")
            .args(["-xOzf", path, &format!("dict/data.{part}")])
            .output()?;
        if !result.status.success() {
            return Err(format!("Missing {part} in {path}").into());
        }
        Ok(String::from_utf8(result.stdout)?)
    }
}

fn collect(text: &str, entries: &mut Entries) -> Result<()> {
    for line in text
        .lines()
        .filter(|s| !s.is_empty() && !s.starts_with(' '))
    {
        let (record, gloss) = line.split_once('|').ok_or("missing gloss")?;
        let mut fields = record.split_ascii_whitespace();
        let pos = match fields.nth(2) {
            Some("n") => "n.",
            Some("v") => "v.",
            Some("a" | "s") => "adj.",
            Some("r") => "adv.",
            _ => return Err("unknown part of speech".into()),
        };
        let count = u8::from_str_radix(fields.next().ok_or("missing count")?, 16)?;
        for _ in 0..count {
            let lemma = fields.next().ok_or("missing word")?;
            fields.next().ok_or("missing lex_id")?;
            let word = ["(a)", "(p)", "(ip)"]
                .iter()
                .find_map(|suffix| lemma.strip_suffix(suffix))
                .unwrap_or(lemma)
                .replace('_', " ");
            let senses = entries.entry(word).or_default();
            if !senses.is_empty() {
                senses.push('\n');
            }
            senses.push_str(pos);
            senses.push(' ');
            senses.push_str(gloss.trim());
        }
    }
    Ok(())
}

fn index(book: &Edition, entries: Entries, notice: &str) -> Result<Vec<u8>> {
    let mut db = Connection::open_in_memory()?;
    let tx = db.transaction()?;
    tx.execute_batch(include_str!("schema.sql"))?;
    {
        let mut insert = tx.prepare("INSERT INTO entry VALUES(NULL,?1,?2,'',?3)")?;
        let mut zh = tx.prepare("INSERT INTO zh_term VALUES(?1,?2)")?;
        for (word, senses) in entries {
            let head = word.trim();
            let key = head
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ")
                .replace('’', "'")
                .to_lowercase();
            let senses = senses.trim().replace("\\n", "\n");
            insert.execute(params![head, key, senses])?;
            let id = tx.last_insert_rowid();
            for term in senses
                .split(|c| !matches!(c,'㐀'..='䶿'|'一'..='鿿'|'𠀀'..='𯨟'))
                .filter(|s| !s.is_empty() && s.chars().count() <= 12)
            {
                zh.execute(params![term, id])?;
            }
        }
    }
    tx.execute_batch(include_str!("indexes.sql"))?;
    for (a, b) in [
        ("color", "colour"),
        ("center", "centre"),
        ("favorite", "favourite"),
        ("organize", "organise"),
        ("theater", "theatre"),
        ("behavior", "behaviour"),
    ] {
        tx.execute("INSERT INTO form SELECT CASE normalized WHEN ?1 THEN ?2 ELSE ?1 END,id,'拼写变体' FROM entry WHERE normalized IN (?1,?2)", [a,b])?;
    }
    tx.execute_batch("CREATE TABLE license(notice TEXT)")?;
    tx.execute("INSERT INTO license VALUES(?1)", [notice])?;
    tx.commit()?;
    let count: usize = db.query_row("SELECT count(*) FROM entry", [], |r| r.get(0))?;
    let check: String = db.query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
    let sample: String = db.query_row(
        "SELECT senses FROM entry WHERE normalized=?1",
        [book.example],
        |r| r.get(0),
    )?;
    if count != book.count || check != "ok" || sample.is_empty() {
        return Err(format!("{} validation failed ({count} entries, {check})", book.id).into());
    }
    Ok(db.serialize(rusqlite::MAIN_DB)?.to_vec())
}

fn wordnet(book: &Edition, version: &str, path: &str) -> Result<(Entries, String)> {
    let mut entries = Entries::new();
    let mut notice = String::new();
    for part in ["noun", "verb", "adj", "adv"] {
        let text = read_part(path, part)?;
        if part == "noun" {
            let header = text
                .lines()
                .take_while(|line| line.starts_with(' '))
                .map(str::trim_end)
                .collect::<Vec<_>>()
                .join("\n");
            if !header.contains("Copyright 2011") {
                return Err("missing WordNet notice".into());
            }
            notice = format!(
                "{}\nSource: {}\nLicense: {}\n\nConverted for LightDict {version} by the light-dict-data project.\nWNDB lemmas and glosses grouped by headword, with part-of-speech labels,\nexample text and spelling aliases in a SQLite search index.\nBuild instructions: {REPO}/tree/{version}\n\nOriginal notice:\n{header}\n",
                book.title, book.url, book.license
            );
        }
        collect(&text, &mut entries)?;
    }
    Ok((entries, notice))
}

fn webster(book: &Edition, version: &str, path: &str) -> Result<(Entries, String)> {
    let json = fs::read(path)?;
    let entries: Entries = serde_json::from_slice(&json)?;
    if entries
        .iter()
        .any(|(w, s)| w.trim().is_empty() || s.trim().is_empty())
    {
        return Err("empty Webster headword or definition".into());
    }
    let notice = format!(
        "{}\nHistorical English-only text. Some definitions are incomplete or obsolete.\n\n\
         Transcription from Project Gutenberg. JSON produced by Matt Reagan.\n\
         Source: {}\nUpstream license: {}\n\n\
         Modified on {} by the light-dict-data project for LightDict {version}.\n\
         Converted JSON to a SQLite search index with spelling aliases.\n\
         Source data: {REPO}/releases/download/{version}/webster.source.zip\n\
         Build scripts: {REPO}/tree/{version}\n\n\
         The JSON and derived index are distributed under the GNU GPL version 2,\n\
         without any warranty. The full license follows.\n\n{}",
        book.title,
        book.url,
        book.license,
        version.split('.').take(3).collect::<Vec<_>>().join("-"),
        include_str!("../licenses/GPL-2.0.txt")
    );
    // Ship the exact editable input separately, alongside the smaller app download.
    let mut zip = ZipWriter::new(File::create("dist/webster.source.zip")?);
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    zip.start_file("dictionary_compact.json", options)?;
    zip.write_all(&json)?;
    zip.start_file("LICENSE.txt", options)?;
    zip.write_all(notice.as_bytes())?;
    zip.finish()?;
    Ok((entries, notice))
}

fn package(book: &Edition, version: &str) -> Result<Value> {
    let id = book.id;
    let path = source(book)?;
    let (entries, notice) = match id {
        "webster" => webster(book, version, &path)?,
        _ => wordnet(book, version, &path)?,
    };
    let db = index(book, entries, &notice)?;
    fs::write(format!("licenses/{id}.txt"), &notice)?;
    let file = format!("{id}.sqlite.zip");
    let mut archive = ZipWriter::new(Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
        .last_modified_time(zip::DateTime::default());
    archive.start_file(format!("{id}.sqlite"), options)?;
    archive.write_all(&db)?;
    archive.start_file("LICENSE.txt", options)?;
    archive.write_all(notice.as_bytes())?;
    let bytes = archive.finish()?.into_inner();
    fs::write(format!("dist/{file}"), &bytes)?;
    println!("{file}: {} entries, {} bytes", book.count, bytes.len());
    Ok(json!({
        "id":id, "title":book.title, "entries":book.count,
        "file":file, "url":format!("{REPO}/releases/download/{version}/{file}"),
        "sha256":sha(&bytes), "bytes":bytes.len(),
        "databaseSha256":sha(&db), "databaseBytes":db.len(),
        "source":book.url, "sourceSha256":book.digest, "license":book.license
    }))
}

fn bilingual(version: &str, sums: &mut String) -> Result<Value> {
    let part = |raw: &Raw| {
        json!({
            "url": format!("{REPO}/releases/download/{version}/{}", raw.name),
            "bytes": raw.bytes,
            "sha256": raw.digest,
        })
    };
    let mut books = serde_json::Map::new();
    for book in &BILINGUAL {
        for raw in std::iter::once(&book.file).chain(book.images.iter()) {
            prepare_raw(raw)?;
            sums.push_str(&format!("{}  {}\n", raw.digest, raw.name));
        }
        let mut entry = json!({
            "edition": book.edition,
            "format": book.format,
            "file": part(&book.file),
        });
        if let Some(images) = &book.images {
            entry["images"] = part(images);
        }
        books.insert(book.id.to_owned(), entry);
    }
    Ok(json!({"version": version, "books": books}))
}

fn main() -> Result<()> {
    let version = std::env::args()
        .nth(1)
        .ok_or("usage: cargo run --locked -- YYYY.MM.DD")?;
    if version.split('.').count() < 3
        || !version
            .split('.')
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err("invalid release version".into());
    }
    for dir in ["sources", "dist", "licenses"] {
        fs::create_dir_all(dir)?;
    }
    let mut books = Vec::new();
    let mut sums = String::new();
    for book in &BOOKS {
        let record = package(book, &version)?;
        sums.push_str(&format!(
            "{}  {}\n",
            record["sha256"].as_str().unwrap(),
            record["file"].as_str().unwrap()
        ));
        books.push(record);
    }
    let source_zip = "webster.source.zip";
    sums.push_str(&format!(
        "{}  {source_zip}\n",
        sha(&fs::read(format!("dist/{source_zip}"))?)
    ));
    let manifest =
        serde_json::to_string_pretty(&json!({"schema":1, "version":version, "books":books}))?
            + "\n";
    fs::write("manifest.json", &manifest)?;
    sums.push_str(&format!("{}  manifest.json\n", sha(manifest.as_bytes())));
    let bilingual = serde_json::to_string_pretty(&bilingual(&version, &mut sums)?)? + "\n";
    fs::write("bilingual.json", &bilingual)?;
    sums.push_str(&format!("{}  bilingual.json\n", sha(bilingual.as_bytes())));
    fs::write("dist/checksums.sha256", sums)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_multiple_senses_and_phrases() {
        let mut words = Entries::new();
        collect("  1 License\n000001 00 s 02 ready(p) 0 all_set(ip) 1 000 | prepared\n000002 00 v 01 ready 0 000 | prepare for use\n", &mut words).unwrap();
        assert_eq!(words["all set"], "adj. prepared");
        assert_eq!(words["ready"], "adj. prepared\nv. prepare for use");
        assert!(collect("000003 00 n 02 light 0 | truncated", &mut words).is_err());
    }

    #[test]
    fn bilingual_manifest_pins_three_raw_dictionaries() {
        let manifest: Value = serde_json::from_str(include_str!("../manifest.json")).unwrap();
        let bilingual: Value = serde_json::from_str(include_str!("../bilingual.json")).unwrap();
        let version = manifest["version"].as_str().unwrap();
        assert_eq!(bilingual["version"], version);
        let books = bilingual["books"].as_object().unwrap();
        assert_eq!(books.len(), 3);
        let edition = |id: &str| books[id]["edition"].as_str().unwrap().to_owned();
        assert!(edition("oxford").contains("第 9 版"));
        assert!(edition("merriam-webster").contains("双解"));
        assert!(edition("cambridge").contains("第 3 版"));
        assert_eq!(books["oxford"]["format"], "zip");
        assert!(books["oxford"].get("images").is_none());
        for id in ["merriam-webster", "cambridge"] {
            assert_eq!(books[id]["format"], "mdx");
        }
        assert!(books["merriam-webster"]["images"].is_object());
        assert!(books["cambridge"].get("images").is_none());
        for book in books.values() {
            let entry = book.as_object().unwrap();
            for part in std::iter::once(&entry["file"]).chain(entry.get("images")) {
                let url = part["url"].as_str().unwrap();
                assert!(url.starts_with(&format!("{REPO}/releases/download/{version}/")));
                assert!(part["bytes"].as_u64().unwrap() > 0);
                let digest = part["sha256"].as_str().unwrap();
                assert_eq!(digest.len(), 64);
                assert!(digest.bytes().all(|b| b.is_ascii_hexdigit()));
            }
        }
    }

    #[test]
    fn private_sources_are_separate_from_the_download_catalog() {
        let imports: Value = serde_json::from_str(include_str!("../imports.json")).unwrap();
        let listed: Value = serde_json::from_str(include_str!("../manifest.json")).unwrap();
        for id in ["oxford", "merriam-webster", "cambridge", "user-dictionary"] {
            assert!(imports[id].is_string());
            assert!(
                !listed["books"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|b| b["id"] == id)
            );
        }
        let sample = mdictlib::MdxFile::open("samples/light-dict.mdx").unwrap();
        assert_eq!(sample.len(), 5);
        assert!(sample.entries().any(|r| r.unwrap().text().contains("翅膀")));
        let resources = mdictlib::MddFile::open("samples/light-dict.mdd").unwrap();
        assert_eq!(resources.len(), 1);
        assert_eq!(
            resources.resources().next().unwrap().unwrap().bytes(),
            include_bytes!("../samples/wing.png")
        );
    }
}
