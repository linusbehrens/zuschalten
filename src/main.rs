// use std::collections::HashMap;
use std::fs;
// use std::{fs, hash::SipHasher, path};
// use std::io::{self, Write};

struct Data {
    sitetitle: String,
    language: String,
    author: String,
    sitegenerator: String,
    sitemail: String,
}

impl Default for Data {
    fn default() -> Self {
        Self {
            sitetitle: String::from("Your name Blog"),
            language: String::from("de"),
            author: String::from("your name"),
            sitegenerator: String::from("zuschalten"),
            sitemail: String::from("mail@example.com"),
        }
    }
}

// Am anfang ist alles ein File (alle html seiten)
// index.html, impressum.html, header.html, page1.html, …
// Alle Files werden zusammengesteckt mit header.html und footer.html
#[derive(Debug, Clone)]
struct File {
    path: String,
    content: String,
}

// page1.html und ähnliche werden dann zu Article indem sie metadatenbekommen
#[derive(Debug, Clone, Default)]
struct Article {
    meta: Meta,
    path: String,
    content: String,
}

#[derive(Debug, Clone, Default)]
struct Meta {
    title: String,
    description: String,
    created: String,
    last_update: String,
    author: String,
    path: String,
    hidden: bool,
}

impl File {
    // fn new from file in pages
    // meta data in order
    // and dates: YYYY-MM-DD
    // in filename.html in the comments beginning in 2nd line in toml format

    fn new(path: String) -> File {
        println!("Neues File: {}", path);
        let content: String = fs::read_to_string(&path).expect("Fehler beim Lesen der Datei");

        File {
            path: path,
            content: content,
        }
    }
}

impl Article {
    fn new(path: String) -> Article {
        println!("Neuer Article: {}", path);
        let content: String = fs::read_to_string(&path).expect("Fehler beim Lesen der Datei");
        let mut meta: Meta = Meta::default();

        for line in content.lines() {
            if line.trim() == ("-->") {
                break;
            }

            if let Some((key, value)) = line.split_once(":") {
                let value = value.trim().to_string();

                match key.trim() {
                    "title" => meta.title = value,
                    "description" => meta.description = value,
                    "created" => meta.created = value,
                    "last_update" => meta.last_update = value,
                    "author" => meta.author = value,
                    "path" => meta.path = value,
                    "hidden" => meta.hidden = value.parse().unwrap_or(false),
                    _ => {}
                }
            }
        }

        Article {
            meta: meta,
            path: path,
            content: content,
        }
    }
}

fn zuschalten(content: &String, header: &File, footer: &File) -> String {
    let mut new_content = String::new();

    // let mut new_path = String::from("output/");
    // new_path.push_str(self.path.trim_start_matches("./"));

    new_content.push_str(&header.content);
    new_content.push_str(content);
    new_content.push_str(&footer.content);

    new_content
}

fn replace_file(data: &Data, content: &String) -> String {
    println!("replace_file");
    let new_content = content
        .replace("SITETITLE", &data.sitetitle)
        .replace("LANGUAGE", &data.language)
        .replace("AUTHOR", &data.author)
        .replace("SITEGENERATOR", &data.sitegenerator)
        .replace("SITEMAIL", &data.sitemail);

    return new_content;
}

fn main() {
    let footer: File = File::new("templates/footer.html".to_string());
    // let footer: File = File::new("../templates/footer.html".to_string());
    let header: File = File::new("templates/header.html".to_string());

    let _page1: File = File::new("pages/page1.html".to_string());

    let index_footer: File = File::new("templates/index.footer.html".to_string());
    let index_header: File = File::new("templates/index.header.html".to_string());
    let index_item: File = File::new("templates/index.item.html".to_string());

    let data: Data = Data::default();

    let _index_header = replace_file(&data, &index_header.content);
    let _index_footer = replace_file(&data, &index_footer.content);

    // collect all files in pages
    let mut articles: Vec<Article> = fs::read_dir("pages")
        .expect("Could not read pages dir")
        .filter_map(|entry| {
            let entry = entry.ok()?;
            let path = entry.path();
            if path.is_file() && path.extension()? == "html" {
                Some(Article::new(path.to_str()?.to_string()))
            } else {
                None
            }
        })
        .collect();

    let mut all_items: Vec<String> = Vec::new();
    // all_items.push(replace_file(&data, &"<h1>SITETITLE</h1>".to_string()));

    for article in articles.iter_mut() {
        let new_item: String = index_item.content.clone();
        let new_item = new_item
            .replace("PATH", &article.meta.path)
            .replace("CREATED", &article.meta.created)
            .replace("TITLE", &article.meta.title);

        all_items.push(new_item);

        article.content = zuschalten(&article.content, &header, &footer);
        article.content = replace_file(&data, &article.content);
        article.path = article.path.replace("pages", "output");

        if let Some(parent) = std::path::Path::new(&article.path).parent() {
            fs::create_dir_all(parent).expect("Konnte Verzeichnis nicht erstellen");
        };

        fs::write(&article.path, &article.content).expect("Fehler beim Schreiben der Datei");

        println!("Verarbeitet: {}", article.path);
    }

    {
        println!("index:");
        let mut index: File = File::new("templates/index.html".to_string());
        index.content = all_items.into_iter().collect();
        index.content = zuschalten(&index.content, &index_header, &index_footer);
        index.content = replace_file(&data, &index.content);
        index.path = index.path.replace("templates", "output");

        fs::write(&index.path, &index.content).expect("Fehler beim Schreiben der Datei");

        println!("Verarbeitet: {}", index.path);
    }

    {
        println!("statics:");

        let mut statics: Vec<File> = fs::read_dir("statics")
            .expect("Could not read pages dir")
            .filter_map(|entry| {
                let entry = entry.ok()?;
                let path = entry.path();
                if path.is_file() && path.extension()? == "html" {
                    Some(File::new(path.to_str()?.to_string()))
                } else {
                    None
                }
            })
            .collect();

        for static_file in statics.iter_mut() {
            static_file.content = zuschalten(&static_file.content, &header, &footer);
            static_file.content = replace_file(&data, &static_file.content);
            static_file.path = static_file.path.replace("statics", "output");
            static_file.content = static_file.content.replace("TITLE", &static_file.path);

            if let Some(parent) = std::path::Path::new(&static_file.path).parent() {
                fs::create_dir_all(parent).expect("Konnte Verzeichnis nicht erstellen");
            };

            fs::write(&static_file.path, &static_file.content)
                .expect("Fehler beim Schreiben der Datei");

            println!("Verarbeitet: {}", static_file.path);
        }
    }
    {
        println!("files:");

        let mut files: Vec<File> = fs::read_dir("files")
            .expect("Could not read pages dir")
            .filter_map(|entry| {
                let entry = entry.ok()?;
                let path = entry.path();
                if path.is_file() {
                    Some(File::new(path.to_str()?.to_string()))
                } else {
                    None
                }
            })
            .collect();

        for file in files.iter_mut() {
            file.path = file.path.replace("files", "output");

            if let Some(parent) = std::path::Path::new(&file.path).parent() {
                fs::create_dir_all(parent).expect("Konnte Verzeichnis nicht erstellen");
            };

            fs::write(&file.path, &file.content).expect("Fehler beim Schreiben der Datei");

            println!("Verarbeitet: {}", file.path);
        }
    }
}
