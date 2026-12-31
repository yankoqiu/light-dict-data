//! Rebuild the project's own miniature dictionary, never local user files.
use mdictlib::{MddBuilder, MddFile, MdxBuilder, MdxFile};
use std::{error::Error, fs};

fn main() -> Result<(), Box<dyn Error>> {
    let mut dictionary = MdxBuilder::new();
    dictionary.header_attribute("Title", "LightDict English-Chinese sample")?;
    let mut csv = String::from("word,translation\n");
    for (word, en, zh) in [
        ("wing", "a part a bird uses to fly", "翅膀"),
        (
            "bookmark",
            "a marker that saves your place in a book",
            "书签",
        ),
        (
            "shelf",
            "a flat board for keeping books or other things on",
            "搁板",
        ),
        ("look up", "to search for a word in a dictionary", "查阅"),
    ] {
        let image = if word == "wing" {
            r#"<img src="img/wing.png" alt="wing">"#
        } else {
            ""
        };
        dictionary.add_entry(word, &format!("<p>{en}</p><p>{zh}</p>{image}"))?;
        csv.push_str(&format!("{word},\"{en}\\n{zh}\"\n"));
    }
    dictionary.add_entry("wings", "@@@LINK=wing")?;
    let mut resources = MddBuilder::new();
    resources.add_resource(r"\img\wing.png", include_bytes!("../samples/wing.png"))?;
    let mut mdx = Vec::new();
    let mut mdd = Vec::new();
    dictionary.finish(&mut mdx)?;
    resources.finish(&mut mdd)?;
    fs::write("samples/light-dict.mdx", mdx)?;
    fs::write("samples/light-dict.mdd", mdd)?;
    fs::write("samples/light-dict.csv", csv)?;
    assert_eq!(MdxFile::open("samples/light-dict.mdx")?.len(), 5);
    assert_eq!(MddFile::open("samples/light-dict.mdd")?.len(), 1);
    Ok(())
}
