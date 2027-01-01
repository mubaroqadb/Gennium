//! Containers: tabs that keep their cookies, logins, and other website data apart from the rest, so that one site can be
//! open with several accounts side by side. Every container is a store of its own in the web engine, named after its number.
//! Numbers are never used twice: a new container cannot come across the data of one that was deleted.
use crate::lang::tr;
use serde::{Deserialize, Serialize};

pub const FILE: &str = "kontainer.json";
/// More do not fit into a menu on a small screen.
pub const MOST: usize = 12;
/// What Gennium starts with. The names follow the language until the user changes them.
const FIRST: [(&str, u8); 4] = [("Pribadi", 5), ("Kerja", 2), ("Bank", 4), ("Belanja", 6)];

/// Where a tab keeps its website data.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Keep {
    /// In the profile, like every other tab.
    Own,
    /// Nowhere: it is gone with the last private tab.
    Nowhere,
    Jar(u32),
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Jar {
    pub id: u32,
    #[serde(default)]
    name: String,
    /// 1..=6, the colors of the tab groups.
    pub color: u8,
    /// The extensions and block lists that the engine was last given for it.
    #[serde(default)]
    pub seen: String,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Jars {
    pub list: Vec<Jar>,
    next: u32,
    /// Their data has to go, but the engine was still using it.
    #[serde(default)]
    pub wipe: Vec<u32>,
}

impl Default for Jars {
    fn default() -> Self {
        let list: Vec<Jar> = (1..).zip(FIRST).map(|(id, (_, color))| Jar { id, name: String::new(), color, seen: String::new() }).collect();
        Self { next: list.len() as u32 + 1, list, wipe: Vec::new() }
    }
}

impl Jars {
    pub fn get(&self, id: u32) -> Option<&Jar> {
        self.list.iter().find(|j| j.id == id)
    }
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Jar> {
        self.list.iter_mut().find(|j| j.id == id)
    }
    /// A new one, or none when the name is empty or there are too many.
    pub fn add(&mut self, name: &str) -> Option<u32> {
        let name = clean(name)?;
        if self.list.len() >= MOST {
            return None;
        }
        // The color that is used least.
        let color = (1..=6).min_by_key(|c| self.list.iter().filter(|j| j.color == *c).count()).unwrap_or(1);
        let id = self.next;
        self.next += 1;
        self.list.push(Jar { id, name, color, seen: String::new() });
        Some(id)
    }
    pub fn rename(&mut self, id: u32, name: &str) {
        if let (Some(j), Some(name)) = (self.get_mut(id), clean(name)) {
            j.name = name;
        }
    }
    pub fn remove(&mut self, id: u32) {
        self.list.retain(|j| j.id != id);
    }
    /// Delete its data at the next start.
    pub fn later(&mut self, id: u32) {
        if !self.wipe.contains(&id) {
            self.wipe.push(id);
        }
    }
}

impl Jar {
    pub fn name(&self) -> &str {
        match FIRST.get((self.id as usize).wrapping_sub(1)) {
            Some((first, _)) if self.name.is_empty() => tr(first),
            _ => &self.name,
        }
    }
}

fn clean(name: &str) -> Option<String> {
    let name: String = name.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(40).collect();
    (!name.is_empty()).then_some(name)
}

/// The name of its store in the engine. WebView2 allows letters, digits, and a few signs.
pub fn store(id: u32) -> String {
    format!("kontainer-{id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_never_used_twice() {
        let mut j = Jars::default();
        assert_eq!(j.list.iter().map(|x| x.id).collect::<Vec<_>>(), [1, 2, 3, 4]);
        let a = j.add("  Klien   A ").unwrap();
        assert_eq!((a, j.get(a).unwrap().name()), (5, "Klien A"));
        j.remove(a);
        assert_eq!(j.add("Klien B"), Some(6));
        let j: Jars = serde_json::from_str(&serde_json::to_string(&j).unwrap()).unwrap();
        assert!(j.get(5).is_none() && j.get(6).is_some() && j.next == 7);
    }

    #[test]
    fn names_and_limits() {
        let mut j = Jars::default();
        assert!(j.add(" \t ").is_none());
        j.rename(1, "");
        assert_eq!(j.get(1).unwrap().name(), tr("Pribadi"));
        j.rename(1, "Rumah");
        assert_eq!(j.get(1).unwrap().name(), "Rumah");
        while j.add("lagi").is_some() {}
        assert_eq!(j.list.len(), MOST);
        assert!(j.list.iter().all(|x| (1..=6).contains(&x.color)));
    }
}
