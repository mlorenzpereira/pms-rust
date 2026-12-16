pub trait Container {
    type Item;

    fn len(&self) -> usize;

    fn get(&self, index: usize) -> Option<&Self::Item>;

    fn last_item(&self) -> Option<&Self::Item> {
        if self.len() == 0 {
            None
        } else {
            self.get(self.len() - 1)
        }
    }
}

pub struct Pair<T> {
    pub a: T,
    pub b: T,
}

pub struct Words {
    pub items: Vec<String>,
}

impl<T> Container for Pair<T> {
    type Item = T;

    fn len(&self) -> usize {
        2
    }

    fn get(&self, index: usize) -> Option<&T> {
        match index {
            0 => Some(&self.a),
            1 => Some(&self.b),
            _ => None,
        }
    }
}

impl Container for Words {
    type Item = String;

    fn len(&self) -> usize {
        self.items.len()
    }

    fn get(&self, index: usize) -> Option<&String> {
        self.items.get(index)
    }
}

pub fn sum_all<C>(container: &C) -> i64
where
    C: Container<Item = i32>,
{
    (0..container.len())
        .filter_map(|i| container.get(i))
        .map(|&x| x as i64)
        .sum()
}

pub fn first_or<C>(container: &C, default: C::Item) -> C::Item
where
    C: Container,
    C::Item: Clone,
{
    container.get(0).cloned().unwrap_or(default)
}

pub fn count_matching<C, F>(container: &C, pred: F) -> usize
where
    C: Container,
    F: Fn(&C::Item) -> bool,
{
    (0..container.len())
        .filter_map(|i| container.get(i))
        .filter(|item| pred(item))
        .count()
}
