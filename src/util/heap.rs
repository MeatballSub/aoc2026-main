pub trait Less<T>: Fn(&T, &T) -> bool {}

impl<T, F> Less<T> for F where F: Fn(&T, &T) -> bool {}

pub struct Heap<T, F>
where
    F: Less<T>,
{
    items: Vec<T>,
    less: F,
}

impl<T, F: Less<T>> Heap<T, F> {
    pub fn new(less: F) -> Self {
        Self {
            items: Vec::with_capacity(64),
            less,
        }
    }

    pub fn size(&self) -> usize {
        self.items.len()
    }

    #[inline]
    fn get_parent(child_index: usize) -> usize {
        (child_index - 1) / 2
    }

    fn get_smallest_child(&self, parent_index: usize) -> Option<usize> {
        let first_child = (parent_index * 2) + 1;
        let second_child = first_child + 1;
        self.items.get(first_child).map(|child1| {
            self.items
                .get(second_child)
                .map(|child2| {
                    if (self.less)(child1, child2) {
                        first_child
                    } else {
                        second_child
                    }
                })
                .unwrap_or(first_child)
        })
    }

    pub fn push(&mut self, item: T) {
        self.items.push(item);
        self.perk_up();
    }

    fn perk_up(&mut self) {
        let mut child = self.items.len() - 1;
        while child > 0 {
            let parent = Self::get_parent(child);
            if (self.less)(&self.items[parent], &self.items[child]) {
                return;
            } else {
                self.items.swap(child, parent);
            }
            child = parent;
        }
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.items.is_empty() {
            return Option::None;
        }
        let last = self.items.len() - 1;
        self.items.swap(0, last);
        let result = self.items.pop();
        self.perk_down();
        result
    }

    fn perk_down(&mut self) {
        let mut parent = 0;
        while parent < self.items.len() {
            if let Some(child) = self.get_smallest_child(parent) {
                if (self.less)(&self.items[child], &self.items[parent]) {
                    self.items.swap(parent, child);
                }
                parent = child;
            } else {
                return;
            }
        }
    }
}

pub struct HeapIter<T, F>
where
    F: Less<T>,
{
    heap: Heap<T, F>,
}

impl<T, F: Less<T>> Iterator for HeapIter<T, F> {
    type Item = T;

    fn next(&mut self) -> Option<Self::Item> {
        self.heap.pop()
    }
}

impl<T, F: Less<T>> IntoIterator for Heap<T, F> {
    type Item = T;

    type IntoIter = HeapIter<T, F>;

    fn into_iter(self) -> Self::IntoIter {
        HeapIter { heap: self }
    }
}
