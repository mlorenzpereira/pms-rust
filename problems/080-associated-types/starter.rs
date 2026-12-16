pub trait Container {
    type Item;

    fn len(&self) -> usize;

    fn get(&self, index: usize) -> Option<&Self::Item>;

    fn last_item(&self) -> Option<&Self::Item> {
        todo!()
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
        todo!()
    }

    fn get(&self, index: usize) -> Option<&T> {
        todo!()
    }
}

impl Container for Words {
    type Item = String;

    fn len(&self) -> usize {
        todo!()
    }

    fn get(&self, index: usize) -> Option<&String> {
        todo!()
    }
}

pub fn sum_all<C>(container: &C) -> i64
where
    C: Container<Item = i32>,
{
    todo!()
}

pub fn first_or<C>(container: &C, default: C::Item) -> C::Item
where
    C: Container,
    C::Item: Clone,
{
    todo!()
}

pub fn count_matching<C, F>(container: &C, pred: F) -> usize
where
    C: Container,
    F: Fn(&C::Item) -> bool,
{
    todo!()
}
