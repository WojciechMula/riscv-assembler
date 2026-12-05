#[derive(Default, Debug, PartialEq, Eq, Clone)]
pub struct Enum {
    pub name: String,
    pub labels: Vec<String>,
}

impl Enum {
    pub fn has_label(&self, name: &String) -> bool {
        self.labels.contains(name)
    }
}
