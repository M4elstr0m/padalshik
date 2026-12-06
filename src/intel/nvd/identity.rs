use super::dictionary::{FILE, homepage};
use std::{
    collections::{BTreeSet, HashMap, HashSet},
    fs, io,
    io::{BufRead, BufReader},
    path::Path,
};

const MOST_PRODUCTS_PER_HOMEPAGE: usize = 3;

#[derive(Default)]
pub struct Dictionary {
    pub names: HashSet<String>,
    homepages: HashMap<String, BTreeSet<(String, String)>>,
}

impl Dictionary {
    pub fn load(
        directory: &Path,
        names: &HashSet<String>,
        homepages: &HashSet<String>,
    ) -> io::Result<Self> {
        let mut dictionary = Self::default();
        let file = fs::File::open(directory.join(FILE))?;
        for line in BufReader::new(file).lines() {
            let line = line?;
            let fields: Vec<&str> = line.split('\t').collect();
            match fields[..] {
                ["n", name, ..] if names.contains(name) => {
                    dictionary.names.insert(name.to_owned());
                }
                ["h", home, vendor, product] if homepages.contains(home) => {
                    let found = dictionary.homepages.entry(home.to_owned()).or_default();
                    found.insert((vendor.to_owned(), product.to_owned()));
                }
                _ => {}
            }
        }
        Ok(dictionary)
    }

    pub fn by_homepage(&self, url: Option<&str>) -> Vec<(String, String)> {
        let found = url.and_then(homepage).and_then(|h| self.homepages.get(&h));
        found
            .filter(|products| products.len() <= MOST_PRODUCTS_PER_HOMEPAGE)
            .map(|products| products.iter().cloned().collect())
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub fn stub(home: &str, vendor: &str, product: &str) -> Self {
        let mut dictionary = Self::default();
        dictionary
            .homepages
            .entry(home.to_owned())
            .or_default()
            .insert((vendor.to_owned(), product.to_owned()));
        dictionary
    }
}
