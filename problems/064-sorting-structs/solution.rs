#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Employee {
    pub dept: String,
    pub name: String,
    pub age: u32,
    pub salary: u32,
}

pub fn sort_natural(v: &mut [Employee]) {
    v.sort();
}

pub fn sort_by_pay_desc(v: &mut [Employee]) {
    v.sort_by(|a, b| b.salary.cmp(&a.salary).then_with(|| a.name.cmp(&b.name)));
}

pub fn sort_youngest_first(v: &mut [Employee]) {
    v.sort_by_key(|e| e.age);
}
