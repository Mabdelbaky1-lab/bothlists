//! Finds the same people and companies in two lists, in Arabic and Latin letters, and says why.
//! It never decides a doubtful case. See README.md for the idea behind it.

pub mod api;
pub mod codes;
pub mod company;
pub mod equal;
pub mod find;
pub mod json;
pub mod lists;
pub mod parse;
pub mod person;
pub mod reason;
pub mod sound;
pub mod text;
pub mod words;

use person::Answer;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind { Person, Company, Code }

pub struct Engine { pub words: words::Words, pub business: company::Business, pub finder: Option<find::Finder>, pub terms: equal::Terms }

impl Default for Engine { fn default() -> Self { Engine::new() } }

impl Engine {
    pub fn new() -> Engine { Engine { words: words::Words::new(words::Lexicon::load(0, 0)), business: company::Business::load(), finder: None, terms: equal::Terms::load() } }
    /// With another table of spellings, for tests and for measuring.
    pub fn with_table(table: &str) -> Engine { Engine { words: words::Words::new(words::Lexicon::with(0, 0, table)), business: company::Business::load(), finder: None, terms: equal::Terms::load() } }
    /// Only for tests: leaves out one known name in `skip`.
    pub fn with_gaps(skip: u64, seed: u64) -> Engine { Engine { words: words::Words::new(words::Lexicon::load(skip, seed)), business: company::Business::load(), finder: None, terms: equal::Terms::load() } }

    pub fn person(&mut self, a: &str, b: &str) -> Answer {
        let (x, y) = (parse::person(&mut self.words, a), parse::person(&mut self.words, b));
        person::people(&mut self.words, &x, &y, true)
    }
    pub fn company(&mut self, a: &str, b: &str) -> Answer {
        let (x, y) = (company::company(&mut self.words, &self.business, a), company::company(&mut self.words, &self.business, b));
        company::companies(&mut self.words, &x, &y, true)
    }
    pub fn pair(&mut self, kind: Kind, a: &str, b: &str) -> Answer {
        match kind { Kind::Person => self.person(a, b), Kind::Company => self.company(a, b), Kind::Code => codes::pair(a, b) }
    }
}
